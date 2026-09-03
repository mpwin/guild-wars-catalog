use domain::{map::MapSlug, Name};
use serde::Deserialize;

use crate::{collection::Collection, ImportError};

#[derive(Deserialize)]
pub struct Map {
    pub name: String,
    pub slug: String,
    pub collections: Vec<Collection>,
}

pub fn import_all(maps: &[Map]) -> Result<Vec<domain::map::Map>, ImportError> {
    maps.iter().map(import).collect()
}

fn import(map: &Map) -> Result<domain::map::Map, ImportError> {
    let name = Name::new(&map.name)?;
    let slug = MapSlug::new(&map.slug)?;
    Ok(domain::map::Map { name, slug })
}
