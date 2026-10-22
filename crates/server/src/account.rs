use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use domain::{ApiKey, ApiKeyError};
use gw2api::client::{AuthenticationError, Client};
use serde::Serialize;

pub(crate) async fn get_account(
    State(gw2api_client): State<Arc<Client>>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<Account>, AccountError> {
    let key = ApiKey::new(bearer.token())?;
    let (name, achievements, skins) = tokio::try_join!(
        gw2api_client.account_name(&key),
        gw2api_client.account_achievements(&key),
        gw2api_client.account_skins(&key),
    )?;

    Ok(Json(Account {
        name,
        unlocks: Unlocks {
            achievements: achievements.into_iter().map(|id| id.0).collect(),
            skins: skins.into_iter().map(|id| id.0).collect(),
        },
    }))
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

pub(crate) enum AccountError {
    InvalidKey,
    Upstream(anyhow::Error),
}

impl From<ApiKeyError> for AccountError {
    fn from(error: ApiKeyError) -> Self {
        match error {
            ApiKeyError::Empty => Self::InvalidKey,
        }
    }
}

impl From<AuthenticationError> for AccountError {
    fn from(error: AuthenticationError) -> Self {
        match error {
            AuthenticationError::InvalidKey => Self::InvalidKey,
            AuthenticationError::Request(error) => Self::Upstream(error.into()),
        }
    }
}

impl IntoResponse for AccountError {
    fn into_response(self) -> Response {
        match self {
            Self::InvalidKey => StatusCode::UNAUTHORIZED.into_response(),
            Self::Upstream(error) => {
                eprintln!("{error:#}");
                StatusCode::BAD_GATEWAY.into_response()
            }
        }
    }
}
