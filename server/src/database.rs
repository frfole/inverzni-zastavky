use deadpool::managed::PoolError;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncMigrationHarness, AsyncPgConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

// Embed migrations
const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

/// Database pool
pub type DatabasePool = deadpool::managed::Pool<AsyncDieselConnectionManager<AsyncPgConnection>>;
/// Database connection
pub type DatabaseConnection =
    deadpool::managed::Object<AsyncDieselConnectionManager<AsyncPgConnection>>;
/// Error when getting [`DatabaseConnection`] from [`DatabasePool`]
pub type DatabaseConnectionError = PoolError<diesel_async::pooled_connection::PoolError>;

/// Connects to the database
pub fn connect_database(database_url: String) -> Option<DatabasePool> {
    let connection_manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new(database_url);
    let connection_pool = match Pool::builder(connection_manager).build() {
        Ok(pool) => pool,
        Err(err) => {
            eprintln!("Failed to create database connection pool: {err}");
            return None;
        }
    };
    Some(connection_pool)
}

/// Runs pending migrations
pub async fn run_migrations(connection_pool: &DatabasePool) -> bool {
    // TODO: use database connection instead of pool
    let conn = match connection_pool.get().await {
        Ok(conn) => conn,
        Err(err) => {
            eprintln!("Failed to get database connection: {err}");
            return false;
        }
    };
    let mut harness = AsyncMigrationHarness::new(conn);
    if let Err(err) = harness.run_pending_migrations(MIGRATIONS) {
        eprintln!("Failed to run database migrations: {err}");
        false
    } else {
        true
    }
}
