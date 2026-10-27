use domain::ApiKey;
use serde::Deserialize;

use crate::client::{AuthenticationError, Client};

impl Client {
    pub async fn token_info(&self, key: &ApiKey) -> Result<Vec<Permission>, AuthenticationError> {
        let token_info: TokenInfo = self.get_authenticated("tokeninfo", key).await?;
        Ok(token_info.permissions)
    }
}

#[derive(Deserialize)]
struct TokenInfo {
    permissions: Vec<Permission>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    Progression,
    Unlocks,

    #[serde(other)]
    Other,
}
