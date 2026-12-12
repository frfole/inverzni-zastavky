use crate::database::DatabaseConnection;
use crate::importer::common::importer::{Importer, StopsImporter};
use crate::importer::jmk::error::JmkImportError;
use crate::importer::jmk::{DATA_URL, JmkImporter};
use crate::model::sources::NewExternalStop;
use geojson::{FeatureReader, GeometryValue};
use proj::Proj;
use reqwest::Client;
use std::io::Cursor;
use tracing::debug_span;

impl JmkImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), JmkImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| JmkImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| JmkImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| JmkImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| JmkImportError::WebRequestFailed { err })?
        };

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self
            .create_source(&mut conn)
            .await
            .map_err(|err| JmkImportError::FailedToCreateSource { err })?;
        span.exit();

        let proj = Proj::new_known_crs("EPSG:3857", "EPSG:4326", None)
            .expect("Failed to create projection");

        // Process the response
        let mut stops = Vec::new();
        let reader = FeatureReader::from_reader(Cursor::new(bytes));
        let features = reader.features().collect::<Vec<_>>();
        for feature in &features {
            let Ok(feature) = feature else { continue };
            if feature
                .property("location_type")
                .is_some_and(|value| value.as_i64().is_some_and(|value| value != 1))
            {
                // `location_type = 1` is for central point of station
                continue;
            }
            let Some(geometry) = &feature.geometry else {
                continue;
            };
            let (y, x) = match &geometry.value {
                GeometryValue::Point { coordinates } => proj
                    .convert((coordinates[0], coordinates[1]))
                    .expect("Failed to project"),
                _ => continue,
            };
            stops.push(NewExternalStop {
                name: feature
                    .property("stop_name")
                    .map(|value| value.as_str())
                    .flatten(),
                wgs84_x: x,
                wgs84_y: y,
                source: source.id,
                in_source_id: None,
                is_group_member: false,
            })
        }

        // Insert stops
        self.insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| JmkImportError::FailedToInsertStops { err })?;

        Ok(())
    }
}
