use axum::Json;
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use serde::Serialize;

pub(crate) async fn get_account(
    TypedHeader(_key): TypedHeader<Authorization<Bearer>>,
) -> Json<Account> {
    Json(Account {
        name: String::from("Gron.1234"),
        unlocks: Unlocks {
            achievements: vec![2249, 2552, 2573, 2435],
            skins: vec![6428, 6271, 6336, 6345],
        },
    })
}

#[derive(Serialize)]
pub(crate) struct Account {
    name: String,
    unlocks: Unlocks,
}

#[derive(Serialize)]
pub(crate) struct Unlocks {
    achievements: Vec<u32>,
    skins: Vec<u32>,
}
