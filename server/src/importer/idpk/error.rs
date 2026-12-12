use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum IdpkImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToParseData { err: serde_json::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for IdpkImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            IdpkImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            IdpkImportError::FailedToParseData { err } => {
                write!(f, "Failed to parse data: {err}")
            }
            IdpkImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            IdpkImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert new stops: {err}")
            }
        }
    }
}

impl Error for IdpkImportError {}
