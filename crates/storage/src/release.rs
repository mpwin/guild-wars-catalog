use domain::release::Release;

use crate::db::Db;

impl Db {
    pub async fn save_release(&self, release: &Release) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO releases (name, slug)
            VALUES ($1, $2)
            ON CONFLICT (slug) DO UPDATE
            SET name = EXCLUDED.name
            "#,
            release.name.as_str(),
            release.slug.as_str(),
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
