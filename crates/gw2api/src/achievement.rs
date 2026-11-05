use domain::{
    Name,
    achievement::{Achievement, AchievementId},
};
use serde::Deserialize;

use crate::client::Client;

impl Client {
    pub async fn achievement_ids(&self) -> reqwest::Result<Vec<AchievementId>> {
        let ids: Vec<u32> = self.get("achievements", &()).await?;
        Ok(ids.into_iter().map(AchievementId).collect())
    }

    pub async fn achievements(&self, ids: &[AchievementId]) -> reqwest::Result<Vec<Achievement>> {
        let ids = ids
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let achievements: Vec<ApiAchievement> = self.get("achievements", &[("ids", ids)]).await?;
        Ok(achievements.into_iter().filter_map(import).collect())
    }
}

fn import(achievement: ApiAchievement) -> Option<Achievement> {
    let id = AchievementId(achievement.id);
    let name = Name::new(&achievement.name).ok()?;
    let description = achievement.description;
    let requirement = achievement.requirement;

    Some(Achievement {
        id,
        name,
        description,
        requirement,
    })
}

#[derive(Deserialize)]
struct ApiAchievement {
    id: u32,
    name: String,
    description: String,
    requirement: String,
}
