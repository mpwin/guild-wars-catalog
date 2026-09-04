use domain::{map::Map, release::ReleaseSlug};
use serde::Serialize;
use sqlx::PgConnection;

pub(crate) async fn save(
    conn: &mut PgConnection,
    map: &Map,
    release_slug: &ReleaseSlug,
    position: i32,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO maps (name, slug, release_slug, position)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (slug) DO UPDATE
        SET name = EXCLUDED.name,
            release_slug = EXCLUDED.release_slug,
            position = EXCLUDED.position
        "#,
        map.name.as_str(),
        map.slug.as_str(),
        release_slug.as_str(),
        position,
    )
    .execute(&mut *conn)
    .await?;

    Ok(())
}

#[derive(Serialize)]
pub struct MapSummary {
    pub name: String,
    pub slug: String,
}
