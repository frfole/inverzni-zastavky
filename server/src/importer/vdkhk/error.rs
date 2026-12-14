use crate::adapter::generic::error::GetGeoJsonError;
use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum VdkhkImportError {
    DownloadDataset { err: GetGeoJsonError },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for VdkhkImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            VdkhkImportError::DownloadDataset { err } => {
                write!(f, "Failed to download dataset: {err}")
            }
            VdkhkImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            VdkhkImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert stops: {err}")
            }
        }
    }
}

impl Error for VdkhkImportError {}
