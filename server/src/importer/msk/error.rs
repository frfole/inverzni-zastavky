use crate::adapter::generic::error::GetGeoJsonError;
use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum MskImportError {
    DownloadDataset { err: GetGeoJsonError },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for MskImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            MskImportError::DownloadDataset { err } => {
                write!(f, "Failed to download dataset: {err}")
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
