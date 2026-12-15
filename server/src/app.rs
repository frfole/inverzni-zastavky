use crate::database::{DatabaseConnection, DatabaseConnectionError, DatabasePool};
use crate::importer::Importers;
use reqwest::Client;
use std::path::PathBuf;
use tracing::error;

/// Holds app state
pub struct AppState {
    web_client: Client,
    db_pool: DatabasePool,
    importers: Importers,
}

impl AppState {
    pub fn new(db_pool: DatabasePool) -> Option<Self> {
        let web_client = Client::builder().user_agent("InverzniZastavky").build();
        let web_client = match web_client {
            Ok(web_client) => web_client,
            Err(err) => {
                error!("Failed to create web client: {err}");
                return None;
            }
        };

        Some(Self {
            web_client,
            db_pool,
            importers: Importers::new(PathBuf::from("run")),
        })
    }

    // Gets web client that should be used to send web requests
    pub fn web_client(&self) -> &Client {
        &self.web_client
    }

    // Gets data importers
    pub fn importers(&self) -> &Importers {
        &self.importers
    }

    /// Gets database connection
    pub async fn db_conn(&self) -> Result<DatabaseConnection, DatabaseConnectionError> {
        self.db_pool.get().await
    }
}
