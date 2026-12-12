use crate::database::DatabaseConnection;
use crate::importer::common::importer::{Importer, StopsImporter};
use crate::importer::idsok::error::IdsokImportError;
use crate::importer::idsok::{DATA_URL, IdsokImporter};
use crate::model::sources::NewExternalStop;
use geojson::{FeatureReader, GeometryValue};
use reqwest::Client;
use std::io::Cursor;
use tracing::debug_span;

impl IdsokImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), IdsokImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| IdsokImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| IdsokImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| IdsokImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| IdsokImportError::WebRequestFailed { err })?
        };

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self
            .create_source(&mut conn)
            .await
            .map_err(|err| IdsokImportError::FailedToCreateSource { err })?;
        span.exit();

        // Process the response
        let mut stops = Vec::new();
        let reader = FeatureReader::from_reader(Cursor::new(bytes));
        let features = reader.features().collect::<Vec<_>>();
        for feature in &features {
            let Ok(feature) = feature else { continue };
            let Some(geometry) = &feature.geometry else {
                continue;
            };
            let (x, y) = match &geometry.value {
                GeometryValue::Point { coordinates } => (coordinates[1], coordinates[0]),
                _ => continue,
            };
            stops.push(NewExternalStop {
                name: feature
                    .property("NAZEV_DLOUHY")
                    .map(|value| value.as_str())
                    .flatten(),
                wgs84_x: x,
                wgs84_y: y,
                source: source.id,
                in_source_id: feature
                    .property("OBJECTID")
                    .map(|value| value.as_i64())
                    .flatten()
                    .map(|value| value as i32),
                is_group_member: false,
            })
        }

        // Insert stops
        self.insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| IdsokImportError::FailedToInsertStops { err })?;

        Ok(())
    }
}
