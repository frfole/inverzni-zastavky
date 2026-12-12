use crate::database::DatabaseConnection;
use crate::importer::common::importer::{Importer, StopsImporter};
use crate::importer::idol::error::IdolImportError;
use crate::importer::idol::types::FeatureCollection;
use crate::importer::idol::{DATA_URL, IdolImporter};
use crate::model::sources::NewExternalStop;
use async_zip::base::read1::seek::ZipArchiveReader;
use futures::AsyncReadExt;
use futures::io::Cursor;
use reqwest::Client;
use tracing::debug_span;

impl IdolImporter {
    /// Downloads and imports data bus stops from IDOL
    ///
    /// # Arguments
    ///
    /// * `conn`: Database connection
    /// * `client`: Web client
    pub async fn import(
        &self,
        mut conn: DatabaseConnection,
        client: &Client,
    ) -> Result<(), IdolImportError> {
        // Get raw dataset
        let bytes = {
            // Create request
            let _span = debug_span!("Downloading dataset").entered();
            let request = client
                .get(DATA_URL)
                .build()
                .map_err(|err| IdolImportError::WebRequestFailed { err })?;
            // Send the request
            let response = client
                .execute(request)
                .await
                .map_err(|err| IdolImportError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| IdolImportError::WebRequestFailed { err })?;
            // Get response data
            response
                .bytes()
                .await
                .map_err(|err| IdolImportError::WebRequestFailed { err })?
        };

        // Process the raw data
        let stops = {
            // Extract relevant file (from zip)
            let span = debug_span!("Extracting GML file from archive").entered();
            let archive = ZipArchiveReader::open(Cursor::new(bytes))
                .await
                .map_err(|err| IdolImportError::FailedToReadZipArchive { err })?;
            let gml_file_idx = archive
                .find("zastavky_gml_wgs84.gml".as_bytes())
                .map_err(|err| IdolImportError::FailedToReadZipArchive { err })?
                .next()
                .ok_or(IdolImportError::GMLFileDoesNotExist {})?;
            // Save GML file content to buffer
            let mut buf_gml = String::new();
            archive
                .file_oneshot(gml_file_idx)
                .await
                .map_err(|err| IdolImportError::FailedToReadZipArchive { err })?
                .read_to_string(&mut buf_gml)
                .await
                .map_err(|err| IdolImportError::FailedToExtractGMLFile { err })?;
            span.exit();

            // Get relevant data by parsing the obtained GML file
            let _span = debug_span!("Parsing GML file").entered();
            quick_xml::de::from_str::<FeatureCollection>(&buf_gml)
                .map_err(|err| IdolImportError::FailedToParseGMLFile { err })?
                .feature_member
        };

        // Create the source if it does not exist yet
        let span = debug_span!("Creating source").entered();
        let source = self
            .create_source(&mut conn)
            .await
            .map_err(|err| IdolImportError::FailedToCreateSource { err })?;
        span.exit();

        // Delete old stops
        let span = debug_span!("Recreating stops").entered();
        self.clear_external_stops(&mut conn, source.id)
            .await
            .map_err(|err| IdolImportError::FailedToClearStops { err })?;

        // Insert created stops
        let stops = stops
            .iter()
            .map(|e| NewExternalStop {
                source: source.id,
                in_source_id: None,
                is_group_member: false,
                name: Some(e.stop.name.as_str()),
                wgs84_x: e.stop.lat,
                wgs84_y: e.stop.lon,
            })
            .collect::<Vec<_>>();
        self.insert_external_stops(&mut conn, stops)
            .await
            .map_err(|err| IdolImportError::FailedToInsertStops { err })?;
        span.exit();

        Ok(())
    }
}
