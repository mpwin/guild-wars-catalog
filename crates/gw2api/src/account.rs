use domain::{ApiKey, achievement::AchievementId, skin::SkinId};
use serde::Deserialize;

use crate::client::Client;

impl Client {
    pub async fn account_achievements(&self, key: &ApiKey) -> reqwest::Result<Vec<AchievementId>> {
        let achievements: Vec<AccountAchievement> =
            self.get_authenticated("account/achievements", key).await?;
        Ok(achievements
            .into_iter()
            .filter(|achievement| achievement.done)
            .map(|achievement| AchievementId(achievement.id))
            .collect())
    }

    pub async fn account_skins(&self, key: &ApiKey) -> reqwest::Result<Vec<SkinId>> {
        let ids: Vec<u32> = self.get_authenticated("account/skins", key).await?;
        Ok(ids.into_iter().map(SkinId).collect())
    }
}

#[derive(Deserialize)]
struct AccountAchievement {
    id: u32,
    done: bool,
}
