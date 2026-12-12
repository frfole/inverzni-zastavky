use crate::importer::common::error::{ClearStopsError, CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum DukImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToParseData { err: serde_json::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToClearStops { err: ClearStopsError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for DukImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            DukImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            DukImportError::FailedToParseData { err } => {
                write!(f, "Failed to parse data: {err}")
            }
            DukImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            DukImportError::FailedToClearStops { err } => {
                write!(f, "Failed to clear old stops: {err}")
            }
            DukImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert new stops: {err}")
            }
        }
    }
}

impl Error for DukImportError {}
