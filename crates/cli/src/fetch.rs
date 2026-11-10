use gw2api::client::Client;
use storage::db::Db;

pub async fn achievements(client: &Client, db: &Db) -> anyhow::Result<Saved> {
    let ids = client.achievement_ids().await?;
    let mut saved = 0;

    for batch in ids.chunks(200) {
        for achievement in client.achievements(batch).await? {
            db.save_achievement(&achievement).await?;
            saved += 1;
        }
    }
    Ok(Saved(saved))
}

pub async fn minis(client: &Client, db: &Db) -> anyhow::Result<Saved> {
    let ids = client.mini_ids().await?;
    let mut saved = 0;

    for batch in ids.chunks(200) {
        for mini in client.minis(batch).await? {
            db.save_mini(&mini).await?;
            saved += 1;
        }
    }
    Ok(Saved(saved))
}

pub async fn recipes(client: &Client, db: &Db) -> anyhow::Result<Saved> {
    let ids = client.recipe_ids().await?;
    let mut saved = 0;

    for batch in ids.chunks(200) {
        for recipe in client.recipes(batch).await? {
            db.save_recipe(&recipe).await?;
            saved += 1;
        }
    }
    Ok(Saved(saved))
}

pub async fn skins(client: &Client, db: &Db) -> anyhow::Result<Saved> {
    let ids = client.skin_ids().await?;
    let mut saved = 0;

    for batch in ids.chunks(200) {
        for skin in client.skins(batch).await? {
            db.save_skin(&skin).await?;
            saved += 1;
        }
    }
    Ok(Saved(saved))
}

pub struct Saved(pub u32);
