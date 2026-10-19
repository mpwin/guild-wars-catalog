use std::num::NonZeroU32;

use domain::ApiKey;
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use reqwest::header;
use serde::{Serialize, de::DeserializeOwned};

const GW2_API_BASE_URL: &str = "https://api.guildwars2.com/v2/";
const SCHEMA_VERSION: &str = "2025-08-29T01:00:00.000Z";
const USER_AGENT: &str = "guild-wars-catalog (+https://github.com/mpwin/guild-wars-catalog)";
const REQUESTS_PER_SECOND: NonZeroU32 = NonZeroU32::new(5).unwrap();
const BURST: NonZeroU32 = NonZeroU32::new(100).unwrap();

pub struct Client {
    client: reqwest::Client,
    limiter: DefaultDirectRateLimiter,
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
        let limiter =
            RateLimiter::direct(Quota::per_second(REQUESTS_PER_SECOND).allow_burst(BURST));
        Ok(Self { client, limiter })
    }

    pub async fn get<Q, R>(&self, path: &str, query: &Q) -> reqwest::Result<R>
    where
        Q: Serialize,
        R: DeserializeOwned,
    {
        self.limiter.until_ready().await;
        self.client
            .get(format!("{GW2_API_BASE_URL}{path}"))
            .query(query)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub(crate) async fn get_authenticated<R>(&self, path: &str, key: &ApiKey) -> reqwest::Result<R>
    where
        R: DeserializeOwned,
    {
        self.limiter.until_ready().await;
        self.client
            .get(format!("{GW2_API_BASE_URL}{path}"))
            .bearer_auth(key.as_str())
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}
