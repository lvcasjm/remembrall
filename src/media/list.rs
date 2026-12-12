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

#[cfg(test)]
mod tests {
    use crate::media;
    use crate::test_support::{create_category, make_media, test_pool, timestamp};

    #[tokio::test]
    async fn lists_media_oldest_first_with_category() {
        let pool = test_pool().await;
        let category_id = create_category(&pool, "Books").await;

        let mut older = make_media(category_id);
        older.title = "Older".to_string();
        older.completed_at = timestamp(2024, 1, 1);
        media::create::save(&older, &pool).await.unwrap();

        let mut newer = make_media(category_id);
        newer.title = "Newer".to_string();
        newer.completed_at = timestamp(2024, 1, 2);
        media::create::save(&newer, &pool).await.unwrap();

        let items = super::list(&pool).await.unwrap();
        assert_eq!(items[0].title, "Older");
        assert_eq!(items[0].category_title, "Books");
        assert_eq!(items[1].title, "Newer");
    }

    #[tokio::test]
    async fn orders_by_id_when_completed_at_matches() {
        let pool = test_pool().await;
        let category_id = create_category(&pool, "Books").await;
        let when = timestamp(2024, 1, 1);

        let mut first = make_media(category_id);
        first.title = "First".to_string();
        first.completed_at = when;
        media::create::save(&first, &pool).await.unwrap();

        let mut second = make_media(category_id);
        second.title = "Second".to_string();
        second.completed_at = when;
        media::create::save(&second, &pool).await.unwrap();

        let items = super::list(&pool).await.unwrap();
        assert_eq!(items[0].title, "First");
        assert_eq!(items[1].title, "Second");
        assert!(items[0].id < items[1].id);
    }
}
