use std::collections::HashMap;

use domain::release::Release;
use serde::Serialize;

use crate::{
    collection::{self, CollectionDetails, Owner},
    db::Db,
    map::{self, MapSummary},
};

impl Db {
    pub async fn releases(&self) -> sqlx::Result<Vec<ReleaseSummary>> {
        let releases = sqlx::query!(
            r#"
            SELECT    name, slug
            FROM      releases
            ORDER BY  position
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let maps = sqlx::query!(
            r#"
            SELECT    name, slug, release_slug
            FROM      maps
            ORDER BY  release_slug, position
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let mut maps_by_release: HashMap<String, Vec<MapSummary>> = HashMap::new();
        for map in maps {
            maps_by_release
                .entry(map.release_slug)
                .or_default()
                .push(MapSummary {
                    name: map.name,
                    slug: map.slug,
                });
        }

        let release_summaries: Vec<ReleaseSummary> = releases
            .into_iter()
            .map(|release| ReleaseSummary {
                maps: maps_by_release.remove(&release.slug).unwrap_or_default(),
                name: release.name,
                slug: release.slug,
            })
            .collect();

        Ok(release_summaries)
    }

    pub async fn release_details(&self, slug: &str) -> sqlx::Result<Option<ReleaseDetails>> {
        let release = sqlx::query!(
            r#"
            SELECT  name
            FROM    releases
            WHERE   slug = $1
            "#,
            slug,
        )
        .fetch_optional(&self.pool)
        .await?;

        let Some(release) = release else {
            return Ok(None);
        };

        let collections = collection::for_release(&self.pool, slug).await?;

        let maps = sqlx::query_as!(
            MapSummary,
            r#"
            SELECT    name, slug
            FROM      maps
            WHERE     release_slug = $1
            ORDER BY  position
            "#,
            slug,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(Some(ReleaseDetails {
            name: release.name,
            slug: slug.to_owned(),
            collections,
            maps,
        }))
    }

    pub async fn save_release(&self, release: &Release, position: i32) -> sqlx::Result<()> {
        let mut transaction = self.pool.begin().await?;

        sqlx::query!(
            r#"
            INSERT INTO releases (name, slug, position)
            VALUES ($1, $2, $3)
            ON CONFLICT (slug) DO UPDATE
            SET name = EXCLUDED.name,
                position = EXCLUDED.position
            "#,
            release.name.as_str(),
            release.slug.as_str(),
            position,
        )
        .execute(&mut *transaction)
        .await?;

        collection::save_all(
            &mut transaction,
            &release.collections,
            Owner::Release(&release.slug),
        )
        .await?;

        map::save_all(&mut transaction, &release.maps, &release.slug).await?;

        transaction.commit().await
    }
}

#[derive(Serialize)]
pub struct ReleaseSummary {
    pub name: String,
    pub slug: String,
    pub maps: Vec<MapSummary>,
}

#[derive(Serialize)]
pub struct ReleaseDetails {
    pub name: String,
    pub slug: String,
    pub collections: Vec<CollectionDetails>,
    pub maps: Vec<MapSummary>,
}
