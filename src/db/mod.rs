use actix_web::web::ThinData;
use figment::Figment;
use serde::Deserialize;
use sqlx::postgres::PgPoolOptions;

mod error;

use crate::ExpectDisplay;

pub use {error::*, sqlx};

pub type Db = ThinData<sqlx::PgPool>;

fn max_connections_default() -> u32 {
    50
}

#[derive(Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "max_connections_default")]
    pub database_max_connections: u32,
    pub database_url: String,
}

impl DatabaseConfig {
    pub fn load(figment: &Figment) -> Self {
        figment
            .extract()
            .expect_display("Failed to load DatabaseConfig")
    }
}

pub async fn init_sqlx_postgres(config: DatabaseConfig) -> Db {
    use std::time::Duration;

    use log::info;

    let max_connections = config.database_max_connections;
    let database_url = config.database_url;

    info!(
        "Connecting to database...  {} max_connections: {}",
        database_url, max_connections,
    );

    let pool = PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(2))
        .connect(&database_url)
        .await
        .unwrap();

    ThinData(pool)
}
