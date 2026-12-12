use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum MskImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for MskImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            MskImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            MskImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            MskImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert stops: {err}")
            }
        }
    }
}

impl Error for MskImportError {}
