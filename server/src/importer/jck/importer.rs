use crate::database::DatabaseConnection;
use crate::importer::jck::error::{JckImportError, JckImportStep};
use crate::importer::jck::{DATA_URL, JckImporter};
use crate::importer::utils::{
    clear_external_stops, create_source, create_source_links, insert_external_stops,
};
use crate::model::sources::{NewExternalStop, NewSourceLink, Source};
use async_zip::base::read1::seek::ZipArchiveReader;
use futures::AsyncReadExt;
use futures::io::Cursor;
use proj::Proj;
use reqwest::Client;
use shapefile::Shape;
use shapefile::dbase::FieldValue;
use tracing::debug_span;

impl JckImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), JckImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| JckImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| JckImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| JckImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| JckImportError::WebRequestFailed { err })?
        };

        // Open the response as zip archive
        let mut archive = ZipArchiveReader::open(Cursor::new(bytes))
            .await
            .map_err(|err| JckImportError::FailedToExtractFiles {
                err,
                step: JckImportStep::ReadZipArchive,
            })?;

        // Extract shapefile
        let shp_content = {
            let file_idx = archive
                .cdrs()
                .iter()
                .position(|f| {
                    f.insecure_file_name
                        .as_str()
                        .is_some_and(|name| name.ends_with(".shp"))
                })
                .ok_or(JckImportError::FileNotFoundInArchive {
                    step: JckImportStep::ExtractShpFile,
                })?;
            let mut content = Vec::new();
            archive
                .file(file_idx)
                .await
                .map_err(|err| JckImportError::FailedToExtractFiles {
                    err,
                    step: JckImportStep::ExtractShpFile,
                })?
                .read_to_end(&mut content)
                .await
                .map_err(|err| JckImportError::FailedToExtractFileStd {
                    err,
                    step: JckImportStep::ExtractShpFile,
                })?;
            content
        };

        // Extract dbf file
        let dbf_content = {
            let file_idx = archive
                .cdrs()
                .iter()
                .position(|f| {
                    f.insecure_file_name
                        .as_str()
                        .is_some_and(|name| name.ends_with(".dbf"))
                })
                .ok_or(JckImportError::FileNotFoundInArchive {
                    step: JckImportStep::ExtractDbfFile,
                })?;
            let mut content = Vec::new();
            archive
                .file(file_idx)
                .await
                .map_err(|err| JckImportError::FailedToExtractFiles {
                    err,
                    step: JckImportStep::ExtractDbfFile,
                })?
                .read_to_end(&mut content)
                .await
                .map_err(|err| JckImportError::FailedToExtractFileStd {
                    err,
                    step: JckImportStep::ExtractDbfFile,
                })?;
            content
        };

        // Read shapefile and its dbf file
        let mut shp_reader = shapefile::Reader::new(
            shapefile::reader::ShapeReader::new(std::io::Cursor::new(shp_content.as_slice()))
                .map_err(|err| JckImportError::FailedToReadShapefile { err })?,
            shapefile::dbase::Reader::new(std::io::Cursor::new(dbf_content.as_slice()))
                .map_err(|err| JckImportError::FailedToReadDbfFile { err })?,
        );

        // Get projection from source to our CRS
        let proj = Proj::new_known_crs("EPSG:5514", "EPSG:4326", None)
            .expect("Failed to create projection");

        // Extract stops
        let stops = shp_reader
            .iter_shapes_and_records()
            .filter_map(|result| result.ok())
            .filter_map(|(shape, record)| {
                if let Shape::Point(point) = shape
                    && let Some(FieldValue::Character(name)) = record.get("POPIS_LONG")
                {
                    let (y, x) = proj
                        .convert((point.x, point.y))
                        .expect("Failed to convert coordinates");
                    Some((name.clone(), x, y))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self.create_source(&mut conn).await?;
        span.exit();

        // Clear old stops
        clear_external_stops(&mut conn, source.id)
            .await
            .map_err(|err| JckImportError::FailedToClearStops { err })?;

        // Insert stops
        insert_external_stops(
            &mut conn,
            stops
                .iter()
                .map(|stop| NewExternalStop {
                    source: source.id,
                    is_group_member: true,
                    in_source_id: None,
                    name: stop.0.as_ref().map(|name| name.as_str()),
                    wgs84_x: stop.1,
                    wgs84_y: stop.2,
                })
                .collect::<Vec<_>>(),
        )
        .await
        .map_err(|err| JckImportError::FailedToInsertStops { err })?;

        Ok(())
    }

    /// Create source and its links for this importer
    ///
    /// # Arguments
    ///
    /// * `conn`: Database connection
    async fn create_source(&self, conn: &mut DatabaseConnection) -> Result<Source, JckImportError> {
        let source = create_source(conn, "jck-v1", "Zastávky JcK")
            .await
            .map_err(|err| JckImportError::FailedToCreateSource { err })?;
        create_source_links(conn, vec![
            NewSourceLink {
                source: source.id,
                link: DATA_URL,
                note: "Download link",
            },
            NewSourceLink {
                source: source.id,
                link: "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70890650%2F227359046",
                note: "NKD link",
            },
            NewSourceLink {
                source: source.id,
                link: "https://geoportal.kraj-jihocesky.gov.cz/portal/mapy/doprava-a-silnicni-hospodarstvi/zastavky-verejne-dopravy",
                note: "Dataset docs",
            },
        ]).await.map_err(|err| JckImportError::FailedToCreateSource {err})?;

        Ok(source)
    }
}
