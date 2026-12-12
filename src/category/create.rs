use chrono::Utc;
use inquire::{Confirm, Text};
use sqlx::SqlitePool;

use super::Category;

pub async fn run(
    title: Option<String>,
    description: Option<String>,
    pool: &SqlitePool,
) -> anyhow::Result<()> {
    if let Some(title) = title {
        let category = Category {
            id: None,
            title,
            description: description.unwrap_or_default(),
            created_at: Utc::now().naive_utc(),
        };

        save(&category, pool).await?;
        println!("Category created.");
        return Ok(());
    }

    match prompt(description)? {
        Some(category) => {
            save(&category, pool).await?;
            println!("Category created.");
        }
        None => println!("No category saved."),
    }

    Ok(())
}

pub fn prompt(description: Option<String>) -> anyhow::Result<Option<Category>> {
    let title = Text::new("What is the category title?").prompt()?;

    let description = match description {
        Some(description) => description,
        None => Text::new("(Optional) Add a description of the category?").prompt()?,
    };

    let category = Category {
        id: None,
        title,
        description,
        created_at: Utc::now().naive_utc(),
    };

    let confirmed = Confirm::new("Would you like to save this category?")
        .with_default(true)
        .prompt()?;

    if confirmed {
        Ok(Some(category))
    } else {
        Ok(None)
    }
}

pub async fn save(category: &Category, pool: &SqlitePool) -> anyhow::Result<bool> {
    let result = sqlx::query!(
        "
        INSERT INTO category (title, description) VALUES (?, ?);
        ",
        category.title,
        category.description,
    )
    .execute(pool)
    .await;

    match result {
        Ok(result) => Ok(result.rows_affected() > 0),
        Err(sqlx::Error::Database(err)) if err.is_unique_violation() => Err(anyhow::anyhow!(
            "A category named '{}' already exists",
            category.title
        )),
        Err(err) => Err(err.into()),
    }
}

#[cfg(test)]
mod tests {
    use crate::category;
    use crate::test_support::{make_category, test_pool};

    #[tokio::test]
    async fn save_inserts_category() {
        let pool = test_pool().await;
        let created = make_category("Books", "Things I have read");
        assert!(super::save(&created, &pool).await.unwrap());

        let books = category::list::list(&pool)
            .await
            .unwrap()
            .into_iter()
            .find(|c| c.title == "Books")
            .unwrap();
        assert_eq!(books.description, "Things I have read");
    }

    #[tokio::test]
    async fn save_rejects_duplicate_title() {
        let pool = test_pool().await;
        super::save(&make_category("Books", ""), &pool)
            .await
            .unwrap();
        let err = super::save(&make_category("Books", "Another"), &pool)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("already exists"));
    }
}
