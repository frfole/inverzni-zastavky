use quick_xml::DeError;
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum IdolImportError {
    WebRequestFailed {
        err: reqwest::Error,
    },
    FailedToReadZipArchive {
        err: async_zip::error::ZipError,
    },
    FailedToExtractGMLFile {
        err: std::io::Error,
    },
    GMLFileDoesNotExist {},
    FailedToParseGMLFile {
        err: DeError,
    },
    DatabaseError {
        err: diesel::result::Error,
        step: IdolImportStep,
    },
}

#[derive(Debug)]
pub enum IdolImportStep {
    CreateSource,
    GetCreatedSource,
    CreateSourceLinks,
    DeleteOldStops,
    CreateStops,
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
            IdolImportError::DatabaseError { err, step } => {
                let step = match step {
                    IdolImportStep::CreateSource => "creating source",
                    IdolImportStep::GetCreatedSource => "getting created source",
                    IdolImportStep::CreateSourceLinks => "creating source links",
                    IdolImportStep::DeleteOldStops => "deleting old stops",
                    IdolImportStep::CreateStops => "creating new stops",
                };
                write!(f, "Database error while {step}: {err}")
            }
        }
    }
}

impl Error for IdolImportError {}
