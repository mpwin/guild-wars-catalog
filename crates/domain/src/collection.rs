use crate::{map::MapSlug, release::ReleaseSlug, skin::SkinId, Name};

pub struct Collection {
    pub name: Name,
    pub items: Vec<CollectionItem>,
}

pub enum CollectionOwner {
    Release(ReleaseSlug),
    Map(MapSlug),
}

pub enum CollectionItem {
    Skin(SkinId),
}
