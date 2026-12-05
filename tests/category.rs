use chrono::Local;
use remembrall::category::{self, Category};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;

async fn test_pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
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

#[tokio::test]
async fn creates_and_lists_categories() {
    let pool = test_pool().await;

    let created = category("Books", "Things I have read");
    assert!(category::create::save(&created, &pool).await.unwrap());

    let categories = category::list::list(&pool).await.unwrap();
    assert_eq!(categories.len(), 1);
    assert_eq!(categories[0].title, "Books");
    assert_eq!(categories[0].description, "Things I have read");
}

#[tokio::test]
async fn updates_a_category() {
    let pool = test_pool().await;

    category::create::save(&category("Books", "Things I have read"), &pool)
        .await
        .unwrap();

    let categories = category::list::list(&pool).await.unwrap();
    let id = categories[0].id.unwrap();

    category::update::run(Some(id), Some("Reading".to_string()), None, &pool)
        .await
        .unwrap();

    let categories = category::list::list(&pool).await.unwrap();
    assert_eq!(categories[0].title, "Reading");
    assert_eq!(categories[0].description, "Things I have read");
}

#[tokio::test]
async fn deletes_a_category() {
    let pool = test_pool().await;

    category::create::save(&category("Books", ""), &pool)
        .await
        .unwrap();

    let categories = category::list::list(&pool).await.unwrap();
    let id = categories[0].id.unwrap();

    category::delete::run(Some(id), true, &pool).await.unwrap();

    assert!(category::list::list(&pool).await.unwrap().is_empty());
}

#[tokio::test]
async fn rejects_duplicate_titles() {
    let pool = test_pool().await;

    category::create::save(&category("Books", ""), &pool)
        .await
        .unwrap();

    let result = category::create::save(&category("Books", "Another one"), &pool).await;

    assert!(result.is_err());
    assert_eq!(category::list::list(&pool).await.unwrap().len(), 1);
}
