use domain::{map::{Map, MapSlug}, release::ReleaseSlug, Name};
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

pub(crate) struct MapRow {
    pub name: String,
    pub slug: String,
    pub release_slug: String,
}

impl From<MapRow> for Map {
    // Panic on failure. Every write goes through the domain.
    fn from(row: MapRow) -> Self {
        let name = Name::new(&row.name).expect("invalid map name in database");
        let slug = MapSlug::new(&row.slug).expect("invalid map slug in database");
        Self { name, slug }
    }
}
