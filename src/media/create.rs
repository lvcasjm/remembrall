use chrono::{NaiveDateTime, NaiveTime};
use inquire::{DateSelect, Select, Text};
use sqlx::SqlitePool;

use crate::category::{self, Category};
use crate::media::Media;

pub async fn prompt(pool: &SqlitePool) -> anyhow::Result<Option<Media>> {
    println!(
        "Let's start by logging something you finished watching, reading, or playing recently."
    );

    let media_types = vec!["Movie", "Game", "Series", "Book"];

    let media_type = Select::new("What type of Media have you completed?", media_types)
        .prompt()?
        .to_string();

    let title = Text::new("What is the title of the media you have finished?").prompt()?;

    let description =
        Text::new("(Optional) Add a description of the media you have finished?").prompt()?;

    let date = DateSelect::new("When did you finish the media?").prompt()?;

    let as_date_time = NaiveDateTime::new(date, NaiveTime::default());

    let Some(category) = choose_category(pool).await? else {
        return Ok(None);
    };

    let category_id = category
        .id
        .ok_or_else(|| anyhow::anyhow!("Category is missing an id"))?;

    let media = Media {
        id: None,
        title,
        media_type,
        description,
        completed_at: as_date_time,
        category_id,
    };

    println!("Title: {}", media.title);
    println!("Type: {}", media.media_type);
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

    if categories.is_empty() {
        println!("You'll need a category before recording media. Let's create one.");

        let Some(category) = category::create::prompt(None)? else {
            return Ok(None);
        };

        category::create::save(&category, pool).await?;

        return Ok(category::list::list(pool)
            .await?
            .into_iter()
            .find(|saved| saved.title == category.title));
    }

    let titles: Vec<String> = categories
        .iter()
        .map(|category| category.title.clone())
        .collect();

    let choice = Select::new("Which category does this belong to?", titles).prompt()?;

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
                media_type,
                description,
                completed_at,
                category_id
            )
            VALUES (
                ?,
                ?,
                ?,
                ?,
                ?
            );
        "#,
        media.title,
        media.media_type,
        media.description,
        media.completed_at,
        media.category_id,
    )
    .execute(pool)
    .await?
    .rows_affected();

    Ok(rows_affected > 0)
}
