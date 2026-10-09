use reqwest::header;
use serde::{Serialize, de::DeserializeOwned};

const GW2_API_BASE_URL: &str = "https://api.guildwars2.com/v2/";
const SCHEMA_VERSION: &str = "2025-08-29T01:00:00.000Z";
const USER_AGENT: &str = "guild-wars-catalog (+https://github.com/mpwin/guild-wars-catalog)";

pub struct Client {
    client: reqwest::Client,
}

impl Client {
    pub fn new() -> reqwest::Result<Self> {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            "X-Schema-Version",
            header::HeaderValue::from_static(SCHEMA_VERSION),
        );

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .user_agent(USER_AGENT)
            .build()?;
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
