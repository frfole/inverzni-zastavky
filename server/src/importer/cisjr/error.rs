use quick_xml::DeError;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::PathBuf;

#[derive(Debug)]
pub enum DownloadError {
    FailedToCreateFile { err: std::io::Error, path: PathBuf },
    WebRequestFailed { err: reqwest::Error },
    FailedToWriteFile { err: std::io::Error, path: PathBuf },
}

#[derive(Debug)]
pub enum ImportError {
    FailedToOpenZipArchive {
        err: std::io::Error,
        path: PathBuf,
    },
    FailedToReadZipArchive {
        err: async_zip::error::ZipError,
        path: PathBuf,
    },
    FailedToReadZipArchiveStd {
        err: std::io::Error,
    },
    FailedToParseNetex {
        err: DeError,
    },
    DatabaseError {
        err: diesel::result::Error,
        step: ImportErrorStep,
    },
}

#[derive(Debug)]
pub enum ImportErrorStep {
    CreateLines,
    CreateLineStops,
    CreateStopDistances,
    CreateSequences,
    CreateSequenceStops,
}

impl Display for DownloadError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            DownloadError::FailedToCreateFile { err, path } => {
                write!(f, "Failed to create file {}: {err}", path.display())
            }
            DownloadError::WebRequestFailed { err } => {
                write!(f, "Web request failed: {err}")
            }
            DownloadError::FailedToWriteFile { err, path } => {
                write!(f, "Failed to write to file {}: {err}", path.display())
            }
        }
    }
}

impl Error for DownloadError {}

impl Display for ImportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ImportError::FailedToOpenZipArchive { err, path } => {
                write!(f, "Failed to open zip archive {}: {err}", path.display())
            }
            ImportError::FailedToReadZipArchive { err, path } => {
                write!(f, "Failed to read zip archive {}: {err}", path.display())
            }
            ImportError::FailedToReadZipArchiveStd { err } => {
                write!(f, "Failed to read zip archive: {err}")
            }
            ImportError::FailedToParseNetex { err } => {
                write!(f, "Failed to parse netex: {err}")
            }
            ImportError::DatabaseError { err, step } => match step {
                ImportErrorStep::CreateLines => {
                    write!(f, "Database error when creating lines: {err}")
                }
                ImportErrorStep::CreateLineStops => {
                    write!(f, "Database error when creating line stops: {err}")
                }
                ImportErrorStep::CreateStopDistances => {
                    write!(f, "Database error when creating stop distances: {err}")
                }
                ImportErrorStep::CreateSequences => {
                    write!(f, "Database error when creating sequence: {err}")
                }
                ImportErrorStep::CreateSequenceStops => {
                    write!(f, "Database error when creating sequence stops: {err}")
                }
            },
        }
    }
}

impl Error for ImportError {}
