use crate::{slug, Name, SlugError};

pub struct Map {
    pub name: Name,
    pub slug: MapSlug,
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
