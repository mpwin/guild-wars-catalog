use serde::Deserialize;

use domain::release::ReleaseSlug;

#[derive(Deserialize)]
pub struct Map {
    pub name: String,
    pub slug: String,
}

pub fn import(map: Map, release_slug: &ReleaseSlug) -> Option<domain::map::Map> {
    let name = domain::Name::new(&map.name).ok()?;
    let slug = domain::map::MapSlug::new(&map.slug).ok()?;

    Some(domain::map::Map {
        name,
        slug,
        release_slug: release_slug.clone(),
    })
}
