use domain::{
    Name,
    mini::{Mini, MiniId},
};
use serde::Deserialize;

use crate::client::Client;

impl Client {
    pub async fn mini_ids(&self) -> reqwest::Result<Vec<MiniId>> {
        let ids: Vec<u32> = self.get("minis", &()).await?;
        Ok(ids.into_iter().map(MiniId).collect())
    }

    pub async fn minis(&self, ids: &[MiniId]) -> reqwest::Result<Vec<Mini>> {
        let ids = ids
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let minis: Vec<ApiMini> = self.get("minis", &[("ids", ids)]).await?;
        Ok(minis.into_iter().filter_map(import).collect())
    }
}

fn import(mini: ApiMini) -> Option<Mini> {
    let id = MiniId(mini.id);
    let name = Name::new(&mini.name).ok()?;

    Some(Mini { id, name })
}

#[derive(Deserialize)]
struct ApiMini {
    id: u32,
    name: String,
}
