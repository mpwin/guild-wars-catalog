use domain::map::Map;

use crate::db::Db;

impl Db {
    pub async fn save_map(&self, map: &Map) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO maps (name, slug)
            VALUES ($1, $2)
            "#,
            map.name.as_str(),
            map.slug.as_str(),
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
