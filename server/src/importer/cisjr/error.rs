use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::PathBuf;

#[derive(Debug)]
pub enum DownloadError {
    FailedToCreateFile { err: std::io::Error, path: PathBuf },
    WebRequestFailed { err: reqwest::Error },
    FailedToWriteFile { err: std::io::Error, path: PathBuf },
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
