use crate::importer::common::error::{ClearStopsError, CreateSourceError, InsertStopsError};
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum JckImportError {
    WebRequestFailed {
        err: reqwest::Error,
    },
    FailedToExtractFiles {
        err: async_zip::error::ZipError,
        step: JckImportStep,
    },
    FileNotFoundInArchive {
        step: JckImportStep,
    },
    FailedToExtractFileStd {
        err: std::io::Error,
        step: JckImportStep,
    },
    FailedToCreateSource {
        err: CreateSourceError,
    },
    FailedToClearStops {
        err: ClearStopsError,
    },
    FailedToInsertStops {
        err: InsertStopsError,
    },
    FailedToReadShapefile {
        err: shapefile::Error,
    },
    FailedToReadDbfFile {
        err: shapefile::dbase::Error,
    },
}

#[derive(Debug)]
pub enum JckImportStep {
    ReadZipArchive,
    ExtractShpFile,
    ExtractDbfFile,
}

impl Display for JckImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            JckImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            JckImportError::FailedToExtractFiles { err, .. } => {
                // TODO: show step
                write!(f, "Failed to extract files {err}")
            }
            JckImportError::FileNotFoundInArchive { .. } => {
                // TODO: show step
                write!(f, "Failed to find file in the archive")
            }
            JckImportError::FailedToExtractFileStd { err, .. } => {
                // TODO: show step
                write!(f, "Failed to extract file {err}")
            }
            JckImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            JckImportError::FailedToClearStops { err } => {
                write!(f, "Failed to clear old stops: {err}")
            }
            JckImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert new stops: {err}")
            }
            JckImportError::FailedToReadShapefile { err } => {
                write!(f, "Failed to read shapefile: {err}")
            }
            JckImportError::FailedToReadDbfFile { err } => {
                write!(f, "Failed to read dbf file: {err}")
            }
        }
    }
}

impl Error for JckImportError {}
