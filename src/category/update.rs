use inquire::{Confirm, Select, Text};
use sqlx::SqlitePool;

use super::list::list;

pub async fn run(
    id: Option<i32>,
    title: Option<String>,
    description: Option<String>,
    pool: &SqlitePool,
) -> anyhow::Result<()> {
    // Non-interactive path when an id and at least one field are supplied.
    if let (Some(id), true) = (id, title.is_some() || description.is_some()) {
        if !update(id, title, description, pool).await? {
            anyhow::bail!("No category found with id {id}.");
        }

        println!("Category updated.");
        return Ok(());
    }

    let categories = list(pool).await?;
    if categories.is_empty() {
        println!("No categories to update.");
        return Ok(());
    }

    let category = match id {
        Some(id) => categories
            .into_iter()
            .find(|category| category.id == Some(id)),
        None => {
            let titles: Vec<String> = categories
                .iter()
                .map(|category| category.title.clone())
                .collect();
            let choice = Select::new("Which category do you want to update?", titles).prompt()?;

            categories
                .into_iter()
                .find(|category| category.title == choice)
        }
    };

    let Some(category) = category else {
        match id {
            Some(id) => println!("No category found with id {id}."),
            None => println!("No category selected."),
        }
        return Ok(());
    };

    let title = match title {
        Some(title) => title,
        None => Text::new("Category title")
            .with_default(&category.title)
            .prompt()?,
    };

    let description = match description {
        Some(description) => description,
        None => Text::new("Description")
            .with_default(&category.description)
            .prompt()?,
    };

    if !Confirm::new("Save these changes?")
        .with_default(true)
        .prompt()?
    {
        println!("Update cancelled.");
        return Ok(());
    }

    let id = category
        .id
        .ok_or_else(|| anyhow::anyhow!("Category is missing an id"))?;

    if !update(id, Some(title), Some(description), pool).await? {
        anyhow::bail!("No category found with id {id}.");
    }

    println!("Category updated.");

    Ok(())
}

async fn update(
    id: i32,
    title: Option<String>,
    description: Option<String>,
    pool: &SqlitePool,
) -> anyhow::Result<bool> {
    let result = sqlx::query!(
        "
        UPDATE category
        SET title = COALESCE(?, title),
            description = COALESCE(?, description)
        WHERE id = ?;
        ",
        title,
        description,
        id,
    )
    .execute(pool)
    .await;

    match result {
        Ok(result) => Ok(result.rows_affected() > 0),
        Err(sqlx::Error::Database(err)) if err.is_unique_violation() => {
            Err(anyhow::anyhow!("A category with that title already exists"))
        }
        Err(err) => Err(err.into()),
    }
}
