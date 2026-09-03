use domain::{
    release::{Release, ReleaseSlug},
    Name,
};

use crate::db::Db;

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

        Ok(rows.into_iter().map(Release::from).collect())
    }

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

struct ReleaseRow {
    name: String,
    slug: String,
}

impl From<ReleaseRow> for Release {
    // Panic on failure. Every write goes through the domain.
    fn from(row: ReleaseRow) -> Self {
        let name = Name::new(&row.name).expect("invalid release in database");
        let slug = ReleaseSlug::new(&row.slug).expect("invalid release in database");
        Self { name, slug }
    }
}
