use crate::database::DatabaseConnection;
use crate::importer::common::error::{
    ClearStopsError, CreateSourceError, CreateSourceStep, InsertStopsError,
};
use crate::model::external_stops::NewExternalStop;
use crate::model::sources::{NewSource, NewSourceLink, Source};
use crate::schema;
use chrono::Utc;
use diesel::{BoolExpressionMethods, ExpressionMethods, SelectableHelper};
use diesel_async::RunQueryDsl;
use tracing::trace_span;

pub struct SourceLink<'a> {
    note: &'a str,
    link: &'a str,
}

impl SourceLink<'_> {
    pub const fn new<'a>(note: &'a str, link: &'a str) -> SourceLink<'a> {
        SourceLink { note, link }
    }
}

pub trait Importer<'a> {
    const IDENTIFIER: &'a str;
    const NAME: &'a str;
    const SOURCE_LINKS: &'a [SourceLink<'a>];

    /// Create source and its links for this importer
    ///
    /// # Arguments
    ///
    /// * `conn`: Database connection
    async fn create_source(
        &self,
        conn: &mut DatabaseConnection,
    ) -> Result<Source, CreateSourceError> {
        // Create the source
        // If the source already exist (source identifier) its metadata gets updated.
        // Source will be returned if:
        // - did not exist and was created,
        // - did exist and was updated,
        // - did exist and was not update

        let span = trace_span!(
            "Creating source",
            identifer = Self::IDENTIFIER,
            name = Self::NAME
        )
        .entered();
        let source = diesel::insert_into(schema::sources::table)
            .values(NewSource {
                name: Self::NAME,
                identifier: Self::IDENTIFIER,
                imported_at: Utc::now().naive_utc(),
            })
            .on_conflict(diesel::upsert::on_constraint("sources__uk_identifier"))
            .do_update()
            .set((
                schema::sources::name.eq(diesel::upsert::excluded(schema::sources::name)),
                schema::sources::imported_at
                    .eq(diesel::upsert::excluded(schema::sources::imported_at)),
            ))
            .returning(Source::as_returning())
            .get_result(conn)
            .await
            .map_err(|err| CreateSourceError::DatabaseError {
                err,
                step: CreateSourceStep::CreateSource,
            })?;

        // Insert links associated with the source
        diesel::insert_into(schema::source_links::table)
            .values(
                Self::SOURCE_LINKS
                    .iter()
                    .map(|link| NewSourceLink {
                        source: source.id,
                        link: link.link,
                        note: link.note,
                    })
                    .collect::<Vec<_>>(),
            )
            .on_conflict(diesel::upsert::on_constraint("source_links__uk_link"))
            .do_update()
            .set(
                schema::source_links::note.eq(diesel::upsert::excluded(schema::source_links::note)),
            )
            .execute(conn)
            .await
            .map_err(|err| CreateSourceError::DatabaseError {
                err,
                step: CreateSourceStep::CreateSourceLinks,
            })?;

        // Delete old links
        diesel::delete(schema::source_links::table)
            .filter(schema::source_links::source.eq(source.id).and(
                schema::source_links::link.ne_all(Self::SOURCE_LINKS.iter().map(|link| link.link)),
            ))
            .execute(conn)
            .await
            .map_err(|err| CreateSourceError::DatabaseError {
                err,
                step: CreateSourceStep::CreateSourceLinks,
            })?;
        span.exit();

        Ok(source)
    }
}

pub trait StopsImporter {
    /// Insert external stops. If the (source, id of the stop in the source) exist, its metadata get update, otherwise
    /// the stop gets inserted.
    ///
    /// # Arguments
    ///
    /// * `conn` Database connection
    /// * `stops` Stops to create
    async fn insert_external_stops<'a>(
        &self,
        conn: &mut DatabaseConnection,
        stops: Vec<NewExternalStop<'a>>,
    ) -> Result<(), InsertStopsError> {
        diesel::insert_into(schema::external_stops::table)
            .values(stops)
            .on_conflict(diesel::upsert::on_constraint("external_stops__uk_source"))
            .do_update()
            .set((
                schema::external_stops::name
                    .eq(diesel::upsert::excluded(schema::external_stops::name)),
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

    /// Deletes stops from certain source
    ///
    /// # Arguments
    ///
    /// * `conn` Database connection
    /// * `source` ID of the source to delete stops of
    async fn clear_external_stops(
        &self,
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
}
