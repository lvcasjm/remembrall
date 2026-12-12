use inquire::{Confirm, Select};
use sqlx::SqlitePool;

use super::list::list;

pub async fn run(id: Option<i32>, yes: bool, pool: &SqlitePool) -> anyhow::Result<()> {
    let categories = list(pool).await?;
    if categories.is_empty() {
        println!("No categories to delete.");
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
            let choice = Select::new("Which category do you want to delete?", titles).prompt()?;

            categories
                .into_iter()
                .find(|category| category.title == choice)
        }
    };

    let Some(category) = category else {
        if let Some(id) = id {
            println!("No category found with id {id}.");
        } else {
            println!("No category selected.");
        }
        return Ok(());
    };

    let id = category
        .id
        .ok_or_else(|| anyhow::anyhow!("Category is missing an id"))?;

    let media_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media WHERE category_id = ?;")
        .bind(id)
        .fetch_one(pool)
        .await?;

    if media_count > 0 {
        let message = format!(
            "Cannot delete '{}': {media_count} media item(s) still use it. Delete those media items first.",
            category.title
        );

        if yes {
            return Err(anyhow::anyhow!(message));
        }

        println!("{message}");
        return Ok(());
    }

    if !yes
        && !Confirm::new(&format!("Delete category '{}'?", category.title))
            .with_default(false)
            .prompt()?
    {
        println!("Delete cancelled.");
        return Ok(());
    }

    let rows_affected = sqlx::query!(
        "
        DELETE FROM category WHERE id = ?;
        ",
        id,
    )
    .execute(pool)
    .await?
    .rows_affected();

    if rows_affected > 0 {
        println!("Category deleted.");
    } else {
        println!("No category found with id {id}.");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::category;
    use crate::media;
    use crate::test_support::{create_category, make_media, test_pool};

    #[tokio::test]
    async fn deletes_a_category() {
        let pool = test_pool().await;
        let id = create_category(&pool, "Books").await;

        super::run(Some(id), true, &pool).await.unwrap();

        assert!(category::list::list(&pool)
            .await
            .unwrap()
            .iter()
            .all(|c| c.id != Some(id)));
    }

    #[tokio::test]
    async fn refuses_to_delete_category_in_use() {
        let pool = test_pool().await;
        let category_id = create_category(&pool, "Books").await;
        media::create::save(&make_media(category_id), &pool)
            .await
            .unwrap();

        let result = super::run(Some(category_id), true, &pool).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("still use it"));

        assert!(category::list::list(&pool)
            .await
            .unwrap()
            .iter()
            .any(|c| c.id == Some(category_id)));
        assert_eq!(media::list::list(&pool).await.unwrap().len(), 1);
    }
}
