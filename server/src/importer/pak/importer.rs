use crate::database::DatabaseConnection;
use crate::importer::pak::error::PakImportError;
use crate::importer::pak::types::PakStops;
use crate::importer::pak::{DATA_URL, PakImporter};
use crate::importer::utils::{create_source, create_source_links, insert_external_stops};
use crate::model::sources::{NewExternalStop, NewSourceLink, Source};
use reqwest::Client;
use std::io::Cursor;
use tracing::debug_span;

impl PakImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), PakImportError> {
        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self.create_source(&mut conn).await?;
        span.exit();

        let mut offset = 0usize;
        loop {
            // Get raw dataset
            let bytes = {
                // Create request
                let _span = debug_span!("Downloading dataset").entered();
                let request = client
                    .get(format!("{}&resultOffset={}", DATA_URL, offset))
                    .build()
                    .map_err(|err| PakImportError::WebRequestFailed { err })?;
                // Send the request
                let response = client
                    .execute(request)
                    .await
                    .map_err(|err| PakImportError::WebRequestFailed { err })?
                    .error_for_status()
                    .map_err(|err| PakImportError::WebRequestFailed { err })?;
                // Get response data
                response
                    .bytes()
                    .await
                    .map_err(|err| PakImportError::WebRequestFailed { err })?
            };

            // Process the response
            let mut stops = Vec::new();
            let pak_stops: PakStops = serde_json::from_reader(Cursor::new(bytes))
                .map_err(|err| PakImportError::FailedToParseData { err })?;
            for stop in &pak_stops.features {
                stops.push(NewExternalStop {
                    source: source.id,
                    is_group_member: true,
                    in_source_id: Some(stop.attributes.object_id),
                    wgs84_x: stop.geometry.y,
                    wgs84_y: stop.geometry.x,
                    name: Some(stop.attributes.name.as_str()),
                })
            }

            // Insert stops
            insert_external_stops(&mut conn, stops)
                .await
                .map_err(|err| PakImportError::FailedToInsertStops { err })?;

            if pak_stops.features.is_empty() {
                // TODO: Avoid extra round trip: the response contains flag if there are still features after current result
                break;
            }
            offset += pak_stops.features.len();
        }

        Ok(())
    }

    /// Create source and its links for this importer
    ///
    /// # Arguments
    ///
    /// * `conn`: Database connection
    async fn create_source(&self, conn: &mut DatabaseConnection) -> Result<Source, PakImportError> {
        let source = create_source(conn, "pak-v1", "Zastávky Pardubický kraj")
            .await
            .map_err(|err| PakImportError::FailedToCreateSource { err })?;
        create_source_links(
            conn,
            vec![
                NewSourceLink {
                    source: source.id,
                    link: DATA_URL,
                    note: "Download link",
                },
                NewSourceLink {
                    source: source.id,
                    link: "https://data.pardubickykraj.cz/datasets/e37ccacd002d4909a0931ff62223d3b8/about",
                    note: "About dataset",
                },
            ],
        )
        .await
        .map_err(|err| PakImportError::FailedToCreateSource { err })?;

        Ok(source)
    }
}
