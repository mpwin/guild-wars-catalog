use thiserror::Error;

#[derive(Debug)]
pub struct Release {
    pub name: ReleaseName,
    pub slug: ReleaseSlug,
}

#[derive(Debug)]
pub struct ReleaseName(String);

impl ReleaseName {
    pub fn new(name: &str) -> Result<Self, ReleaseNameError> {
        let name = name.trim();

        if name.is_empty() {
            return Err(ReleaseNameError::Empty);
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Error, Debug)]
pub enum ReleaseNameError {
    #[error("release name cannot be empty")]
    Empty,
}

#[derive(Debug)]
pub struct ReleaseSlug(String);

impl ReleaseSlug {
    pub fn new(slug: &str) -> Result<Self, ReleaseSlugError> {
        let slug = slug.trim();

        if slug.is_empty() {
            return Err(ReleaseSlugError::Empty);
        }
        if slug.chars().any(|c| !valid_slug_char(c)) {
            return Err(ReleaseSlugError::InvalidCharacter);
        }
        Ok(Self(slug.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn valid_slug_char(c: char) -> bool {
    matches!(c, 'a'..='z' | '0'..='9' | '-')
}

#[derive(Error, Debug)]
pub enum ReleaseSlugError {
    #[error("release slug cannot be empty")]
    Empty,
    #[error("release slug contains an invalid character")]
    InvalidCharacter,
}
