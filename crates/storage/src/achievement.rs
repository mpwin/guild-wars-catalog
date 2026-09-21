use domain::achievement::Achievement;

use crate::db::Db;

impl Db {
    pub async fn save_achievement(&self, achievement: &Achievement) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO achievements (id, name, description, requirement)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (id) DO UPDATE
            SET name        = EXCLUDED.name,
                description = EXCLUDED.description,
                requirement = EXCLUDED.requirement
            "#,
            achievement.id.0 as i64,
            achievement.name.as_str(),
            achievement.description,
            achievement.requirement,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
