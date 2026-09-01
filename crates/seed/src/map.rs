use domain::{map::MapSlug, release::ReleaseSlug, Name, NameError, SlugError};
use serde::Deserialize;
use thiserror::Error;

#[derive(Deserialize)]
pub struct Map {
    pub name: String,
    pub slug: String,
}

pub fn import(map: &Map, release_slug: &ReleaseSlug) -> Result<domain::map::Map, ImportError> {
    let name = Name::new(&map.name)?;
    let slug = MapSlug::new(&map.slug)?;

    Ok(domain::map::Map {
        name,
        slug,
        release_slug: release_slug.clone(),
    })
}

#[derive(Error, Debug)]
pub enum ImportError {
    #[error(transparent)]
    Name(#[from] NameError),
    #[error(transparent)]
    Slug(#[from] SlugError),
}
