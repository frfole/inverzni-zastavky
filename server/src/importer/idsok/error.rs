use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum IdsokImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for IdsokImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            IdsokImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            IdsokImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            IdsokImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert stops: {err}")
            }
        }
    }
}

impl Error for IdsokImportError {}
