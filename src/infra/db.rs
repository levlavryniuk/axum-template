use std::env;

use sqlorm::{Pool, sqlx::postgres::PgPoolOptions};
use tracing::info;

pub async fn init_db() -> anyhow::Result<Pool> {
    let database_url = env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    info!("Connected to database!");
    Ok(pool)
}
