use axum::Json;
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use serde::Serialize;

pub(crate) async fn get_unlocks(
    TypedHeader(_key): TypedHeader<Authorization<Bearer>>,
) -> Json<Unlocks> {
    Json(Unlocks {
        achievements: vec![2249, 2552, 2573, 2435],
        skins: vec![6428, 6271, 6336, 6345],
    })
}

#[derive(Serialize)]
pub(crate) struct Unlocks {
    achievements: Vec<u32>,
    skins: Vec<u32>,
}
