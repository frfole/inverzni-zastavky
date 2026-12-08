use crate::database::DatabaseConnection;
use crate::importer::idol::error::{IdolImportError, IdolImportStep};
use crate::importer::idol::types::FeatureCollection;
use crate::importer::idol::{DATA_URL, IdolImporter};
use crate::model::sources::{NewExternalStop, NewSource, NewSourceLink, Source};
use async_zip::base::read1::seek::ZipArchiveReader;
use chrono::Utc;
use diesel::QueryDsl;
use diesel::{ExpressionMethods, HasQuery};
use diesel_async::RunQueryDsl;
use futures::AsyncReadExt;
use futures::io::Cursor;
use reqwest::Client;
use tracing::debug_span;

impl IdolImporter {
    /// Downloads and imports data bus stops from IDOL
    ///
    /// # Arguments
    ///
    /// * `conn`: Database connection
    /// * `client`: Web client
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), IdolImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| IdolImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| IdolImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| IdolImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| IdolImportError::WebRequestFailed { err })?
        };

        // Process the raw data
        let stops = {
            // Extract relevant file (from zip)
            let span = debug_span!("Extracting GML file from archive").entered();
            let archive = ZipArchiveReader::open(Cursor::new(bytes))
                .await
                .map_err(|err| IdolImportError::FailedToReadZipArchive { err })?;
            let gml_file_idx = archive
                .find("zastavky_gml_wgs84.gml".as_bytes())
                .map_err(|err| IdolImportError::FailedToReadZipArchive { err })?
                .next()
                .ok_or(IdolImportError::GMLFileDoesNotExist {})?;
            // Save GML file content to buffer
            let mut buf_gml = String::new();
            archive
                .file_oneshot(gml_file_idx)
                .await
                .map_err(|err| IdolImportError::FailedToReadZipArchive { err })?
                .read_to_string(&mut buf_gml)
                .await
                .map_err(|err| IdolImportError::FailedToExtractGMLFile { err })?;
            span.exit();

            // Get relevant data by parsing the obtained GML file
            let _span = debug_span!("Parsing GML file").entered();
            quick_xml::de::from_str::<FeatureCollection>(&buf_gml)
                .map_err(|err| IdolImportError::FailedToParseGMLFile { err })?
                .feature_member
        };

        // Create the source if it does not exist yet
        let span = debug_span!("Creating source").entered();
        let source = self.create_source(&mut conn).await?;
        span.exit();

        // Delete old stops
        let span = debug_span!("Recreating stops").entered();
        diesel::delete(crate::schema::external_stops::table)
            .filter(crate::schema::external_stops::source.eq(source.id))
            .execute(&mut conn)
            .await
            .map_err(|err| IdolImportError::DatabaseError {
                err,
                step: IdolImportStep::DeleteOldStops,
            })?;

        // Create new stops
        diesel::insert_into(crate::schema::external_stops::table)
            .values(
                stops
                    .iter()
                    .map(|e| NewExternalStop {
                        source: source.id,
                        in_source_id: None,
                        is_group_member: false,
                        name: Some(e.stop.name.as_str()),
                        wgs84_x: e.stop.lat,
                        wgs84_y: e.stop.lon,
                    })
                    .collect::<Vec<_>>(),
            )
            .execute(&mut conn)
            .await
            .map_err(|err| IdolImportError::DatabaseError {
                err,
                step: IdolImportStep::CreateStops,
            })?;
        span.exit();

        Ok(())
    }

    /// Create source and its links for this importer
    ///
    /// # Arguments
    ///
    /// * `conn`: Database connection
    async fn create_source(
        &self,
        conn: &mut DatabaseConnection,
    ) -> Result<Source, IdolImportError> {
        diesel::insert_into(crate::schema::sources::table)
            .values(NewSource {
                name: "Zastávky IDOL",
                identifier: "idol-v1",
                imported_at: Utc::now().naive_utc(),
            })
            .on_conflict(diesel::upsert::on_constraint("sources__uk_identifier"))
            .do_update()
            .set((
                crate::schema::sources::name
                    .eq(diesel::upsert::excluded(crate::schema::sources::name)),
                crate::schema::sources::imported_at.eq(diesel::upsert::excluded(
                    crate::schema::sources::imported_at,
                )),
            ))
            .execute(conn)
            .await
            .map_err(|err| IdolImportError::DatabaseError {
                err,
                step: IdolImportStep::CreateSource,
            })?;

        let source = Source::query()
            .filter(crate::schema::sources::identifier.eq("idol-v1"))
            .first(conn)
            .await
            .map_err(|err| IdolImportError::DatabaseError {
                err,
                step: IdolImportStep::GetCreatedSource,
            })?;

        diesel::insert_into(crate::schema::source_links::table)
            .values(vec![
                NewSourceLink {
                    source: source.id,
                    link: DATA_URL,
                    note: "Download link",
                },
                NewSourceLink {
                    source: source.id,
                    link: "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70891508%2F651d1ecf37ece9ac4d6abfaf6a3ce65a",
                    note: "NKD link",
                },
                NewSourceLink {
                    source: source.id,
                    link: "https://geoportal.kraj-lbc.cz/micka/record/basic/584954b2-b240-4296-97f8-ae62c371c416",
                    note: "Local metadata catalogue",
                },
                NewSourceLink {
                    source: source.id,
                    link: "https://geoportal.kraj-lbc.cz/micka/record/basic/589d89be-b044-4e49-a321-49f8c371c416",
                    note: "Description of data",
                },
            ])
            .on_conflict(diesel::upsert::on_constraint("source_links__uk_link"))
            .do_update()
            .set(
                crate::schema::source_links::note
                    .eq(diesel::upsert::excluded(crate::schema::source_links::note)),
            )
            .execute(conn)
            .await
            .map_err(|err| IdolImportError::DatabaseError {err, step: IdolImportStep::CreateSourceLinks})?;

        Ok(source)
    }
}
