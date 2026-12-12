use std::str::FromStr;

use chrono::{Local, NaiveDate};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

use crate::category::{self, Category};
use crate::media::Media;

pub async fn test_pool() -> SqlitePool {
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

pub fn make_category(title: &str, description: &str) -> Category {
    Category {
        id: None,
        title: title.to_string(),
        description: description.to_string(),
        created_at: Local::now().naive_local(),
    }
}

pub fn make_media(category_id: i32) -> Media {
    Media {
        id: None,
        title: "Dune".to_string(),
        description: "A desert planet".to_string(),
        completed_at: Local::now().naive_local(),
        category_id,
    }
}

pub fn timestamp(year: i32, month: u32, day: u32) -> chrono::NaiveDateTime {
    NaiveDate::from_ymd_opt(year, month, day)
        .expect("valid date")
        .and_hms_opt(0, 0, 0)
        .expect("valid time")
}

pub async fn create_category(pool: &SqlitePool, title: &str) -> i32 {
    category::create::save(&make_category(title, ""), pool)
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
