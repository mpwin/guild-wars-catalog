mod account;
mod map;
mod release;

use axum::{Router, routing::get};
use storage::db::Db;

use crate::account::get_unlocks;
use crate::map::get_map;
use crate::release::{get_release, list_releases};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let db_url = std::env::var("DATABASE_URL")?;
    let db = Db::connect(&db_url).await?;

    let app = Router::new()
        .route("/api", get(root))
        .route("/api/account/unlocks", get(get_unlocks))
        .route("/api/maps/{slug}", get(get_map))
        .route("/api/releases", get(list_releases))
        .route("/api/releases/{slug}", get(get_release))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> &'static str {
    "Guild Wars Catalog"
}
