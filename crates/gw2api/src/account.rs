use domain::{ApiKey, achievement::AchievementId, mini::MiniId, recipe::RecipeId, skin::SkinId};
use serde::Deserialize;

use crate::client::{AuthenticationError, Client};

impl Client {
    pub async fn account_name(&self, key: &ApiKey) -> Result<String, AuthenticationError> {
        let account: Account = self.get_authenticated("account", key).await?;
        Ok(account.name)
    }

    pub async fn account_achievements(
        &self,
        key: &ApiKey,
    ) -> Result<Vec<AchievementId>, AuthenticationError> {
        let achievements: Vec<AccountAchievement> =
            self.get_authenticated("account/achievements", key).await?;
        Ok(achievements
            .into_iter()
            .filter(|achievement| achievement.done)
            .map(|achievement| AchievementId(achievement.id))
            .collect())
    }

    pub async fn account_minis(&self, key: &ApiKey) -> Result<Vec<MiniId>, AuthenticationError> {
        let ids: Vec<u32> = self.get_authenticated("account/minis", key).await?;
        Ok(ids.into_iter().map(MiniId).collect())
    }

    pub async fn account_recipes(
        &self,
        key: &ApiKey,
    ) -> Result<Vec<RecipeId>, AuthenticationError> {
        let ids: Vec<u32> = self.get_authenticated("account/recipes", key).await?;
        Ok(ids.into_iter().map(RecipeId).collect())
    }

    pub async fn account_skins(&self, key: &ApiKey) -> Result<Vec<SkinId>, AuthenticationError> {
        let ids: Vec<u32> = self.get_authenticated("account/skins", key).await?;
        Ok(ids.into_iter().map(SkinId).collect())
    }
}

#[derive(Deserialize)]
struct Account {
    name: String,
}

#[derive(Deserialize)]
struct AccountAchievement {
    id: u32,
    done: bool,
}
