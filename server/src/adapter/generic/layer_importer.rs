use crate::adapter::generic::GenericAdapter;
use crate::adapter::generic::error::GetGeoJsonError;
use geojson::FeatureReader;
use reqwest::{Client, IntoUrl};
use std::io::Cursor;
use tokio_util::bytes::Bytes;
use tracing::debug_span;

impl GenericAdapter {
    /// Downloads layer as geojson and parses it
    ///
    /// # Arguments
    ///
    /// * `client`: Web client to use
    /// * `url`: URL to the geojson download link
    ///
    /// returns: Result<FeatureReader<Cursor<Bytes>>, GetGeoJsonError>
    pub async fn get_geojson<U>(
        client: &Client,
        url: U,
    ) -> Result<FeatureReader<Cursor<Bytes>>, GetGeoJsonError>
    where
        U: IntoUrl + tracing::Value,
    {
        let bytes = {
            let _span = debug_span!("Downloading dataset", url = url).entered();
            let request = client
                .get(url)
                .build()
                .map_err(|err| GetGeoJsonError::WebRequestFailed { err })?;
            let response = client
                .execute(request)
                .await
                .map_err(|err| GetGeoJsonError::WebRequestFailed { err })?
                .error_for_status()
                .map_err(|err| GetGeoJsonError::WebRequestFailed { err })?;
            response
                .bytes()
                .await
                .map_err(|err| GetGeoJsonError::WebRequestFailed { err })?
        };

        let reader = FeatureReader::from_reader(Cursor::new(bytes));
        Ok(reader)
    }
}
