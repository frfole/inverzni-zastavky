use crate::adapter::generic::GenericAdapter;
use crate::database::DatabaseConnection;
use crate::importer::common::importer::{Importer, StopsImporter};
use crate::importer::msk::error::MskImportError;
use crate::importer::msk::{DATA_URL, MskImporter};
use crate::model::sources::NewExternalStop;
use geojson::GeometryValue;
use reqwest::Client;
use tracing::debug_span;

impl MskImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), MskImportError> {
        let reader = GenericAdapter::get_geojson(client, DATA_URL)
            .await
            .map_err(|err| MskImportError::DownloadDataset { err })?;

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self
            .create_source(&mut conn)
            .await
            .map_err(|err| MskImportError::FailedToCreateSource { err })?;
        span.exit();

        // Process the response
        let mut stops = Vec::new();
        let features = reader.features().collect::<Vec<_>>();
        for feature in &features {
            let Ok(feature) = feature else { continue };
            let Some(geometry) = &feature.geometry else {
                continue;
            };
            let (n, x, y) = match &geometry.value {
                GeometryValue::Point { coordinates } => (0.0, coordinates[1], coordinates[0]),
                GeometryValue::MultiPoint { coordinates } => coordinates
                    .iter()
                    .fold((0.0, 0.0, 0.0), |a, c| (a.0 + 1.0, a.1 + c[1], a.2 + c[2])),
                _ => (0.0, 0.0, 0.0),
            };
            if n == 0.0 {
                continue;
            }
            stops.push(NewExternalStop {
                name: feature
                    .property("NAZ_ZAS")
                    .map(|value| value.as_str())
                    .flatten(),
                wgs84_x: x / n,
                wgs84_y: y / n,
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
            .map_err(|err| MskImportError::FailedToInsertStops { err })?;

        Ok(())
    }
}
