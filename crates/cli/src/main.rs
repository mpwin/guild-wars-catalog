mod fetch;

use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Fetch {
        #[command(subcommand)]
        target: Target
    },
}

#[derive(Subcommand)]
enum Target {
    Skins,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    match args.command {
        Command::Fetch { target } => match target {
            Target::Skins => {
                let stats = fetch::skins().await.unwrap();
                println!("fetched: {}, skipped: {}", stats.fetched, stats.skipped);
            }
        }
    }
}
