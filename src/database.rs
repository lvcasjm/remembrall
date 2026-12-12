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

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    use sqlx::SqlitePool;

    async fn raw_pool() -> SqlitePool {
        let options = SqliteConnectOptions::from_str("sqlite::memory:")
            .expect("invalid sqlite url")
            .foreign_keys(true);

        SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .expect("failed to connect to in-memory sqlite")
    }

    #[tokio::test]
    async fn migrations_are_idempotent() {
        let pool = raw_pool().await;
        sqlx::migrate!().run(&pool).await.unwrap();
        sqlx::migrate!().run(&pool).await.unwrap();

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM category;")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 4);
    }
}
