use thiserror::Error;

pub(crate) fn parse(slug: &str) -> Result<String, SlugError> {
    let slug = slug.trim();

    if slug.is_empty() {
        return Err(SlugError::Empty);
    }
    if slug.chars().any(|c| !valid_slug_char(c)) {
        return Err(SlugError::InvalidChar);
    }
    Ok(slug.to_owned())
}

fn valid_slug_char(c: char) -> bool {
    matches!(c, 'a'..='z' | '0'..='9' | '-')
}

#[derive(Error, PartialEq, Debug)]
pub enum SlugError {
    #[error("slug is empty")]
    Empty,
    #[error("slug contains an invalid character")]
    InvalidChar,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_an_empty_slug() {
        assert_eq!(parse(""), Err(SlugError::Empty));
    }

    #[test]
    fn rejects_a_slug_with_an_invalid_character() {
        assert_eq!(parse("lion's-arch"), Err(SlugError::InvalidChar));
    }
}
