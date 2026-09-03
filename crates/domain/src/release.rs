use crate::{map::Map, slug, Name, SlugError};

pub struct Release {
    pub name: Name,
    pub slug: ReleaseSlug,
    pub maps: Vec<Map>,
}

#[derive(Clone)]
pub struct ReleaseSlug(String);

impl ReleaseSlug {
    pub fn new(slug: &str) -> Result<Self, SlugError> {
        Ok(Self(slug::parse(slug)?))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
