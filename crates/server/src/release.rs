use axum::{
    extract::State,
    http::status::StatusCode,
    Json,
};
use serde::Serialize;
use storage::db::Db;

pub(crate) async fn releases(State(db): State<Db>) -> Result<Json<Vec<Release>>, StatusCode> {
    let releases = db.releases().await.map_err(|error| {
        eprintln!("{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let releases = releases.into_iter().map(Release::from).collect();
    Ok(Json(releases))
}

#[derive(Serialize)]
pub(crate) struct Release {
    name: String,
    slug: String,
    maps: Vec<Map>,
}

impl From<domain::release::Release> for Release {
    fn from(release: domain::release::Release) -> Self {
        Self {
            name: release.name.as_str().to_owned(),
            slug: release.slug.as_str().to_owned(),
            maps: release.maps.into_iter().map(Map::from).collect(),
        }
    }
}

#[derive(Serialize)]
struct Map {
    name: String,
    slug: String,
}

impl From<domain::map::Map> for Map {
    fn from(map: domain::map::Map) -> Self {
        Self {
            name: map.name.as_str().to_owned(),
            slug: map.slug.as_str().to_owned(),
        }
    }
}
