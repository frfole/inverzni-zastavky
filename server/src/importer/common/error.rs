use std::error::Error;
use std::fmt::{Display, Formatter};

/// Represents an error of [`super::importer::Importer::create_source`]
#[derive(Debug)]
pub enum CreateSourceError {
    /// Database related error
    DatabaseError {
        /// Parent error
        err: diesel::result::Error,
        /// Step at which the error occurred
        step: CreateSourceStep,
    },
}

/// Represents a step of [`super::importer::Importer::create_source`]
#[derive(Debug)]
pub enum CreateSourceStep {
    /// Source is getting created
    CreateSource,
    /// Links of a source are being created
    CreateSourceLinks,
    /// Old links of a source are being deleted
    DeleteOldSourceLinks,
}

impl Display for CreateSourceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            CreateSourceError::DatabaseError { err, step } => {
                let step = match step {
                    CreateSourceStep::CreateSource => "creating source",
                    CreateSourceStep::CreateSourceLinks => "creating source links",
                    CreateSourceStep::DeleteOldSourceLinks => "deleting old source links",
                };
                write!(f, "Database error while {step}: {err}")
            }
        }
    }
}

impl Error for CreateSourceError {}

/// Represents an error of [`super::importer::StopsImporter::insert_external_stops`]
#[derive(Debug)]
pub enum InsertStopsError {
    /// Database related error
    DatabaseError { err: diesel::result::Error },
}

impl Display for InsertStopsError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            InsertStopsError::DatabaseError { err } => {
                write!(f, "Database error while inserting stops: {err}")
            }
        }
    }
}

impl Error for InsertStopsError {}

/// Represents an error of [`super::importer::StopsImporter::clear_external_stops`]
#[derive(Debug)]
pub enum ClearStopsError {
    /// Database related error
    DatabaseError { err: diesel::result::Error },
}

impl Display for ClearStopsError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ClearStopsError::DatabaseError { err } => {
                write!(f, "Database error while clearing stops: {err}")
            }
        }
    }
}

impl Error for ClearStopsError {}
