use crate::app::AppState;
use axum::Router;
use std::sync::Arc;

pub mod api;

pub struct AppRouter {}

impl AppRouter {
    pub fn make_api() -> Router<Arc<AppState>> {
        Router::new()
    }
}
