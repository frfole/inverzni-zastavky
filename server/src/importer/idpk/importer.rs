use crate::database::DatabaseConnection;
use crate::importer::idpk::error::IdpkImportError;
use crate::importer::idpk::types::IdpkStops;
use crate::importer::idpk::{DATA_URL, IdpkImporter};
use crate::importer::utils::{create_source, create_source_links, insert_external_stops};
use crate::model::sources::{NewExternalStop, NewSourceLink, Source};
use reqwest::Client;
use std::io::Cursor;
use tracing::debug_span;

impl IdpkImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), IdpkImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| IdpkImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| IdpkImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| IdpkImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| IdpkImportError::WebRequestFailed { err })?
        };

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self.create_source(&mut conn).await?;
        span.exit();

        // Process the response
        let mut stops = Vec::new();
        let pid_stops: IdpkStops = serde_json::from_reader(Cursor::new(bytes))
            .map_err(|err| IdpkImportError::FailedToParseData { err })?;
        for stop in &pid_stops.features {
            stops.push(NewExternalStop {
                source: source.id,
                is_group_member: true,
                in_source_id: Some(stop.attributes.object_id),
                wgs84_x: stop.geometry.y,
                wgs84_y: stop.geometry.x,
                name: Some(&stop.attributes.name),
            })
        }

        // Insert stops
        insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| IdpkImportError::FailedToInsertStops { err })?;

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
    ) -> Result<Source, IdpkImportError> {
        let source = create_source(conn, "idpk-v1", "Zastávky IDP")
            .await
            .map_err(|err| IdpkImportError::FailedToCreateSource { err })?;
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
                    link: "https://mapy.plzensky-kraj.cz/gis/zastavky/",
                    note: "Map view",
                },
                NewSourceLink {
                    source: source.id,
                    link: "https://mapy.plzensky-kraj.cz/ArcGIS/rest/services/zastavky/MapServer",
                    note: "Map service",
                },
            ],
        )
        .await
        .map_err(|err| IdpkImportError::FailedToCreateSource { err })?;

        Ok(source)
    }
}
