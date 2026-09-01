use domain::map::Map;

use crate::db::Db;

impl Db {
    pub async fn save_map(&self, map: &Map) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO maps (name, slug, release_slug)
            VALUES ($1, $2, $3)
            ON CONFLICT (slug) DO UPDATE
            SET name = EXCLUDED.name,
                release_slug = EXCLUDED.release_slug
            "#,
            map.name.as_str(),
            map.slug.as_str(),
            map.release_slug.as_str(),
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
