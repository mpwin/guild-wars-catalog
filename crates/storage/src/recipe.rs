use domain::recipe::Recipe;

use crate::db::Db;

impl Db {
    pub async fn save_recipe(&self, recipe: &Recipe) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO recipes (id, name)
            VALUES ($1, $2)
                ON CONFLICT (id) DO UPDATE
               SET name = EXCLUDED.name
            "#,
            recipe.id.0 as i64,
            recipe.name.as_str(),
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
