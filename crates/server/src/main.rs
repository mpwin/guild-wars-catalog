mod account;
mod map;
mod release;

use std::sync::Arc;

use axum::{Router, extract::FromRef, routing::get};
use gw2api::client::Client;
use storage::db::Db;
use tower_http::services::{ServeDir, ServeFile};

use crate::account::get_account;
use crate::map::get_map;
use crate::release::{get_release, list_releases};

#[derive(Clone, FromRef)]
struct AppState {
    db: Db,
    gw2api_client: Arc<Client>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let db_url = std::env::var("DATABASE_URL")?;
    let db = Db::connect(&db_url).await?;
    let gw2api_client = Arc::new(Client::new()?);
    let state = AppState { db, gw2api_client };

    let app = Router::new()
        .route("/api", get(root))
        .route("/api/account", get(get_account))
        .route("/api/maps/{slug}", get(get_map))
        .route("/api/releases", get(list_releases))
        .route("/api/releases/{slug}", get(get_release))
        .fallback_service(
            ServeDir::new("web/dist").fallback(ServeFile::new("web/dist/index.html")),
        )
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> &'static str {
    "Guild Wars Catalog"
}
