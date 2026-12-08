use crate::database::DatabaseConnection;
use crate::model::sources::{NewExternalStop, NewSource, NewSourceLink, Source};
use crate::schema;
use chrono::Utc;
use diesel::{ExpressionMethods, SelectableHelper};
use diesel_async::RunQueryDsl;
use std::error::Error;
use std::fmt::{Display, Formatter};
use tracing::trace_span;

/// Represents an error of [`create_source`]
#[derive(Debug)]
pub enum CreateSourceError {
    /// Database related error
    DatabaseError {
        /// Parent error
        err: diesel::result::Error,
        /// Step at which the error occured
        step: CreateSourceStep,
    },
}

/// Represents a step of [`create_source`]
#[derive(Debug)]
pub enum CreateSourceStep {
    /// Source is getting created
    CreateSource,
    /// Source is being obtained
    GetCreatedSource,
    /// Links of a source are being created
    CreateSourceLinks,
}

impl Display for CreateSourceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            CreateSourceError::DatabaseError { err, step } => {
                let step = match step {
                    CreateSourceStep::CreateSource => "creating source",
                    CreateSourceStep::GetCreatedSource => "getting created source",
                    CreateSourceStep::CreateSourceLinks => "creating source links",
                };
                write!(f, "Database error while {step}: {err}")
            }
        }
    }
}

impl Error for CreateSourceError {}

/// Create source and its links for this importer also sets its import_at value to current time.
///
/// # Arguments
///
/// * `conn`: Database connection
/// * `identifier`: Identifier to be used for the source
/// * `name`: Name of the source
///
/// returns: Result<Source, CreateSourceError> The created source or error
pub async fn create_source<'a>(
    conn: &mut DatabaseConnection,
    identifier: &'a str,
    name: &'a str,
) -> Result<Source, CreateSourceError> {
    // Create the source
    // If the source already exist (source identifier) its metadata gets updated.
    // Source will be returned if:
    // - did not exist and was created,
    // - did exist and was updated,
    // - did exist and was not update
    let span = trace_span!("Creating source", identifer = identifier, name = name).entered();
    let source = diesel::insert_into(schema::sources::table)
        .values(NewSource {
            name,
            identifier,
            imported_at: Utc::now().naive_utc(),
        })
        .on_conflict(diesel::upsert::on_constraint("sources__uk_identifier"))
        .do_update()
        .set((
            schema::sources::name.eq(diesel::upsert::excluded(schema::sources::name)),
            schema::sources::imported_at.eq(diesel::upsert::excluded(schema::sources::imported_at)),
        ))
        .returning(Source::as_returning())
        .get_result(conn)
        .await
        .map_err(|err| CreateSourceError::DatabaseError {
            err,
            step: CreateSourceStep::CreateSource,
        })?;
    span.exit();

    Ok(source)
}

/// Adds links for a source. If the source-link pair already exist, metadata get updated, otherwise new link will get
/// inserted. Old links will not be deleted.
///
/// # Arguments
///
/// * `conn`: Database connection
/// * `links`: Links to create
///
/// returns: Result<(), CreateSourceError>
pub async fn create_source_links<'a>(
    conn: &mut DatabaseConnection,
    links: Vec<NewSourceLink<'a>>,
) -> Result<(), CreateSourceError> {
    diesel::insert_into(schema::source_links::table)
        .values(links)
        .on_conflict(diesel::upsert::on_constraint("source_links__uk_link"))
        .do_update()
        .set(schema::source_links::note.eq(diesel::upsert::excluded(schema::source_links::note)))
        .execute(conn)
        .await
        .map_err(|err| CreateSourceError::DatabaseError {
            err,
            step: CreateSourceStep::CreateSourceLinks,
        })?;
    Ok(())
}

/// Represents an error of [`insert_external_stops`]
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

/// Insert external stops. If the (source, id of the stop in the source) exist, its metadata get update, otherwise
/// the stop gets inserted.
///
/// # Arguments
///
/// * `conn` Database connection
/// * `stops` Stops to create
pub async fn insert_external_stops<'a>(
    conn: &mut DatabaseConnection,
    stops: Vec<NewExternalStop<'a>>,
) -> Result<(), InsertStopsError> {
    diesel::insert_into(schema::external_stops::table)
        .values(stops)
        .on_conflict(diesel::upsert::on_constraint("external_stops__uk_source"))
        .do_update()
        .set((
            schema::external_stops::name.eq(diesel::upsert::excluded(schema::external_stops::name)),
            schema::external_stops::wgs84_x
                .eq(diesel::upsert::excluded(schema::external_stops::wgs84_x)),
            schema::external_stops::wgs84_y
                .eq(diesel::upsert::excluded(schema::external_stops::wgs84_y)),
            schema::external_stops::is_group_member.eq(diesel::upsert::excluded(
                schema::external_stops::is_group_member,
            )),
        ))
        .execute(conn)
        .await
        .map_err(|err| InsertStopsError::DatabaseError { err })?;
    Ok(())
}

/// Represents an error of [`clear_external_stops`]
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

/// Deletes stops from certain source
///
/// # Arguments
///
/// * `conn` Database connection
/// * `source` ID of the source to delete stops of
pub async fn clear_external_stops(
    conn: &mut DatabaseConnection,
    source: i32,
) -> Result<(), ClearStopsError> {
    diesel::delete(schema::external_stops::table)
        .filter(schema::external_stops::source.eq(source))
        .execute(conn)
        .await
        .map_err(|err| ClearStopsError::DatabaseError { err })?;
    Ok(())
}
