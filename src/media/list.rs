use chrono::NaiveDateTime;
use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, *};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

pub struct MediaListItem {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub completed_at: NaiveDateTime,
    pub category_title: String,
}

impl std::fmt::Display for MediaListItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "#{} {} — {} ({})",
            self.id,
            self.title,
            self.category_title,
            self.completed_at.format("%d/%m/%Y")
        )
    }
}

pub async fn list(pool: &SqlitePool) -> anyhow::Result<Vec<MediaListItem>> {
    let query = sqlx::query(
        "
        SELECT m.id,
               m.title,
               m.description,
               m.completed_at,
               c.title AS category_title
        FROM media m
        JOIN category c ON c.id = m.category_id
        ORDER BY m.completed_at ASC, m.id ASC;
        ",
    )
    .map(|row: SqliteRow| MediaListItem {
        id: row.get("id"),
        title: row.get("title"),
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
            Cell::new("ID").add_attribute(Attribute::Bold),
            Cell::new("Title").add_attribute(Attribute::Bold),
            Cell::new("Description").add_attribute(Attribute::Bold),
            Cell::new("Category").add_attribute(Attribute::Bold),
            Cell::new("Completed").add_attribute(Attribute::Bold),
        ]);

    for row in list {
        table.add_row(vec![
            row.id.to_string(),
            row.title,
            row.description,
            row.category_title,
            row.completed_at.format("%d/%m/%Y").to_string(),
        ]);
    }

    println!("{table}");

    Ok(())
}
