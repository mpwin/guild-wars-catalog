const GW2_API_BASE_URL: &str = "https://api.guildwars2.com/v2";

pub struct Client {
    client: reqwest::Client,
}

impl Client {
    pub fn new() -> reqwest::Result<Self> {
        let client = reqwest::Client::builder().build()?;

        Ok(Self { client })
    }

    pub async fn get(&self, path: &str) -> reqwest::Result<String> {
        self.client
            .get(format!("{GW2_API_BASE_URL}{path}"))
            .send()
            .await?
            .error_for_status()?
            .text()
            .await
    }
}
