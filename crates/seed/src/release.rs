use domain::{Name, release::ReleaseSlug};
use serde::Deserialize;

use crate::{Document, ImportError, collection::Collection, map};

#[derive(Deserialize)]
pub struct Release {
    pub name: String,
    pub slug: String,
    pub collections: Vec<Collection>,
}

pub fn import(document: &Document) -> Result<domain::release::Release, ImportError> {
    let name = Name::new(&document.release.name)?;
    let slug = ReleaseSlug::new(&document.release.slug)?;
    let maps = map::import_all(&document.maps)?;
    Ok(domain::release::Release { name, slug, maps })
}
