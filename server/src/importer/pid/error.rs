use crate::importer::common::error::{ClearStopsError, CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum PidImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToParseData { err: serde_json::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToClearStops { err: ClearStopsError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for PidImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PidImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            PidImportError::FailedToParseData { err } => {
                write!(f, "Failed to parse data: {err}")
            }
            PidImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            PidImportError::FailedToClearStops { err } => {
                write!(f, "Failed to clear old stops: {err}")
            }
            PidImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert new stops: {err}")
            }
        }
    }
}

impl Error for PidImportError {}
