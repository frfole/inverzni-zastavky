use crate::app::AppState;
use crate::routes::api::stops::stops_area;
use crate::routes::error::EndpointError;
use axum::Router;
use axum::extract::FromRequest;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use std::sync::Arc;

pub mod api;
pub mod dto;
pub mod error;

pub struct AppRouter {}

impl AppRouter {
    pub fn make_api() -> Router<Arc<AppState>> {
        Router::new().route("/stops/area", get(stops_area))
    }
}

#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(EndpointError))]
pub struct EndpointJson<T>(T);

impl<T> IntoResponse for EndpointJson<T>
where
    axum::Json<T>: IntoResponse,
{
    fn into_response(self) -> Response {
        axum::Json(self.0).into_response()
    }
}
