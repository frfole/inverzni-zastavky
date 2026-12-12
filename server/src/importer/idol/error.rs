use crate::importer::common::error::{ClearStopsError, CreateSourceError, InsertStopsError};
use quick_xml::DeError;
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum IdolImportError {
    WebRequestFailed { err: reqwest::Error },
    FailedToReadZipArchive { err: async_zip::error::ZipError },
    FailedToExtractGMLFile { err: std::io::Error },
    GMLFileDoesNotExist {},
    FailedToParseGMLFile { err: DeError },
    FailedToCreateSource { err: CreateSourceError },
    FailedToClearStops { err: ClearStopsError },
    FailedToInsertStops { err: InsertStopsError },
}

impl Display for IdolImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            IdolImportError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            IdolImportError::FailedToReadZipArchive { err } => {
                write!(f, "Failed to read archive: {err}")
            }
            IdolImportError::FailedToExtractGMLFile { err } => {
                write!(f, "Failed to extract GML file from archive: {err}")
            }
            IdolImportError::GMLFileDoesNotExist {} => {
                write!(f, "Archive does not contain GML file")
            }
            IdolImportError::FailedToParseGMLFile { err } => {
                write!(f, "Failed to parse GML file: {err}")
            }
            IdolImportError::FailedToCreateSource { err } => {
                write!(f, "Failed to create source: {err}")
            }
            IdolImportError::FailedToClearStops { err } => {
                write!(f, "Failed to clear stops: {err}")
            }
            IdolImportError::FailedToInsertStops { err } => {
                write!(f, "Failed to insert stops: {err}")
            }
        }
    }
}

impl Error for IdolImportError {}
