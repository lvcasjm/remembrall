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
