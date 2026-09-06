use axum::{
    Json,
    extract::{Path, State},
    http::status::StatusCode,
};
use storage::{
    db::Db,
    release::{ReleaseDetails, ReleaseSummary},
};

pub(crate) async fn list_releases(
    State(db): State<Db>,
) -> Result<Json<Vec<ReleaseSummary>>, StatusCode> {
    let releases = db.releases().await.map_err(|error| {
        eprintln!("{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    Ok(Json(releases))
}

pub(crate) async fn get_release(
    Path(slug): Path<String>,
    State(db): State<Db>,
) -> Result<Json<ReleaseDetails>, StatusCode> {
    let release = db.release_details(&slug).await.map_err(|error| {
        eprintln!("{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    release.map(Json).ok_or(StatusCode::NOT_FOUND)
}
