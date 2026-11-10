use std::collections::BTreeMap;

use domain::{
    collection::{Collection, CollectionItem},
    map::MapSlug,
    release::ReleaseSlug,
};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};

pub(crate) async fn for_release(pool: &PgPool, slug: &str) -> sqlx::Result<Vec<CollectionGroup>> {
    let rows = sqlx::query_as!(
        CollectionRow,
        r#"
        SELECT  id, name, group_number
        FROM    collections
        WHERE   release_slug = $1
        "#,
        slug,
    )
    .fetch_all(pool)
    .await?;

    with_items(pool, rows).await
}

pub(crate) async fn for_map(pool: &PgPool, slug: &str) -> sqlx::Result<Vec<CollectionGroup>> {
    let rows = sqlx::query_as!(
        CollectionRow,
        r#"
        SELECT  id, name, group_number
        FROM    collections
        WHERE   map_slug = $1
        "#,
        slug,
    )
    .fetch_all(pool)
    .await?;

    with_items(pool, rows).await
}

async fn with_items(pool: &PgPool, rows: Vec<CollectionRow>) -> sqlx::Result<Vec<CollectionGroup>> {
    let mut groups: BTreeMap<i32, Vec<CollectionDetails>> = BTreeMap::new();
    for row in rows {
        let items = items_for_collection(pool, row.id).await?;
        groups
            .entry(row.group_number)
            .or_default()
            .push(CollectionDetails {
                name: row.name,
                items: items,
            });
    }
    Ok(groups.into_values().collect())
}

async fn items_for_collection(
    pool: &PgPool,
    collection_id: i64,
) -> sqlx::Result<Vec<CollectionItemDetails>> {
    let items = sqlx::query!(
        r#"
        SELECT     collection_items.kind,
                   collection_items.achievement_id,
                   collection_items.mini_id,
                   collection_items.recipe_id,
                   collection_items.skin_id,
                   achievements.name AS "achievement_name?",
                   achievements.requirement AS "achievement_requirement?",
                   minis.name AS "mini_name?",
                   recipes.name AS "recipe_name?",
                   skins.name AS "skin_name?",
                   skins.kind AS "skin_kind?",
                   skins.weapon_kind AS "weapon_kind?",
                   skins.armor_slot AS "armor_slot?",
                   skins.armor_weight AS "armor_weight?"
        FROM       collection_items
        LEFT JOIN  achievements
                   ON achievements.id = collection_items.achievement_id
        LEFT JOIN  minis
                   ON minis.id = collection_items.mini_id
        LEFT JOIN  recipes
                   ON recipes.id = collection_items.recipe_id
        LEFT JOIN  skins
                   ON skins.id = collection_items.skin_id
        WHERE      collection_items.collection_id = $1
        ORDER BY   collection_items.position
        "#,
        collection_id,
    )
    .fetch_all(pool)
    .await?;

    let items = items
        .into_iter()
        .map(|item| match item.kind.as_str() {
            "Achievement" => CollectionItemDetails::Achievement {
                id: item
                    .achievement_id
                    .expect("achievement_id should be present"),
                name: item
                    .achievement_name
                    .expect("achievement_name should be present"),
                requirement: item.achievement_requirement.unwrap(),
            },
            "Mini" => CollectionItemDetails::Mini {
                id: item.mini_id.expect("mini_id should be present"),
                name: item.mini_name.expect("mini_name should be present"),
            },
            "Recipe" => CollectionItemDetails::Recipe {
                id: item.recipe_id.expect("recipe_id should be present"),
                name: item.recipe_name.expect("recipe_name should be present"),
            },
            "Skin" => CollectionItemDetails::Skin {
                id: item.skin_id.expect("skin_id should be present"),
                name: item.skin_name.expect("skin_name should be present"),
                details: skin_details(
                    item.skin_kind,
                    item.weapon_kind,
                    item.armor_slot,
                    item.armor_weight,
                ),
            },
            kind => panic!("collection_items.kind holds an unknown value: {kind}"),
        })
        .collect();

    Ok(items)
}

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
        INSERT INTO collections (name, group_number, owner_kind, release_slug, map_slug)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id
        "#,
        collection.name.as_str(),
        collection.group as i32,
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
            INSERT INTO collection_items (collection_id, position, kind, achievement_id, mini_id, recipe_id, skin_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            collection_id,
            position as i32,
            item_kind(item),
            achievement_id(item),
            mini_id(item),
            recipe_id(item),
            skin_id(item),
        )
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

pub type CollectionGroup = Vec<CollectionDetails>;

#[derive(Serialize)]
pub struct CollectionDetails {
    pub name: String,
    pub items: Vec<CollectionItemDetails>,
}

#[derive(Serialize)]
#[serde(tag = "kind")]
pub enum CollectionItemDetails {
    Achievement {
        id: i64,
        name: String,
        requirement: String,
    },
    Mini {
        id: i64,
        name: String,
    },
    Recipe {
        id: i64,
        name: String,
    },
    Skin {
        id: i64,
        name: String,
        details: SkinDetails,
    },
}

#[derive(Serialize)]
#[serde(tag = "kind")]
pub enum SkinDetails {
    Weapon { weapon: String },
    Armor { slot: String, weight: String },
    Back,
}

struct CollectionRow {
    id: i64,
    name: String,
    group_number: i32,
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
        CollectionItem::Achievement(_) => "Achievement",
        CollectionItem::Mini(_) => "Mini",
        CollectionItem::Recipe(_) => "Recipe",
        CollectionItem::Skin(_) => "Skin",
    }
}

fn achievement_id(item: &CollectionItem) -> Option<i64> {
    if let CollectionItem::Achievement(id) = item {
        Some(id.0 as i64)
    } else {
        None
    }
}

fn mini_id(item: &CollectionItem) -> Option<i64> {
    if let CollectionItem::Mini(id) = item {
        Some(id.0 as i64)
    } else {
        None
    }
}

fn recipe_id(item: &CollectionItem) -> Option<i64> {
    if let CollectionItem::Recipe(id) = item {
        Some(id.0 as i64)
    } else {
        None
    }
}

fn skin_id(item: &CollectionItem) -> Option<i64> {
    if let CollectionItem::Skin(id) = item {
        Some(id.0 as i64)
    } else {
        None
    }
}

fn skin_details(
    kind: Option<String>,
    weapon_kind: Option<String>,
    armor_slot: Option<String>,
    armor_weight: Option<String>,
) -> SkinDetails {
    match kind.as_deref() {
        Some("Weapon") => SkinDetails::Weapon {
            weapon: weapon_kind.expect("skins.weapon_kind should be present"),
        },
        Some("Armor") => SkinDetails::Armor {
            slot: armor_slot.expect("skins.armor_slot should be present"),
            weight: armor_weight.expect("skins.armor_weight should be present"),
        },
        Some("Back") => SkinDetails::Back,
        Some(kind) => panic!("skins.kind holds an unknown value: {kind}"),
        None => panic!("skins.kind should be present"),
    }
}
