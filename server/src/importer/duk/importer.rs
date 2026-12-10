use crate::database::DatabaseConnection;
use crate::importer::duk::error::DukImportError;
use crate::importer::duk::types::StopsItemList;
use crate::importer::duk::{DATA_URL, DukImporter};
use crate::importer::utils::{
    clear_external_stops, create_source, create_source_links, insert_external_stops,
};
use crate::model::sources::{NewExternalStop, NewSourceLink, Source};
use reqwest::Client;
use std::io::Cursor;
use tracing::debug_span;

impl DukImporter {
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), DukImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| DukImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| DukImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| DukImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| DukImportError::WebRequestFailed { err })?
        };

        // Create the source
        let span = debug_span!("Creating source").entered();
        let source = self.create_source(&mut conn).await?;
        span.exit();

        // Process the response
        let mut stops = Vec::new();
        let a: StopsItemList = serde_json::from_reader(Cursor::new(bytes))
            .map_err(|err| DukImportError::FailedToParseData { err })?;
        for stop in &a.item_list {
            if let Some(lat) = stop.latitude
                && let Some(lon) = stop.longitude
            {
                stops.push(NewExternalStop {
                    source: source.id,
                    is_group_member: true,
                    in_source_id: None,
                    wgs84_x: lat,
                    wgs84_y: lon,
                    name: Some(&stop.name),
                })
            }
        }

        // Clear old stops
        clear_external_stops(&mut conn, source.id)
            .await
            .map_err(|err| DukImportError::FailedToClearStops { err })?;

        // Insert stops
        insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| DukImportError::FailedToInsertStops { err })?;

        Ok(())
    }

    /// Create source and its links for this importer
    ///
    /// # Arguments
    ///
    /// * `conn`: Database connection
    async fn create_source(&self, conn: &mut DatabaseConnection) -> Result<Source, DukImportError> {
        let source = create_source(conn, "duk-v1", "Zastávky DUK")
            .await
            .map_err(|err| DukImportError::FailedToCreateSource { err })?;
        create_source_links(conn, vec![
            NewSourceLink {
                source: source.id,
                link: DATA_URL,
                note: "Download link",
            },
            NewSourceLink {
                source: source.id,
                link: "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70892156%2F1fdd8e72bedfc2cf53c322f799937ef3",
                note: "NKD link",
            },
            NewSourceLink {
                source: source.id,
                link: "https://tabule.portabo.cz/api/v1-tabule",
                note: "API docs",
            },
        ]).await.map_err(|err| DukImportError::FailedToCreateSource {err})?;

        Ok(source)
    }
}
