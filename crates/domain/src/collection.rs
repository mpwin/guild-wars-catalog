use crate::{Name, achievement::AchievementId, skin::SkinId};

pub struct Collection {
    pub name: Name,
    pub group: u8,
    pub items: Vec<CollectionItem>,
}

pub enum CollectionItem {
    Achievement(AchievementId),
    Skin(SkinId),
}
