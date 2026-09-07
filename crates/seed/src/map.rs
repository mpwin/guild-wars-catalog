use domain::{Name, map::MapSlug};
use serde::Deserialize;

use crate::{
    ImportError,
    collection::{self, Collection},
};

#[derive(Deserialize)]
pub struct Map {
    pub name: String,
    pub slug: String,
    pub collections: Vec<Collection>,
}

pub(crate) fn import_all(maps: &[Map]) -> Result<Vec<domain::map::Map>, ImportError> {
    maps.iter().map(import).collect()
}

fn import(map: &Map) -> Result<domain::map::Map, ImportError> {
    let name = Name::new(&map.name)?;
    let slug = MapSlug::new(&map.slug)?;
    let collections = collection::import_all(&map.collections)?;

    Ok(domain::map::Map {
        name,
        slug,
        collections,
    })
}
