use domain::{release::ReleaseSlug, Name, NameError, SlugError};
use serde::Deserialize;
use thiserror::Error;

#[derive(Deserialize)]
pub struct Release {
    pub name: String,
    pub slug: String,
}

pub fn import(release: &Release) -> Result<domain::release::Release, ImportError> {
    let name = Name::new(&release.name)?;
    let slug = ReleaseSlug::new(&release.slug)?;
    Ok(domain::release::Release { name, slug })
}

#[derive(Error, Debug)]
pub enum ImportError {
    #[error(transparent)]
    Name(#[from] NameError),
    #[error(transparent)]
    Slug(#[from] SlugError),
}
