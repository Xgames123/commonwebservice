use actix_web::ResponseError;
use serde::Deserialize;
use thiserror::Error;

pub use sqlx;

#[derive(Error, Debug)]
#[error("Failed to access database")]
pub struct DbError(#[from] sqlx::Error);

impl ResponseError for DbError {}

pub trait DbResultExt<T> {
    fn into_db(self) -> Result<T, DbError>;
}
impl<T> DbResultExt<T> for Result<T, sqlx::Error> {
    /// Convert the sqlx error into a database error
    fn into_db(self) -> Result<T, DbError> {
        self.map_err(|e| e.into())
    }
}

fn max_connections_default() -> u32 {
    50
}

#[derive(Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "max_connections_default")]
    pub max_connections: u32,
    pub url: String,
}

#[macro_export]
macro_rules! setup_db {
    (___private___ migrate, $pool:ident, no_migrate) => {};
    (___private___ migrate, $pool:ident, migrate) => {
        sqlx::migrate!()
            .run(&$pool)
            .await
            .expect_display("Failed to migrate db");
    };

    ($migration_mode:ident, $config:expr) => {{
        async fn setup(config: $crate::db::DatabaseConfig) -> sqlx::Pool<sqlx::Postgres> {
            use sqlx::{Pool, Postgres, postgres::PgPoolOptions};
            use std::time::Duration;
            use $crate::{
                ExpectDisplay,
                config::parse_env_var,
                db::DatabaseConfig,
                tracing::info,
            };

            let max_connections = config.max_connections;
            let database_url = config.url;

            info!(max_connections, database_url, "Connecting to database...");

            let pool = PgPoolOptions::new()
                .max_connections(max_connections)
                .acquire_timeout(Duration::from_secs(2))
                .connect(&database_url)
                .await
                .unwrap();

            $crate::setup_db!(___private___ migrate, pool, $migration_mode);

            pool
        }
        setup($config)
    }};
}
