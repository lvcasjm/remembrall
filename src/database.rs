use std::str::FromStr;

use crate::config::RemembrallConfig;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};

fn connect_options() -> anyhow::Result<SqliteConnectOptions> {
    let config: RemembrallConfig = confy::load("remembrall", None)?;

    let options = SqliteConnectOptions::from_str(&config.connection_url)?
        .create_if_missing(true)
        .foreign_keys(true);

    Ok(options)
}

pub async fn init() -> anyhow::Result<Pool<Sqlite>> {
    let pool = SqlitePoolOptions::new()
        .connect_with(connect_options()?)
        .await?;

    sqlx::migrate!().run(&pool).await?;

    Ok(pool)
}
