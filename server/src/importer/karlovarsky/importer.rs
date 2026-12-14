use crate::adapter::generic::GenericAdapter;
use crate::database::DatabaseConnection;
use crate::importer::common::importer::{Importer, StopsImporter};
use crate::importer::karlovarsky::error::KarlovarskyImportError;
use crate::importer::karlovarsky::{DATA_URL, KarlovarskyImporter};
use crate::model::sources::NewExternalStop;
use reqwest::Client;
use tracing::debug_span;

impl KarlovarskyImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), KarlovarskyImportError> {
        let reader = GenericAdapter::get_geojson(client, DATA_URL)
            .await
            .map_err(|err| KarlovarskyImportError::DownloadDataset { err })?;

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self
            .create_source(&mut conn)
            .await
            .map_err(|err| KarlovarskyImportError::FailedToCreateSource { err })?;
        span.exit();

        // Process the response
        let mut stops = Vec::new();
        let features = reader.features().collect::<Vec<_>>();
        for feature in &features {
            let Ok(a) = feature else { continue };
            stops.push(NewExternalStop {
                name: a.property("název").map(|value| value.as_str()).flatten(),
                wgs84_x: a
                    .property("y")
                    .map(|value| value.as_f64())
                    .flatten()
                    .expect("Stop should have location"),
                wgs84_y: a
                    .property("x")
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
        self.insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| KarlovarskyImportError::FailedToInsertStops { err })?;

        Ok(())
    }
}
