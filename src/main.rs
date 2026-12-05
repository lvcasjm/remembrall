use clap::{Parser, Subcommand};
use inquire::Select;
use remembrall::config::RemembrallConfig;
use remembrall::{category, config, database, media};
use sqlx::SqlitePool;

#[derive(Parser)]
#[command(version, about = "Record the media you consume")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Manage recorded media
    Media {
        #[command(subcommand)]
        command: MediaCommand,
    },
    /// Manage categories
    Category {
        #[command(subcommand)]
        command: CategoryCommand,
    },
    /// Configure the database connection
    Setup,
}

#[derive(Subcommand)]
enum MediaCommand {
    /// List recorded media
    List,
    /// Record something you finished
    Create,
    /// Delete recorded media
    Delete {
        /// Id of the media to delete
        #[arg(long)]
        id: Option<i32>,
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum CategoryCommand {
    /// List categories
    List,
    /// Create a category
    Create {
        /// Title of the category
        #[arg(long)]
        title: Option<String>,
        /// Description of the category
        #[arg(long)]
        description: Option<String>,
    },
    /// Update a category
    Update {
        /// Id of the category to update
        #[arg(long)]
        id: Option<i32>,
        /// New title for the category
        #[arg(long)]
        title: Option<String>,
        /// New description for the category
        #[arg(long)]
        description: Option<String>,
    },
    /// Delete a category
    Delete {
        /// Id of the category to delete
        #[arg(long)]
        id: Option<i32>,
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    println!("Welcome to Remembrall 🧙");

    if matches!(cli.command.as_ref(), Some(Command::Setup)) {
        config::request_connection_string();
        database::init().await?;
        println!("Setup complete.");
        return Ok(());
    }

    let conf: RemembrallConfig = confy::load("remembrall", None)?;

    if conf.connection_url.is_empty() {
        config::request_connection_string();
    }

    let pool = database::init().await?;

    match cli.command {
        Some(Command::Media { command }) => match command {
            MediaCommand::List => media::list::show_table(&pool).await?,
            MediaCommand::Create => create_media(&pool).await?,
            MediaCommand::Delete { id, yes } => media::delete::run(id, yes, &pool).await?,
        },
        Some(Command::Category { command }) => match command {
            CategoryCommand::List => category::list::show_table(&pool).await?,
            CategoryCommand::Create { title, description } => {
                category::create::run(title, description, &pool).await?
            }
            CategoryCommand::Update {
                id,
                title,
                description,
            } => category::update::run(id, title, description, &pool).await?,
            CategoryCommand::Delete { id, yes } => category::delete::run(id, yes, &pool).await?,
        },
        Some(Command::Setup) => unreachable!("setup is handled before the database is loaded"),
        None => interactive_menu(&pool).await?,
    }

    Ok(())
}

async fn create_media(pool: &SqlitePool) -> anyhow::Result<()> {
    let media_fields = media::create::prompt(pool).await?;

    match &media_fields {
        Some(fields) => {
            media::create::save(fields, pool).await?;

            println!("Save successful, bye for now 🧙");
        }
        None => {
            println!("No media selected, exiting.");
        }
    }

    Ok(())
}

async fn interactive_menu(pool: &SqlitePool) -> anyhow::Result<()> {
    const AVAILABLE_ACTIONS: &[&str] = &["Media", "Categories", "Setup"];

    let action = Select::new("What do you want to do?", AVAILABLE_ACTIONS.to_vec())
        .prompt()?
        .to_string();

    match action.as_str() {
        "Media" => media_menu(pool).await?,
        "Categories" => category_menu(pool).await?,
        "Setup" => {
            config::request_connection_string();
            database::init().await?;
        }
        _ => unreachable!("Invalid action selected"),
    }

    Ok(())
}

async fn media_menu(pool: &SqlitePool) -> anyhow::Result<()> {
    const AVAILABLE_ACTIONS: &[&str] = &["List", "Create", "Delete"];

    let action = Select::new("Media", AVAILABLE_ACTIONS.to_vec())
        .prompt()?
        .to_string();

    match action.as_str() {
        "List" => media::list::show_table(pool).await?,
        "Create" => create_media(pool).await?,
        "Delete" => media::delete::run(None, false, pool).await?,
        _ => unreachable!("Invalid action selected"),
    }

    Ok(())
}

async fn category_menu(pool: &SqlitePool) -> anyhow::Result<()> {
    const AVAILABLE_ACTIONS: &[&str] = &["List", "Create", "Update", "Delete"];

    let action = Select::new("Categories", AVAILABLE_ACTIONS.to_vec())
        .prompt()?
        .to_string();

    match action.as_str() {
        "List" => category::list::show_table(pool).await?,
        "Create" => category::create::run(None, None, pool).await?,
        "Update" => category::update::run(None, None, None, pool).await?,
        "Delete" => category::delete::run(None, false, pool).await?,
        _ => unreachable!("Invalid action selected"),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_media_list() {
        let cli = Cli::try_parse_from(["remembrall", "media", "list"]).unwrap();

        assert!(matches!(
            cli.command,
            Some(Command::Media {
                command: MediaCommand::List
            })
        ));
    }

    #[test]
    fn parses_media_create() {
        let cli = Cli::try_parse_from(["remembrall", "media", "create"]).unwrap();

        assert!(matches!(
            cli.command,
            Some(Command::Media {
                command: MediaCommand::Create
            })
        ));
    }

    #[test]
    fn parses_media_delete() {
        let cli =
            Cli::try_parse_from(["remembrall", "media", "delete", "--id", "7", "--yes"]).unwrap();

        assert!(matches!(
            cli.command,
            Some(Command::Media {
                command: MediaCommand::Delete {
                    id: Some(7),
                    yes: true,
                }
            })
        ));
    }

    #[test]
    fn parses_category_list() {
        let cli = Cli::try_parse_from(["remembrall", "category", "list"]).unwrap();

        assert!(matches!(
            cli.command,
            Some(Command::Category {
                command: CategoryCommand::List
            })
        ));
    }

    #[test]
    fn parses_category_create_with_flags() {
        let cli = Cli::try_parse_from([
            "remembrall",
            "category",
            "create",
            "--title",
            "Books",
            "--description",
            "Things I read",
        ])
        .unwrap();

        match cli.command {
            Some(Command::Category {
                command: CategoryCommand::Create { title, description },
            }) => {
                assert_eq!(title.as_deref(), Some("Books"));
                assert_eq!(description.as_deref(), Some("Things I read"));
            }
            _ => panic!("expected category create command"),
        }
    }

    #[test]
    fn parses_category_update_and_delete() {
        let update = Cli::try_parse_from([
            "remembrall",
            "category",
            "update",
            "--id",
            "3",
            "--title",
            "Reading",
        ])
        .unwrap();

        assert!(matches!(
            update.command,
            Some(Command::Category {
                command: CategoryCommand::Update {
                    id: Some(3),
                    title: Some(_),
                    description: None,
                }
            })
        ));

        let delete =
            Cli::try_parse_from(["remembrall", "category", "delete", "--id", "3", "--yes"])
                .unwrap();

        assert!(matches!(
            delete.command,
            Some(Command::Category {
                command: CategoryCommand::Delete {
                    id: Some(3),
                    yes: true,
                }
            })
        ));
    }

    #[test]
    fn parses_setup_and_no_subcommand() {
        let setup = Cli::try_parse_from(["remembrall", "setup"]).unwrap();
        assert!(matches!(setup.command, Some(Command::Setup)));

        let none = Cli::try_parse_from(["remembrall"]).unwrap();
        assert!(none.command.is_none());
    }
}
