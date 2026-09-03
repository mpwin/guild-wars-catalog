use domain::{release::ReleaseSlug, Name};
use serde::Deserialize;

use crate::{collection::Collection, map::{self, Map}, ImportError};

#[derive(Deserialize)]
pub struct Release {
    pub name: String,
    pub slug: String,
    pub collections: Vec<Collection>,
}

pub fn import(release: &Release, maps: &[Map]) -> Result<domain::release::Release, ImportError> {
    let name = Name::new(&release.name)?;
    let slug = ReleaseSlug::new(&release.slug)?;
    let maps = map::import_all(maps)?;
    Ok(domain::release::Release { name, slug, maps })
}
