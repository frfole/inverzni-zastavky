use crate::adapter::generic::error::GetGeoJsonError;
use crate::importer::common::error::{CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum KarlovarskyImportError {
    DownloadDataset { err: GetGeoJsonError },
    FailedToCreateSource { err: CreateSourceError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for KarlovarskyImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            KarlovarskyImportError::DownloadDataset { err } => {
                write!(f, "Failed to download dataset: {err}")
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
