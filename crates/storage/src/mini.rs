use domain::mini::Mini;

use crate::db::Db;

impl Db {
    pub async fn save_mini(&self, mini: &Mini) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO minis (id, name)
            VALUES ($1, $2)
                ON CONFLICT (id) DO UPDATE
               SET name = EXCLUDED.name
            "#,
            mini.id.0 as i64,
            mini.name.as_str(),
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
