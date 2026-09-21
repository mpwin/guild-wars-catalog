mod fetch;
mod load;

use clap::{Parser, Subcommand};
use gw2api::client::Client;
use storage::db::Db;

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Fetch {
        #[command(subcommand)]
        target: Target,
    },
    Load,
}

#[derive(Subcommand)]
enum Target {
    Achievements,
    Skins,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let args = Args::parse();
    let client = Client::new()?;
    let db_url = std::env::var("DATABASE_URL")?;
    let db = Db::connect(&db_url).await?;

    match args.command {
        Command::Fetch { target } => match target {
            Target::Achievements => {
                let stats = fetch::achievements(&client, &db).await?;
                println!("fetched: {}, skipped: {}", stats.fetched, stats.skipped);
            }
            Target::Skins => {
                let stats = fetch::skins(&client, &db).await?;
                println!("fetched: {}, skipped: {}", stats.fetched, stats.skipped);
            }
        },
        Command::Load => {
            load::all(&db).await?;
        }
    }

    Ok(())
}
