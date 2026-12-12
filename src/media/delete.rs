use inquire::{Confirm, Select};
use sqlx::SqlitePool;

use super::list::list;

pub async fn run(id: Option<i32>, yes: bool, pool: &SqlitePool) -> anyhow::Result<()> {
    let media = list(pool).await?;
    if media.is_empty() {
        println!("No media to delete.");
        return Ok(());
    }

    let selected = match id {
        Some(id) => media.into_iter().find(|item| item.id == id),
        None => Some(Select::new("Which media do you want to delete?", media).prompt()?),
    };

    let Some(item) = selected else {
        if let Some(id) = id {
            println!("No media found with id {id}.");
        } else {
            println!("No media selected.");
        }
        return Ok(());
    };

    if !yes
        && !Confirm::new(&format!("Delete media '{}'?", item.title))
            .with_default(false)
            .prompt()?
    {
        println!("Delete cancelled.");
        return Ok(());
    }

    let rows_affected = sqlx::query!(
        "
        DELETE FROM media WHERE id = ?;
        ",
        item.id,
    )
    .execute(pool)
    .await?
    .rows_affected();

    if rows_affected > 0 {
        println!("Media deleted.");
    } else {
        println!("No media found with id {}.", item.id);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::media;
    use crate::test_support::{create_category, make_media, test_pool};

    #[tokio::test]
    async fn deletes_media() {
        let pool = test_pool().await;
        let category_id = create_category(&pool, "Books").await;
        media::create::save(&make_media(category_id), &pool)
            .await
            .unwrap();
        let id = media::list::list(&pool).await.unwrap()[0].id;

        super::run(Some(id), true, &pool).await.unwrap();

        assert!(media::list::list(&pool).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn deletes_only_target_row() {
        let pool = test_pool().await;
        let category_id = create_category(&pool, "Books").await;

        let mut a = make_media(category_id);
        a.title = "A".to_string();
        let mut b = make_media(category_id);
        b.title = "B".to_string();
        media::create::save(&a, &pool).await.unwrap();
        media::create::save(&b, &pool).await.unwrap();

        let items = media::list::list(&pool).await.unwrap();
        let id_to_delete = items[0].id;
        let remaining_title = items[1].title.clone();

        super::run(Some(id_to_delete), true, &pool).await.unwrap();

        let remaining = media::list::list(&pool).await.unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].title, remaining_title);
    }
}
