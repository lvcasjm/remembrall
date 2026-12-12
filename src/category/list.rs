use chrono::{Local, NaiveDateTime, TimeZone, Utc};
use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, *};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

use super::Category;

pub async fn list(pool: &SqlitePool) -> anyhow::Result<Vec<Category>> {
    let categories = sqlx::query(
        "
        SELECT id, title, description, created_at FROM category ORDER BY title;
        ",
    )
    .map(|row: SqliteRow| Category {
        id: Some(row.get("id")),
        title: row.get("title"),
        description: row.get("description"),
        created_at: row.get::<NaiveDateTime, &str>("created_at"),
    })
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

pub async fn show_table(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut table = Table::new();

    let categories = list(pool).await?;

    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("ID").add_attribute(Attribute::Bold),
            Cell::new("Title").add_attribute(Attribute::Bold),
            Cell::new("Description").add_attribute(Attribute::Bold),
            Cell::new("Created").add_attribute(Attribute::Bold),
        ]);

    for category in categories {
        // SQLite's CURRENT_TIMESTAMP stores UTC; render it in the user's timezone.
        let created_at = Utc
            .from_utc_datetime(&category.created_at)
            .with_timezone(&Local);

        table.add_row(vec![
            category.id.unwrap_or_default().to_string(),
            category.title,
            category.description,
            created_at.format("%d/%m/%Y").to_string(),
        ]);
    }

    println!("{table}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::test_support::test_pool;

    #[tokio::test]
    async fn lists_seeded_categories_in_order() {
        let pool = test_pool().await;
        let titles: Vec<String> = super::list(&pool)
            .await
            .unwrap()
            .into_iter()
            .map(|c| c.title)
            .collect();
        assert_eq!(titles, vec!["Book", "Game", "Movie", "Series"]);
    }
}
