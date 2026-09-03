mod release;

use axum::{routing::get, Router};
use storage::db::Db;

use crate::release::releases;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let db_url = std::env::var("DATABASE_URL")?;
    let db = Db::connect(&db_url).await?;

    let app = Router::new()
        .route("/api", get(root))
        .route("/api/releases", get(releases))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> &'static str {
    "Guild Wars Catalog"
}
