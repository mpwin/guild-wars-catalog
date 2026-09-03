use axum::{routing::get, Json, Router};
use serde::Serialize;
use storage::db::Db;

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

async fn releases() -> Json<Vec<Release>> {
    Json(placeholder_releases())
}

fn placeholder_releases() -> Vec<Release> {
    vec![
        Release {
            name: String::from("Heart of Thorns"),
            slug: String::from("heart-of-thorns"),
            maps: vec![
                Map::new("Verdant Brink", "verdant-brink"),
                Map::new("Auric Basin", "auric-basin"),
                Map::new("Tangled Depths", "tangled-depths"),
                Map::new("Dragon's Stand", "dragons-stand"),
            ],
        },
        Release {
            name: String::from("Living World Season 3"),
            slug: String::from("living-world-season-3"),
            maps: vec![
                Map::new("Bloodstone Fen", "bloodstone-fen"),
                Map::new("Ember Bay", "ember-bay"),
                Map::new("Bitterfrost Frontier", "bitterfrost-frontier"),
                Map::new("Lake Doric", "lake-doric"),
                Map::new("Draconis Mons", "draconis-mons"),
                Map::new("Siren's Landing", "sirens-landing"),
            ],
        },
    ]
}

#[derive(Serialize)]
struct Release {
    name: String,
    slug: String,
    maps: Vec<Map>,
}

#[derive(Serialize)]
struct Map {
    name: String,
    slug: String,
}

impl Map {
    fn new(name: &str, slug: &str) -> Self {
        Self {
            name: String::from(name),
            slug: String::from(slug),
        }
    }
}
