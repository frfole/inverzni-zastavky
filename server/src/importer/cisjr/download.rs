use crate::importer::cisjr::CisjrImporter;
use crate::importer::cisjr::error::DownloadError;
use futures::StreamExt;
use reqwest::Client;
use tokio::io::AsyncWriteExt;
use tracing::trace_span;

// Source: https://data.gov.cz/zdroj/datov%C3%A9-sady/66003008/1224193757
const DATA_URL: &str = "https://portal.cisjr.cz/pub/netex/NeTEx_VerejnaLinkovaDoprava.zip";

impl CisjrImporter {
    /// Downloads file that contains all bus timetables
    pub async fn download_data(&self, web_client: &Client) -> Result<(), DownloadError> {
        let target_path = self.work_dir.join("bus-jdf.zip");

        // Create parent directories
        let span = trace_span!(
            "Creating parent directories",
            of_file = target_path.to_str()
        )
        .entered();
        tokio::fs::create_dir_all(&self.work_dir)
            .await
            .map_err(|e| DownloadError::FailedToCreateFile {
                err: e,
                path: target_path.clone(),
            })?;
        span.exit();

        let span = trace_span!("Sending get request", url = DATA_URL).entered();
        // Prepare GET request
        let request = web_client
            .get(DATA_URL)
            .build()
            .map_err(|e| DownloadError::WebRequestFailed { err: e })?;
        // Execute the request
        let response = web_client
            .execute(request)
            .await
            .map_err(|e| DownloadError::WebRequestFailed { err: e })?
            .error_for_status()
            .map_err(|e| DownloadError::WebRequestFailed { err: e })?;
        span.exit();

        // Create the file
        let span = trace_span!("Creating file", file = target_path.to_str()).entered();
        let mut file = tokio::fs::File::create(&target_path).await.map_err(|e| {
            DownloadError::FailedToCreateFile {
                err: e,
                path: target_path.clone(),
            }
        })?;
        span.exit();

        // Save the response to the file
        let span = trace_span!(
            "Saving response to file",
            url = DATA_URL,
            file = target_path.to_str()
        )
        .entered();
        let mut byte_stream = response.bytes_stream();
        while let Some(chunk) = byte_stream.next().await {
            let chunk = chunk.map_err(|e| DownloadError::WebRequestFailed { err: e })?;
            file.write_all(&chunk)
                .await
                .map_err(|e| DownloadError::FailedToWriteFile {
                    err: e,
                    path: target_path.clone(),
                })?;
        }
        file.flush()
            .await
            .map_err(|e| DownloadError::FailedToWriteFile {
                err: e,
                path: target_path.clone(),
            })?;
        span.exit();

        Ok(())
    }
}
