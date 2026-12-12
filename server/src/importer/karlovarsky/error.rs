use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum KarlovarskyImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for KarlovarskyImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            KarlovarskyImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            KarlovarskyImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            KarlovarskyImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert stops: {err}")
            }
        }
    }
}

impl Error for KarlovarskyImportError {}
