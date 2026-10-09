use serde::Deserialize;

use domain::achievement::AchievementId;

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
        self.get("achievements", &[("ids", ids)]).await
    }
}

#[derive(Deserialize)]
pub struct Achievement {
    id: u32,
    name: String,
    description: String,
    requirement: String,
}

pub fn import(achievement: Achievement) -> Option<domain::achievement::Achievement> {
    let id = AchievementId(achievement.id);
    let name = domain::Name::new(&achievement.name).ok()?;
    let description = achievement.description;
    let requirement = achievement.requirement;

    Some(domain::achievement::Achievement {
        id,
        name,
        description,
        requirement,
    })
}
