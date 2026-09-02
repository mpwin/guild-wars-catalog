use domain::release::Release;

use crate::db::Db;

impl Db {
    pub async fn save_release(&self, release: &Release, position: i32) -> sqlx::Result<()> {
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
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
