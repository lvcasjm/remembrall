use std::str::FromStr;

use chrono::{NaiveDate, NaiveDateTime};
use remembrall::{category, media};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};

fn timestamp(year: i32, month: u32, day: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(year, month, day)
        .expect("valid date")
        .and_hms_opt(0, 0, 0)
        .expect("valid time")
}

async fn legacy_pool() -> SqlitePool {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")
        .expect("invalid sqlite url")
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("failed to connect to in-memory sqlite");

    sqlx::query(
        "
        CREATE TABLE media (
            id INTEGER PRIMARY KEY,
            title VARCHAR(255) NOT NULL,
            description VARCHAR(255) NOT NULL,
            media_type VARCHAR(255) NOT NULL,
            completed_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        ",
    )
    .execute(&pool)
    .await
    .expect("failed to create legacy media table");

    pool
}

async fn insert_legacy_media(
    pool: &SqlitePool,
    id: i32,
    title: &str,
    description: &str,
    media_type: &str,
    completed_at: NaiveDateTime,
) {
    sqlx::query(
        "
        INSERT INTO media (id, title, description, media_type, completed_at)
        VALUES (?, ?, ?, ?, ?);
        ",
    )
    .bind(id)
    .bind(title)
    .bind(description)
    .bind(media_type)
    .bind(completed_at)
    .execute(pool)
    .await
    .expect("failed to insert legacy media");
}

#[tokio::test]
async fn migrates_existing_media_to_categories() {
    let pool = legacy_pool().await;

    let movie_date = timestamp(2024, 1, 1);
    let podcast_date = timestamp(2024, 2, 2);

    insert_legacy_media(&pool, 1, "Dune", "A desert planet", "Movie", movie_date).await;
    insert_legacy_media(
        &pool,
        2,
        "Hard Fork",
        "A tech podcast",
        "Podcast",
        podcast_date,
    )
    .await;

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("failed to run migrations");

    let media = media::list::list(&pool)
        .await
        .expect("failed to list media");

    assert_eq!(media.len(), 2);

    let dune = media
        .iter()
        .find(|item| item.title == "Dune")
        .expect("Dune should survive the migration");
    assert_eq!(dune.id, 1);
    assert_eq!(dune.description, "A desert planet");
    assert_eq!(dune.completed_at, movie_date);
    assert_eq!(dune.category_title, "Movie");

    let podcast = media
        .iter()
        .find(|item| item.title == "Hard Fork")
        .expect("Podcast media should survive the migration");
    assert_eq!(podcast.id, 2);
    assert_eq!(podcast.description, "A tech podcast");
    assert_eq!(podcast.completed_at, podcast_date);
    assert_eq!(podcast.category_title, "Podcast");

    let category_titles: Vec<String> = category::list::list(&pool)
        .await
        .expect("failed to list categories")
        .into_iter()
        .map(|category| category.title)
        .collect();

    assert_eq!(
        category_titles,
        vec!["Book", "Game", "Movie", "Podcast", "Series"]
    );

    let media_columns: Vec<String> = sqlx::query("PRAGMA table_info(media);")
        .map(|row: sqlx::sqlite::SqliteRow| row.get("name"))
        .fetch_all(&pool)
        .await
        .expect("failed to inspect media schema");

    assert!(media_columns.iter().any(|column| column == "category_id"));
    assert!(!media_columns.iter().any(|column| column == "media_type"));
}
