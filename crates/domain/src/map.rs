use crate::{release::ReleaseSlug, slug, Name, SlugError};

pub struct Map {
    pub name: Name,
    pub slug: MapSlug,
    pub release_slug: ReleaseSlug,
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
