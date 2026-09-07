use domain::{
    collection::{Collection, CollectionItem},
    map::MapSlug,
    release::ReleaseSlug,
};
use sqlx::PgConnection;

pub(crate) async fn save_all(
    connection: &mut PgConnection,
    collections: &[Collection],
    owner: Owner<'_>,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        DELETE FROM collections
        WHERE  release_slug IS NOT DISTINCT FROM $1
        AND    map_slug     IS NOT DISTINCT FROM $2
        "#,
        release_slug(&owner),
        map_slug(&owner),
    )
    .execute(&mut *connection)
    .await?;

    for collection in collections {
        save(connection, collection, &owner).await?;
    }
    Ok(())
}

async fn save(
    connection: &mut PgConnection,
    collection: &Collection,
    owner: &Owner<'_>,
) -> sqlx::Result<()> {
    let id = sqlx::query_scalar!(
        r#"
        INSERT INTO collections (name, owner_kind, release_slug, map_slug)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
        collection.name.as_str(),
        owner_kind(owner),
        release_slug(owner),
        map_slug(owner),
    )
    .fetch_one(&mut *connection)
    .await?;

    save_items(connection, &collection.items, id).await?;

    Ok(())
}

async fn save_items(
    connection: &mut PgConnection,
    items: &[CollectionItem],
    collection_id: i64,
) -> sqlx::Result<()> {
    for (position, item) in items.iter().enumerate() {
        sqlx::query!(
            r#"
            INSERT INTO collection_items (collection_id, position, kind, skin_id)
            VALUES ($1, $2, $3, $4)
            "#,
            collection_id,
            position as i32,
            item_kind(item),
            skin_id(item),
        )
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

pub(crate) enum Owner<'a> {
    Release(&'a ReleaseSlug),
    Map(&'a MapSlug),
}

fn owner_kind(owner: &Owner) -> &'static str {
    match owner {
        Owner::Release(_) => "Release",
        Owner::Map(_) => "Map",
    }
}

fn release_slug<'a>(owner: &Owner<'a>) -> Option<&'a str> {
    match owner {
        Owner::Release(slug) => Some(slug.as_str()),
        Owner::Map(_) => None,
    }
}

fn map_slug<'a>(owner: &Owner<'a>) -> Option<&'a str> {
    match owner {
        Owner::Release(_) => None,
        Owner::Map(slug) => Some(slug.as_str()),
    }
}

fn item_kind(item: &CollectionItem) -> &'static str {
    match item {
        CollectionItem::Skin(_) => "Skin",
    }
}

fn skin_id(item: &CollectionItem) -> i64 {
    match item {
        CollectionItem::Skin(id) => i64::from(id.get()),
    }
}
