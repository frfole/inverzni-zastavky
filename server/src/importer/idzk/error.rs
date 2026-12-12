use crate::importer::common::error::{ClearStopsError, CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum IdzkImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToClearStops { err: ClearStopsError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for IdzkImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            IdzkImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            IdzkImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            IdzkImportError::FailedToClearStops { err } => {
                write!(f, "Failed to clear old stops: {err}")
            }
            IdzkImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert stops: {err}")
            }
        }
    }
}

impl Error for IdzkImportError {}
