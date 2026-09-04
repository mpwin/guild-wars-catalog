use axum::{
    extract::State,
    http::status::StatusCode,
    Json,
};
use storage::{db::Db, release::ReleaseSummary};

pub(crate) async fn releases(
    State(db): State<Db>,
    ) -> Result<Json<Vec<ReleaseSummary>>, StatusCode> {
    let releases = db.releases().await.map_err(|error| {
        eprintln!("{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    Ok(Json(releases))
}
