use domain::{map::Map, release::ReleaseSlug};
use serde::Serialize;
use sqlx::PgConnection;

use crate::{
    collection::{self, CollectionDetails, Owner},
    db::Db,
};

impl Db {
    pub async fn map_details(&self, slug: &str) -> sqlx::Result<Option<MapDetails>> {
        let map = sqlx::query!(
            r#"
            SELECT  name
            FROM    maps
            WHERE   slug = $1
            "#,
            slug,
        )
        .fetch_optional(&self.pool)
        .await?;

        let Some(map) = map else {
            return Ok(None);
        };

        let collections = collection::for_map(&self.pool, slug).await?;

        Ok(Some(MapDetails {
            name: map.name,
            slug: slug.to_owned(),
            collections,
        }))
    }
}

pub(crate) async fn save_all(
    connection: &mut PgConnection,
    maps: &[Map],
    release_slug: &ReleaseSlug,
) -> sqlx::Result<()> {
    for (position, map) in maps.iter().enumerate() {
        save(connection, map, release_slug, position as i32).await?;
    }
    Ok(())
}

async fn save(
    connection: &mut PgConnection,
    map: &Map,
    release_slug: &ReleaseSlug,
    position: i32,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO maps (name, slug, release_slug, position)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (slug) DO UPDATE
        SET name = EXCLUDED.name,
            release_slug = EXCLUDED.release_slug,
            position = EXCLUDED.position
        "#,
        map.name.as_str(),
        map.slug.as_str(),
        release_slug.as_str(),
        position,
    )
    .execute(&mut *connection)
    .await?;

    collection::save_all(&mut *connection, &map.collections, Owner::Map(&map.slug)).await?;

    Ok(())
}

#[derive(Serialize)]
pub struct MapSummary {
    pub name: String,
    pub slug: String,
}

#[derive(Serialize)]
pub struct MapDetails {
    pub name: String,
    pub slug: String,
    pub collections: Vec<CollectionDetails>,
}
