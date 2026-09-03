use std::collections::HashMap;

use domain::{
    release::{Release, ReleaseSlug},
    map::Map,
    Name,
};

use crate::{db::Db, map};

impl Db {
    pub async fn releases(&self) -> sqlx::Result<Vec<Release>> {
        let rows = sqlx::query_as!(
            ReleaseRow,
            r#"
            SELECT name, slug
            FROM releases
            ORDER BY position
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let map_rows = sqlx::query_as!(
            map::MapRow,
            r#"
            SELECT name, slug, release_slug
            FROM maps
            ORDER BY release_slug, position
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let mut maps_by_release: HashMap<String, Vec<Map>> = HashMap::new();
        for row in map_rows {
            maps_by_release
                .entry(row.release_slug.clone())
                .or_default()
                .push(row.into());
        }

        let mut releases = Vec::with_capacity(rows.len());
        for row in rows {
            let maps = maps_by_release.remove(&row.slug).unwrap_or_default();
            releases.push(row.into_release(maps));
        }

        Ok(releases)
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

struct ReleaseRow {
    name: String,
    slug: String,
}

impl ReleaseRow {
    fn into_release(self, maps: Vec<Map>) -> Release {
        let name = Name::new(&self.name).expect("invalid release in database");
        let slug = ReleaseSlug::new(&self.slug).expect("invalid release in database");
        Release { name, slug, maps }
    }
}
