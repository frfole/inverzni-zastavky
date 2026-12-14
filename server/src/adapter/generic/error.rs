use std::error::Error;
use std::fmt::{Display, Formatter};

/// Represents error of [`super::GenericAdapter::get_geojson`] call
#[derive(Debug)]
pub enum GetGeoJsonError {
    /// Web request related failure
    WebRequestFailed { err: reqwest::Error },
}

impl Display for GetGeoJsonError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            GetGeoJsonError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
        }
    }
}

impl Error for GetGeoJsonError {}
