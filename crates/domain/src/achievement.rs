use crate::Name;

pub struct Achievement {
    pub id: AchievementId,
    pub name: Name,
    pub description: String,
    pub requirement: String,
}

pub struct AchievementId(pub u32);
