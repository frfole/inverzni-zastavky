use crate::adapter::generic::error::GetGeoJsonError;
use crate::importer::common::error::{ClearStopsError, CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum JmkImportError {
    DownloadDataset { err: GetGeoJsonError },
    FailedToCreateSource { err: CreateSourceError },
    FailedToClearStops { err: ClearStopsError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for JmkImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            JmkImportError::DownloadDataset { err } => {
                write!(f, "Failed to download dataset: {err}")
            }
            JmkImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            JmkImportError::FailedToClearStops { err } => {
                write!(f, "Failed to clear stops: {err}")
            }
            JmkImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert stops: {err}")
            }
        }
    }
}

impl Error for JmkImportError {}
