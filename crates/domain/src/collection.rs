use crate::{Name, skin::SkinId};

pub struct Collection {
    pub name: Name,
    pub items: Vec<CollectionItem>,
}

pub enum CollectionItem {
    Skin(SkinId),
}
