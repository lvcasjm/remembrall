use std::str::FromStr;

use chrono::{Local, NaiveDate};
use remembrall::category::{self, Category};
use remembrall::media::{self, Media};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

async fn test_pool() -> SqlitePool {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")
        .expect("invalid sqlite url")
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("failed to connect to in-memory sqlite");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("failed to run migrations");

    pool
}

fn category(title: &str, description: &str) -> Category {
    Category {
        id: None,
        title: title.to_string(),
        description: description.to_string(),
        created_at: Local::now().naive_local(),
    }
}

fn media_for(category_id: i32) -> Media {
    Media {
        id: None,
        title: "Dune".to_string(),
        description: "A desert planet".to_string(),
        completed_at: Local::now().naive_local(),
        category_id,
    }
}

async fn create_category(pool: &SqlitePool, title: &str) -> i32 {
    category::create::save(&category(title, ""), pool)
        .await
        .unwrap();

    category::list::list(pool)
        .await
        .unwrap()
        .into_iter()
        .find(|category| category.title == title)
        .and_then(|category| category.id)
        .expect("created category should have an id")
}

#[tokio::test]
async fn seeds_media_types_as_categories() {
    let pool = test_pool().await;

    let categories = category::list::list(&pool).await.unwrap();
    let titles: Vec<&str> = categories
        .iter()
        .map(|category| category.title.as_str())
        .collect();

    assert_eq!(titles, vec!["Book", "Game", "Movie", "Series"]);
}

#[tokio::test]
async fn creates_and_lists_categories() {
    let pool = test_pool().await;

    let created = category("Books", "Things I have read");
    assert!(category::create::save(&created, &pool).await.unwrap());

    let categories = category::list::list(&pool).await.unwrap();
    let books = categories
        .iter()
        .find(|category| category.title == "Books")
        .expect("created category should be listed");

    assert_eq!(books.description, "Things I have read");
}

#[tokio::test]
async fn updates_a_category() {
    let pool = test_pool().await;

    let id = create_category(&pool, "Books").await;

    category::update::run(Some(id), Some("Reading".to_string()), None, &pool)
        .await
        .unwrap();

    let categories = category::list::list(&pool).await.unwrap();
    let updated = categories
        .iter()
        .find(|category| category.id == Some(id))
        .expect("updated category should still exist");

    assert_eq!(updated.title, "Reading");
}

#[tokio::test]
async fn deletes_a_category() {
    let pool = test_pool().await;

    let id = create_category(&pool, "Books").await;

    category::delete::run(Some(id), true, &pool).await.unwrap();

    assert!(category::list::list(&pool)
        .await
        .unwrap()
        .iter()
        .all(|category| category.id != Some(id)));
}

#[tokio::test]
async fn rejects_duplicate_titles() {
    let pool = test_pool().await;

    create_category(&pool, "Books").await;

    let result = category::create::save(&category("Books", "Another one"), &pool).await;

    assert!(result.is_err());
    assert_eq!(
        category::list::list(&pool)
            .await
            .unwrap()
            .iter()
            .filter(|category| category.title == "Books")
            .count(),
        1
    );
}

#[tokio::test]
async fn media_requires_an_existing_category() {
    let pool = test_pool().await;

    let orphan = media_for(999);

    assert!(media::create::save(&orphan, &pool).await.is_err());
    assert!(media::list::list(&pool).await.unwrap().is_empty());
}

#[tokio::test]
async fn lists_media_with_its_category() {
    let pool = test_pool().await;

    let category_id = create_category(&pool, "Books").await;
    media::create::save(&media_for(category_id), &pool)
        .await
        .unwrap();

    let items = media::list::list(&pool).await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].title, "Dune");
    assert_eq!(items[0].category_title, "Books");
}

#[tokio::test]
async fn lists_media_oldest_first() {
    let pool = test_pool().await;

    let category_id = create_category(&pool, "Books").await;

    let mut older = media_for(category_id);
    older.title = "Older".to_string();
    older.completed_at = NaiveDate::from_ymd_opt(2024, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    media::create::save(&older, &pool).await.unwrap();

    let mut newer = media_for(category_id);
    newer.title = "Newer".to_string();
    newer.completed_at = NaiveDate::from_ymd_opt(2024, 1, 2)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    media::create::save(&newer, &pool).await.unwrap();

    let items = media::list::list(&pool).await.unwrap();
    assert_eq!(items[0].title, "Older");
    assert_eq!(items[1].title, "Newer");
}

#[tokio::test]
async fn deletes_media() {
    let pool = test_pool().await;

    let category_id = create_category(&pool, "Books").await;
    media::create::save(&media_for(category_id), &pool)
        .await
        .unwrap();

    let id = media::list::list(&pool).await.unwrap()[0].id;

    media::delete::run(Some(id), true, &pool).await.unwrap();

    assert!(media::list::list(&pool).await.unwrap().is_empty());
}

#[tokio::test]
async fn deleting_missing_media_leaves_existing_media_alone() {
    let pool = test_pool().await;

    let category_id = create_category(&pool, "Books").await;
    media::create::save(&media_for(category_id), &pool)
        .await
        .unwrap();

    media::delete::run(Some(999), true, &pool).await.unwrap();

    assert_eq!(media::list::list(&pool).await.unwrap().len(), 1);
}

#[tokio::test]
async fn refuses_to_delete_a_category_in_use() {
    let pool = test_pool().await;

    let category_id = create_category(&pool, "Books").await;
    media::create::save(&media_for(category_id), &pool)
        .await
        .unwrap();

    let result = category::delete::run(Some(category_id), true, &pool).await;

    assert!(result.is_err());
    assert!(category::list::list(&pool)
        .await
        .unwrap()
        .iter()
        .any(|category| category.id == Some(category_id)));
    assert_eq!(media::list::list(&pool).await.unwrap().len(), 1);
}

#[tokio::test]
async fn update_missing_category_returns_an_error() {
    let pool = test_pool().await;

    let result = category::update::run(Some(999), Some("Reading".to_string()), None, &pool).await;

    assert!(result.is_err());
}
