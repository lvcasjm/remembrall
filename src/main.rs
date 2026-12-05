use clap::{Parser, Subcommand};
use inquire::Select;
use remembrall::config::RemembrallConfig;
use remembrall::{config, database, media};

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
    /// Configure the database connection
    Setup,
}

#[derive(Subcommand)]
enum MediaCommand {
    /// List recorded media
    List,
    /// Record something you finished
    Create,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    println!("Welcome to Remembrall 🧙");

    let conf: RemembrallConfig = confy::load("remembrall", None)?;

    if conf.connection_url.is_empty() {
        config::request_connection_string();
    }

    match cli.command {
        Some(Command::Setup) => config::request_connection_string(),
        Some(Command::Media { command }) => match command {
            MediaCommand::List => media::list::show_table().await,
            MediaCommand::Create => create_media().await?,
        },
        None => interactive_menu().await?,
    }

    Ok(())
}

async fn create_media() -> anyhow::Result<()> {
    let media_fields = media::create::prompt()?;

    match &media_fields {
        Some(fields) => {
            let pool = database::connection().await?;

            media::create::save(fields, pool).await?;

            println!("Save successful, bye for now 🧙");
        }
        None => {
            println!("No media selected, exiting.");
        }
    }

    Ok(())
}

async fn interactive_menu() -> anyhow::Result<()> {
    const AVAILABLE_ACTIONS: &[&str] = &["List", "Create", "Setup"];

    let action = Select::new("What do you want to do?", AVAILABLE_ACTIONS.to_vec())
        .prompt()?
        .to_string();

    match action.as_str() {
        "Setup" => config::request_connection_string(),
        "List" => media::list::show_table().await,
        "Create" => create_media().await?,
        _ => unreachable!("Invalid action selected"),
    }

    Ok(())
}
