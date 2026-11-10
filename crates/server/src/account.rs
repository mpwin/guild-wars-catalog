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
use gw2api::{
    client::{AuthenticationError, Client},
    token_info::Permission,
};
use serde::Serialize;

pub(crate) async fn get_account(
    State(gw2api_client): State<Arc<Client>>,
    TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<Account>, AccountError> {
    let key = ApiKey::new(bearer.token())?;
    let permissions = gw2api_client.token_info(&key).await?;
    let (name, achievements, minis, recipes, skins) = tokio::try_join!(
        gw2api_client.account_name(&key),
        achievement_unlocks(&gw2api_client, &key, &permissions),
        mini_unlocks(&gw2api_client, &key, &permissions),
        recipe_unlocks(&gw2api_client, &key, &permissions),
        skin_unlocks(&gw2api_client, &key, &permissions),
    )?;

    Ok(Json(Account {
        name,
        unlocks: Unlocks {
            achievements,
            minis,
            recipes,
            skins,
        },
    }))
}

async fn achievement_unlocks(
    client: &Client,
    key: &ApiKey,
    permissions: &[Permission],
) -> Result<UnlockedIds, AuthenticationError> {
    if !permissions.contains(&Permission::Progression) {
        return Ok(UnlockedIds::MissingPermission {
            permission: Permission::Progression,
        });
    }

    let ids = client.account_achievements(key).await?;
    Ok(UnlockedIds::Available {
        ids: ids.into_iter().map(|id| id.0).collect(),
    })
}

async fn mini_unlocks(
    client: &Client,
    key: &ApiKey,
    permissions: &[Permission],
) -> Result<UnlockedIds, AuthenticationError> {
    if !permissions.contains(&Permission::Unlocks) {
        return Ok(UnlockedIds::MissingPermission {
            permission: Permission::Unlocks,
        });
    }

    let ids = client.account_minis(key).await?;
    Ok(UnlockedIds::Available {
        ids: ids.into_iter().map(|id| id.0).collect(),
    })
}

async fn recipe_unlocks(
    client: &Client,
    key: &ApiKey,
    permissions: &[Permission],
) -> Result<UnlockedIds, AuthenticationError> {
    if !permissions.contains(&Permission::Unlocks) {
        return Ok(UnlockedIds::MissingPermission {
            permission: Permission::Unlocks,
        });
    }

    let ids = client.account_recipes(key).await?;
    Ok(UnlockedIds::Available {
        ids: ids.into_iter().map(|id| id.0).collect(),
    })
}

async fn skin_unlocks(
    client: &Client,
    key: &ApiKey,
    permissions: &[Permission],
) -> Result<UnlockedIds, AuthenticationError> {
    if !permissions.contains(&Permission::Unlocks) {
        return Ok(UnlockedIds::MissingPermission {
            permission: Permission::Unlocks,
        });
    }

    let ids = client.account_skins(key).await?;
    Ok(UnlockedIds::Available {
        ids: ids.into_iter().map(|id| id.0).collect(),
    })
}

#[derive(Serialize)]
pub(crate) struct Account {
    name: String,
    unlocks: Unlocks,
}

#[derive(Serialize)]
pub(crate) struct Unlocks {
    achievements: UnlockedIds,
    minis: UnlockedIds,
    recipes: UnlockedIds,
    skins: UnlockedIds,
}

#[derive(Serialize)]
#[serde(tag = "status")]
pub(crate) enum UnlockedIds {
    Available { ids: Vec<u32> },
    MissingPermission { permission: Permission },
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
