use crate::database::DatabaseConnectionError;
use crate::routes::EndpointJson;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

/// Represent endpoint (web request handler) error
#[derive(Debug)]
pub enum EndpointError {
    /// Generic database error
    Database { err: diesel::result::Error },
    /// Failed to get database connection
    GetDatabaseConnection { err: DatabaseConnectionError },
}

impl EndpointError {
    /// Gets code of the error
    pub fn code(&self) -> &str {
        match self {
            EndpointError::Database { .. } | EndpointError::GetDatabaseConnection { .. } => {
                "database"
            }
        }
    }
}

impl Display for EndpointError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            EndpointError::Database { err } => {
                write!(f, "Database error: {err}")
            }
            EndpointError::GetDatabaseConnection { err } => {
                write!(f, "Failed to get database connection: {err}")
            }
        }
    }
}

impl Error for EndpointError {}

impl IntoResponse for EndpointError {
    fn into_response(self) -> Response {
        /// API response shape for error
        #[derive(Serialize)]
        struct ErrorResponse {
            code: String,
            message: Option<String>,
        }

        // Get status code, body and err (if it should be logged)
        let (status, body, err) = match &self {
            EndpointError::Database { .. } | EndpointError::GetDatabaseConnection { .. } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ErrorResponse {
                    code: self.code().to_string(),
                    message: Some("Database error".to_string()),
                },
                Some(self),
            ),
        };

        // Turn status code and body to response
        let mut response = (status, EndpointJson(body)).into_response();

        // Add error to internal response data (will not be sent do client)
        if let Some(err) = err {
            response.extensions_mut().insert(Arc::new(err));
        }

        response
    }
}
