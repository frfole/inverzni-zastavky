use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum PakImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToParseData { err: serde_json::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for PakImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PakImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            PakImportError::FailedToParseData { err } => {
                write!(f, "Failed to parse data: {err}")
            }
            PakImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            PakImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert new stops: {err}")
            }
        }
    }
}

impl Error for PakImportError {}
