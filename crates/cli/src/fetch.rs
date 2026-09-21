use std::time::Duration;
use tokio::time::sleep;

use gw2api::client::Client;
use storage::db::Db;

pub async fn achievements(client: &Client, db: &Db) -> anyhow::Result<AchievementsFetched> {
    let ids = client.achievement_ids().await?;
    let mut fetched = 0;
    let mut skipped = 0;

    for batch in ids.chunks(200) {
        for achievement in client.achievements(batch).await? {
            match gw2api::achievement::import(achievement) {
                Some(achievement) => {
                    db.save_achievement(&achievement).await?;
                    fetched += 1;
                }
                None => skipped += 1,
            }
        }
        sleep(Duration::from_secs(2)).await;
    }
    Ok(AchievementsFetched { fetched, skipped })
}

pub struct AchievementsFetched {
    pub fetched: u32,
    pub skipped: u32,
}

pub async fn skins(client: &Client, db: &Db) -> anyhow::Result<SkinsFetched> {
    let skin_ids = client.skin_ids().await?;
    let mut fetched = 0;
    let mut skipped = 0;

    for batch in skin_ids.chunks(200) {
        for skin in client.skins(batch).await? {
            match gw2api::skin::import(skin) {
                Some(skin) => {
                    db.save_skin(&skin).await?;
                    fetched += 1;
                }
                None => skipped += 1,
            }
        }

        sleep(Duration::from_secs(2)).await;
    }

    Ok(SkinsFetched { fetched, skipped })
}

pub struct SkinsFetched {
    pub fetched: u32,
    pub skipped: u32,
}
