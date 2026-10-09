use serde::{Serialize, de::DeserializeOwned};

const GW2_API_BASE_URL: &str = "https://api.guildwars2.com/v2/";

pub struct Client {
    client: reqwest::Client,
}

impl Client {
    pub fn new() -> reqwest::Result<Self> {
        let client = reqwest::Client::builder().build()?;

        Ok(Self { client })
    }

    pub async fn get<Q, R>(&self, path: &str, query: &Q) -> reqwest::Result<R>
    where
        Q: Serialize,
        R: DeserializeOwned,
    {
        self.client
            .get(format!("{GW2_API_BASE_URL}{path}"))
            .query(query)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}
