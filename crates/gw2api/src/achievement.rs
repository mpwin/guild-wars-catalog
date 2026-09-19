use serde::Deserialize;

use crate::client::Client;

impl Client {
    pub async fn achievement_ids(&self) -> reqwest::Result<Vec<u32>> {
        self.get("/achievements").await
    }

    pub async fn achievements(&self, ids: &[u32]) -> reqwest::Result<Vec<Achievement>> {
        let ids = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        self.get(&format!("/achievements?ids={ids}")).await
    }
}

#[derive(Deserialize)]
pub struct Achievement {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub requirement: String,
}

pub fn import(achievement: Achievement) -> Option<domain::achievement::Achievement> {
    let id = domain::achievement::AchievementId(achievement.id);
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
