use crate::{Name, achievement::AchievementId, mini::MiniId, recipe::RecipeId, skin::SkinId};

pub struct Collection {
    pub name: Name,
    pub group: u8,
    pub items: Vec<CollectionItem>,
}

pub enum CollectionItem {
    Achievement(AchievementId),
    Mini(MiniId),
    Recipe(RecipeId),
    Skin(SkinId),
}
