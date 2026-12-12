use chrono::{NaiveDateTime, NaiveTime};
use inquire::{DateSelect, Select, Text};
use sqlx::SqlitePool;

use crate::category::{self, Category};
use crate::media::Media;

const CREATE_NEW_CATEGORY: &str = "+ Create a new category";

pub async fn prompt(pool: &SqlitePool) -> anyhow::Result<Option<Media>> {
    println!(
        "Let's start by logging something you finished watching, reading, or playing recently."
    );

    let Some(category) = choose_category(pool).await? else {
        return Ok(None);
    };

    let category_id = category
        .id
        .ok_or_else(|| anyhow::anyhow!("Category is missing an id"))?;

    let title = Text::new("What is the title of the media you have finished?").prompt()?;

    let description =
        Text::new("(Optional) Add a description of the media you have finished?").prompt()?;

    let date = DateSelect::new("When did you finish the media?").prompt()?;

    let as_date_time = NaiveDateTime::new(date, NaiveTime::default());

    let media = Media {
        id: None,
        title,
        description,
        completed_at: as_date_time,
        category_id,
    };

    println!("Title: {}", media.title);
    println!("Description: {}", media.description);
    println!("Completed Date: {}", media.completed_at);
    println!("Category: {}", category.title);

    let confirm_options = vec!["Save", "Cancel"];
    let confirmation =
        Select::new("Would you like to save this media?", confirm_options).prompt()?;

    match confirmation {
        "Save" => Ok(Some(media)),
        _ => Ok(None),
    }
}

async fn choose_category(pool: &SqlitePool) -> anyhow::Result<Option<Category>> {
    let categories = category::list::list(pool).await?;

    let mut options: Vec<String> = categories
        .iter()
        .map(|category| category.title.clone())
        .collect();
    options.push(CREATE_NEW_CATEGORY.to_string());

    let choice = Select::new("Which category does this belong to?", options).prompt()?;

    if choice == CREATE_NEW_CATEGORY {
        let Some(category) = category::create::prompt(None)? else {
            return Ok(None);
        };

        category::create::save(&category, pool).await?;

        return Ok(category::list::list(pool)
            .await?
            .into_iter()
            .find(|saved| saved.title == category.title));
    }

    Ok(categories
        .into_iter()
        .find(|category| category.title == choice))
}

pub async fn save(media: &Media, pool: &SqlitePool) -> anyhow::Result<bool> {
    println!("Please wait, saving in progress!");

    let rows_affected = sqlx::query!(
        r#"
            INSERT INTO media (
                title,
                description,
                completed_at,
                category_id
            )
            VALUES (
                ?,
                ?,
                ?,
                ?
            );
        "#,
        media.title,
        media.description,
        media.completed_at,
        media.category_id,
    )
    .execute(pool)
    .await?
    .rows_affected();

    Ok(rows_affected > 0)
}

#[cfg(test)]
mod tests {
    use crate::media;
    use crate::test_support::{create_category, make_media, test_pool, timestamp};

    #[tokio::test]
    async fn save_inserts_media() {
        let pool = test_pool().await;
        let category_id = create_category(&pool, "Books").await;
        let mut m = make_media(category_id);
        m.title = "Dune".to_string();
        m.description = "A desert planet".to_string();
        m.completed_at = timestamp(2024, 5, 1);

        assert!(super::save(&m, &pool).await.unwrap());

        let items = media::list::list(&pool).await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Dune");
        assert_eq!(items[0].description, "A desert planet");
        assert_eq!(items[0].completed_at, timestamp(2024, 5, 1));
        assert_eq!(items[0].category_title, "Books");
    }

    #[tokio::test]
    async fn save_rejects_missing_category() {
        let pool = test_pool().await;
        let orphan = make_media(999);
        assert!(super::save(&orphan, &pool).await.is_err());
        assert!(media::list::list(&pool).await.unwrap().is_empty());
    }
}
