use crate::database::DatabaseConnection;
use crate::importer::karlovarsky::error::KarlovarskyImportError;
use crate::importer::karlovarsky::{DATA_URL, KarlovarskyImporter};
use crate::importer::utils::{create_source, create_source_links, insert_external_stops};
use crate::model::sources::{NewExternalStop, NewSourceLink, Source};
use geojson::FeatureReader;
use reqwest::Client;
use std::io::Cursor;
use tracing::debug_span;

impl KarlovarskyImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), KarlovarskyImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| KarlovarskyImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| KarlovarskyImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| KarlovarskyImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| KarlovarskyImportError::WebRequestFailed { err })?
        };

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self.create_source(&mut conn).await?;
        span.exit();

        // Process the response
        let mut stops = Vec::new();
        let reader = FeatureReader::from_reader(Cursor::new(bytes));
        let features = reader.features().collect::<Vec<_>>();
        for feature in &features {
            let Ok(a) = feature else { continue };
            stops.push(NewExternalStop {
                name: a.property("Název").map(|value| value.as_str()).flatten(),
                wgs84_x: a
                    .property("x")
                    .map(|value| value.as_f64())
                    .flatten()
                    .expect("Stop should have location"),
                wgs84_y: a
                    .property("y")
                    .map(|value| value.as_f64())
                    .flatten()
                    .expect("Stop should have location"),
                source: source.id,
                in_source_id: a
                    .property("OBJECTID")
                    .map(|value| value.as_i64())
                    .flatten()
                    .map(|value| value as i32),
                is_group_member: true,
            })
        }

        // Insert stops
        insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| KarlovarskyImportError::FailedToInsertStops { err })?;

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
    ) -> Result<Source, KarlovarskyImportError> {
        let source = create_source(conn, "kvk-v1", "Zastávky Karlovarský kraj")
            .await
            .map_err(|err| KarlovarskyImportError::FailedToCreateSource { err })?;
        create_source_links(conn, vec![
            NewSourceLink {
                source: source.id,
                link: DATA_URL,
                note: "Download link",
            },
            NewSourceLink {
                source: source.id,
                link: "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70891168%2Fd8a1809eda2ad961cd7cb9cbae0c87e4",
                note: "NKD link",
            },
            NewSourceLink {
                source: source.id,
                link: "https://www.datazapad.cz/datasets/979283f4b7ec4b778b8eed7aab6917c3/about",
                note: "About the dataset",
            },
        ]).await.map_err(|err| KarlovarskyImportError::FailedToCreateSource {err})?;

        Ok(source)
    }
}
