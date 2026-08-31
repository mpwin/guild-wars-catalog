use thiserror::Error;

use crate::Name;

pub struct Map {
    pub name: Name,
    pub slug: MapSlug,
}

#[derive(PartialEq, Debug)]
pub struct MapSlug(String);

impl MapSlug {
    pub fn new(slug: &str) -> Result<Self, MapSlugError> {
        let slug = slug.trim();

        if slug.is_empty() {
            return Err(MapSlugError::Empty);
        }
        if slug.chars().any(|c| !valid_slug_char(c)) {
            return Err(MapSlugError::InvalidChar);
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

#[derive(Error, PartialEq, Debug)]
pub enum MapSlugError {
    #[error("map slug cannot be empty")]
    Empty,
    #[error("map slug contains an invalid character")]
    InvalidChar,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_slug_that_is_empty() {
        assert_eq!(MapSlug::new(""), Err(MapSlugError::Empty));
    }

    #[test]
    fn rejects_a_slug_that_contains_an_invalid_character() {
        assert_eq!(MapSlug::new("lion's-arch"), Err(MapSlugError::InvalidChar));
    }
}
