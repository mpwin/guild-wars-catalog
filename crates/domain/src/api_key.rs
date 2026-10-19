use thiserror::Error;

pub struct ApiKey(String);

impl ApiKey {
    pub fn new(key: &str) -> Result<Self, ApiKeyError> {
        let key = key.trim();

        if key.is_empty() {
            return Err(ApiKeyError::Empty);
        }
        Ok(Self(key.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Error, Debug)]
pub enum ApiKeyError {
    #[error("API key cannot be empty")]
    Empty,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_an_empty_key() {
        assert!(matches!(ApiKey::new("  "), Err(ApiKeyError::Empty)));
    }
}
