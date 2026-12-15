pub mod adapter;
mod app;
pub mod database;
pub mod importer;
pub mod model;
pub mod routes;
pub mod schema;

use crate::app::AppState;
use crate::database::{connect_database, run_migrations};
use crate::routes::AppRouter;
use crate::routes::error::EndpointError;
use axum::Router;
use clap::Parser;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{Level, debug, error, info, info_span};
use tracing_subscriber::FmtSubscriber;
use tracing_subscriber::fmt::format::FmtSpan;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Environment file
    #[arg(default_value = ".server.env")]
    env_file: PathBuf,
    /// Downloads data from CISJR
    #[arg(long, action)]
    import_cisjr_download: bool,
    /// Imports data from CISJR
    #[arg(long, action)]
    import_cisjr_import: bool,
    /// Imports data from IDOL
    #[arg(long, action)]
    import_idol: bool,
    /// Imports data from Karlovarský kraj
    #[arg(long, action)]
    import_karlovarsky: bool,
    /// Imports data from VDKHK
    #[arg(long, action)]
    import_vdkhk: bool,
    /// Imports data from DUK
    #[arg(long, action)]
    import_duk: bool,
    /// Imports data from PID
    #[arg(long, action)]
    import_pid: bool,
    /// Imports data from JcK
    #[arg(long, action)]
    import_jck: bool,
    /// Imports data from Msk
    #[arg(long, action)]
    import_msk: bool,
    /// Imports data from IDPK
    #[arg(long, action)]
    import_idpk: bool,
    /// Imports data from Pardubický kraj
    #[arg(long, action)]
    import_pak: bool,
    /// Imports data for IDSOK
    #[arg(long, action)]
    import_idsok: bool,
    /// Imports data for IDS JMK
    #[arg(long, action)]
    import_jmk: bool,
    /// Imports data from IDZK
    #[arg(long, action)]
    import_idzk: bool,
    /// Runs without starting web server
    #[arg(long, action)]
    no_web_server: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Configure logging
    let tracing_subscriber = FmtSubscriber::builder()
        .with_span_events(FmtSpan::ENTER | FmtSpan::EXIT)
        .with_max_level(Level::DEBUG)
        .finish();
    if let Err(err) = tracing::subscriber::set_global_default(tracing_subscriber) {
        eprintln!("Failed to setup logger: {err}");
        return;
    }

    debug!(
        file = args.env_file.to_str(),
        "Loading environment variables from file"
    );
    if let Err(err) = dotenvy::from_filename(&args.env_file) {
        error!(
            file = args.env_file.to_str(),
            "Failed to load environment variables from file: {err}"
        );
        return;
    }
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(value) => value,
        Err(err) => {
            error!("Environment variable DATABASE_URL is not set or is invalid: {err}");
            return;
        }
    };

    let span = info_span!("Connecting to database").entered();
    let Some(connection_pool) = connect_database(database_url) else {
        return;
    };
    span.exit();

    let span = info_span!("Running migrations").entered();
    if !run_migrations(&connection_pool).await {
        return;
    }
    span.exit();

    let span = info_span!("Initializing app state").entered();
    let Some(state) = AppState::new(connection_pool) else {
        return;
    };
    span.exit();

    let mut db_conn = state
        .db_conn()
        .await
        .expect("Failed to get database connection");
    // TODO: move out of main
    if args.import_cisjr_download {
        if let Err(err) = state
            .importers()
            .cisjr()
            .download_data(state.web_client())
            .await
        {
            error!("Failed to download CISJR data: {err}");
        }
    }
    if args.import_cisjr_import {
        if let Err(err) = state.importers().cisjr().import(&mut db_conn).await {
            error!("Failed to import CISJR data: {err}");
        }
    }
    if args.import_idol {
        if let Err(err) = state
            .importers()
            .idol()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import IDOL data: {err}");
        }
    }
    if args.import_karlovarsky {
        if let Err(err) = state
            .importers()
            .karlovarsky()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from Karlovarsky region: {err}");
        }
    }
    if args.import_vdkhk {
        if let Err(err) = state
            .importers()
            .vdkhk()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from VDKHK: {err}");
        }
    }
    if args.import_duk {
        if let Err(err) = state
            .importers()
            .duk()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from DUK: {err}");
        }
    }
    if args.import_pid {
        if let Err(err) = state
            .importers()
            .pid()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from PID: {err}");
        }
    }
    if args.import_jck {
        if let Err(err) = state
            .importers()
            .jck()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from Jihočeský region: {err}");
        }
    }
    if args.import_msk {
        if let Err(err) = state
            .importers()
            .msk()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from Moravskoslezský region: {err}");
        }
    }
    if args.import_idpk {
        if let Err(err) = state
            .importers()
            .idpk()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from IDPK: {err}");
        }
    }
    if args.import_pak {
        if let Err(err) = state
            .importers()
            .pak()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from Pardubický kraj: {err}");
        }
    }
    if args.import_idsok {
        if let Err(err) = state
            .importers()
            .idsok()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data for IDSOK: {err}");
        }
    }
    if args.import_jmk {
        if let Err(err) = state
            .importers()
            .jmk()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data for IDS JMK: {err}");
        }
    }
    if args.import_idzk {
        if let Err(err) = state
            .importers()
            .idzk()
            .import(&mut db_conn, state.web_client())
            .await
        {
            error!("Failed to import data from IDZK: {err}");
        }
    }

    if !args.no_web_server {
        run_server(state).await;
    }
}

/// Runs the web server
async fn run_server(state: AppState) {
    // Get bind address for the web server
    let bind_addr = std::env::var("WEB_BIND").unwrap_or_else(|err| {
        eprintln!(
            "Failed to get bind address from env variables for web server, falling back to localhost:8080: {err}"
        );
        String::from("localhost:8080")
    });
    info!(bind = bind_addr, "Starting web server");

    // Create router for web server
    let router = Router::new()
        .nest("/api", AppRouter::make_api())
        .with_state(Arc::new(state))
        .layer(axum::middleware::from_fn(log_server_errors));

    // Create listener
    let listener = TcpListener::bind(bind_addr).await.expect("Failed to bind");

    // Start web server
    axum::serve(listener, router)
        .await
        .expect("Failed to serve web server");
}

/// Web server middleware that logs endpoint errors
async fn log_server_errors(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let response = next.run(request).await;
    // If the response has EndpointError, log it
    if let Some(err) = response.extensions().get::<Arc<EndpointError>>() {
        error!(?err, "Error occurred, while processing request");
    }
    response
}
