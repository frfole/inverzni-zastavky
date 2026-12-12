use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum JmkImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for JmkImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            JmkImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            JmkImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            JmkImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert stops: {err}")
            }
        }
    }
}

impl Error for JmkImportError {}
