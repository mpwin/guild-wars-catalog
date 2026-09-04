use std::collections::HashMap;

use domain::release::Release;
use serde::Serialize;

use crate::{db::Db, map::{self, MapSummary}};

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
                .push(MapSummary { name: map.name, slug: map.slug });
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

        for (position, map) in release.maps.iter().enumerate() {
            map::save(&mut transaction, map, &release.slug, position as i32).await?;
        }

        transaction.commit().await
    }
}

#[derive(Serialize)]
pub struct ReleaseSummary {
    pub name: String,
    pub slug: String,
    pub maps: Vec<MapSummary>,
}
