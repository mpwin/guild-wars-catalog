use axum::{
    Json,
    extract::{Path, State},
    http::status::StatusCode,
};
use storage::{db::Db, map::MapDetails};

pub(crate) async fn get_map(
    Path(slug): Path<String>,
    State(db): State<Db>,
) -> Result<Json<MapDetails>, StatusCode> {
    let map = db.map_details(&slug).await.map_err(|error| {
        eprintln!("{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    map.map(Json).ok_or(StatusCode::NOT_FOUND)
}
