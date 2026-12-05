use chrono::NaiveDateTime;
use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, *};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

pub struct MediaListItem {
    pub title: String,
    pub description: String,
    pub media_type: String,
    pub completed_at: NaiveDateTime,
    pub category_title: String,
}

pub async fn list(pool: &SqlitePool) -> anyhow::Result<Vec<MediaListItem>> {
    let query = sqlx::query(
        "
        SELECT m.title,
               m.description,
               m.media_type,
               m.completed_at,
               c.title AS category_title
        FROM media m
        JOIN category c ON c.id = m.category_id
        ORDER BY m.completed_at DESC;
        ",
    )
    .map(|row: SqliteRow| MediaListItem {
        title: row.get("title"),
        media_type: row.get("media_type"),
        description: row.get("description"),
        completed_at: row.get::<NaiveDateTime, &str>("completed_at"),
        category_title: row.get("category_title"),
    })
    .fetch_all(pool)
    .await?;

    Ok(query)
}

pub async fn show_table(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut table = Table::new();

    let list = list(pool).await?;

    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Title").add_attribute(Attribute::Bold),
            Cell::new("Description").add_attribute(Attribute::Bold),
            Cell::new("Category").add_attribute(Attribute::Bold),
            Cell::new("Type").add_attribute(Attribute::Bold),
            Cell::new("Completed").add_attribute(Attribute::Bold),
        ]);

    for row in list {
        table.add_row(vec![
            row.title,
            row.description,
            row.category_title,
            row.media_type,
            row.completed_at.format("%d/%m/%Y").to_string(),
        ]);
    }

    println!("{table}");

    Ok(())
}
