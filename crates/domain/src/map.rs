use crate::{Name, SlugError, collection::Collection, slug};

pub struct Map {
    pub name: Name,
    pub slug: MapSlug,
    pub collections: Vec<Collection>,
}

pub struct MapSlug(String);

impl MapSlug {
    pub fn new(slug: &str) -> Result<Self, SlugError> {
        Ok(Self(slug::parse(slug)?))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
