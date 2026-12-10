use crate::database::DatabaseConnection;
use crate::importer::idzk::error::IdzkImportError;
use crate::importer::idzk::{DATA_URL, IdzkImporter};
use crate::importer::utils::{
    clear_external_stops, create_source, create_source_links, insert_external_stops,
};
use crate::model::sources::{NewExternalStop, NewSourceLink, Source};
use geojson::{FeatureReader, GeometryValue};
use reqwest::Client;
use std::io::Cursor;
use tracing::debug_span;

impl IdzkImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), IdzkImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| IdzkImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| IdzkImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| IdzkImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| IdzkImportError::WebRequestFailed { err })?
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
                    .property("name")
                    .map(|value| value.as_str())
                    .flatten(),
                wgs84_x: x,
                wgs84_y: y,
                source: source.id,
                in_source_id: None,
                is_group_member: true,
            })
        }

        // Clear old stops
        clear_external_stops(&mut conn, source.id)
            .await
            .map_err(|err| IdzkImportError::FailedToClearStops { err })?;

        // Insert stops
        insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| IdzkImportError::FailedToInsertStops { err })?;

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
    ) -> Result<Source, IdzkImportError> {
        let source = create_source(conn, "idzk-v1", "Zastávky IDZK")
            .await
            .map_err(|err| IdzkImportError::FailedToCreateSource { err })?;
        create_source_links(conn, vec![
            NewSourceLink {
                source: source.id,
                link: DATA_URL,
                note: "Download link",
            },
            NewSourceLink {
                source: source.id,
                link: "https://datahub.idzk.cz/dokumentace/geodata.html#zastavky-dle-druhu-dopravy",
                note: "Docs",
            }
        ]).await.map_err(|err| IdzkImportError::FailedToCreateSource {err})?;

        Ok(source)
    }
}
