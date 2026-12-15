use crate::app::AppState;
use crate::routes::EndpointJson;
use crate::routes::dto::geo::Point;
use crate::routes::dto::stops::ExternalStop;
use crate::routes::error::EndpointError;
use crate::{model, schema};
use axum::extract::{Query, State};
use diesel::{BoolExpressionMethods, ExpressionMethods};
use diesel::{HasQuery, QueryDsl};
use diesel_async::RunQueryDsl;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Query data for [`stops_area`] endpoint
#[derive(Deserialize, Debug)]
#[serde(default)]
pub struct GetStopsArea {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    pub limit: i64,
    pub offset: i64,
}

impl Default for GetStopsArea {
    fn default() -> Self {
        Self {
            x_min: -90.0,
            x_max: 90.0,
            y_min: -180.0,
            y_max: 180.0,
            limit: 1000,
            offset: 0,
        }
    }
}

/// Response of [`stops_area`]
#[derive(Serialize, Debug)]
pub struct ResStopsArea {
    reached_limit: bool,
    stops: Vec<ExternalStop>,
}

/// Gets stops in the given area
pub async fn stops_area(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetStopsArea>,
) -> Result<EndpointJson<ResStopsArea>, EndpointError> {
    // Get database connection
    let mut conn = state
        .db_conn()
        .await
        .map_err(|err| EndpointError::GetDatabaseConnection { err })?;
    // Get stops in the area
    let stops = model::external_stops::ExternalStop::query()
        .filter(
            schema::external_stops::wgs84_x
                .ge(query.x_min)
                .and(schema::external_stops::wgs84_x.le(query.x_max))
                .and(schema::external_stops::wgs84_y.ge(query.y_min))
                .and(schema::external_stops::wgs84_y.le(query.y_max)),
        )
        .offset(query.offset)
        .limit(query.limit)
        .load(&mut conn)
        .await
        .map_err(|err| EndpointError::Database { err })?;
    // Create response
    Ok(EndpointJson(ResStopsArea {
        reached_limit: stops.len() >= query.limit as usize,
        stops: stops
            .into_iter()
            .map(|stop| {
                ExternalStop::new(
                    stop.id,
                    stop.source,
                    stop.name,
                    Point::new(stop.wgs84_x, stop.wgs84_y),
                    stop.is_group_member,
                )
            })
            .collect(),
    }))
}
