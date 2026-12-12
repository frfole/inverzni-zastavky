use crate::database::DatabaseConnection;
use crate::importer::common::importer::{Importer, StopsImporter};
use crate::importer::pid::error::PidImportError;
use crate::importer::pid::types::PidStops;
use crate::importer::pid::{DATA_URL, PidImporter};
use crate::model::sources::NewExternalStop;
use reqwest::Client;
use std::io::Cursor;
use tracing::debug_span;

impl PidImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), PidImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| PidImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| PidImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| PidImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| PidImportError::WebRequestFailed { err })?
        };

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self
            .create_source(&mut conn)
            .await
            .map_err(|err| PidImportError::FailedToCreateSource { err })?;
        span.exit();

        // Process the response
        let mut stops = Vec::new();
        let pid_stops: PidStops = serde_json::from_reader(Cursor::new(bytes))
            .map_err(|err| PidImportError::FailedToParseData { err })?;
        for stop in &pid_stops.stop_groups {
            stops.push(NewExternalStop {
                source: source.id,
                is_group_member: true,
                in_source_id: None,
                wgs84_x: stop.avg_lat,
                wgs84_y: stop.avg_lon,
                name: Some(&stop.name),
            })
        }

        // Clear old stops
        self.clear_external_stops(&mut conn, source.id)
            .await
            .map_err(|err| PidImportError::FailedToClearStops { err })?;

        // Insert stops
        self.insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| PidImportError::FailedToInsertStops { err })?;

        Ok(())
    }
}
