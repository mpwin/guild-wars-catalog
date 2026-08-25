use std::time::Duration;
use tokio::time::sleep;

use gw2api::client::Client;

pub async fn skins() -> anyhow::Result<SkinsFetched> {
    let client = Client::new()?;
    let skin_ids = client.skin_ids().await?;

    for batch in skin_ids.chunks(200) {
        let skins = client.skins(batch).await?;

        for skin in skins {
            println!("{:?}", skin);
        }

        sleep(Duration::from_secs(2)).await;
    }

    Ok(SkinsFetched {
        fetched: 0,
        skipped: 0,
    })
}

pub struct SkinsFetched {
    pub fetched: u32,
    pub skipped: u32,
}
