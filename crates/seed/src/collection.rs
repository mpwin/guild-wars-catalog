use domain::{
    Name, achievement::AchievementId, collection::CollectionItem, mini::MiniId, recipe::RecipeId,
    skin::SkinId,
};
use serde::Deserialize;

use crate::ImportError;

#[derive(Deserialize)]
pub struct Collection {
    pub name: String,
    pub group: u8,
    pub items: Vec<Item>,
}

#[derive(Deserialize)]
pub enum Item {
    #[serde(rename = "achv")]
    Achievement(u32),
    #[serde(rename = "mini")]
    Mini(u32),
    #[serde(rename = "recp")]
    Recipe(u32),
    #[serde(rename = "skin")]
    Skin(u32),
}

pub(crate) fn import_all(
    collections: &[Collection],
) -> Result<Vec<domain::collection::Collection>, ImportError> {
    collections.iter().map(import).collect()
}

fn import(collection: &Collection) -> Result<domain::collection::Collection, ImportError> {
    let name = Name::new(&collection.name)?;
    let group = collection.group;
    let items = collection.items.iter().map(CollectionItem::from).collect();
    Ok(domain::collection::Collection { name, group, items })
}

impl From<&Item> for CollectionItem {
    fn from(item: &Item) -> Self {
        match item {
            Item::Achievement(id) => Self::Achievement(AchievementId(*id)),
            Item::Mini(id) => Self::Mini(MiniId(*id)),
            Item::Recipe(id) => Self::Recipe(RecipeId(*id)),
            Item::Skin(id) => Self::Skin(SkinId(*id)),
        }
    }
}
