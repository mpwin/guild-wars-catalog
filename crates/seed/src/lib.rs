pub mod collection;
pub mod map;
pub mod release;

use std::fs;
use std::io;
use std::path::Path;

use anyhow::Context;
use domain::{NameError, SlugError};
use serde::Deserialize;
use thiserror::Error;

use crate::map::Map;
use crate::release::Release;

#[derive(Deserialize)]
pub struct Document {
    pub release: Release,
    pub maps: Vec<Map>,
}

pub fn all(dir: &Path) -> anyhow::Result<Vec<Document>> {
    let mut paths = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;

    paths.sort();
    paths.iter().map(|path| read(path)).collect()
}

fn read(path: &Path) -> anyhow::Result<Document> {
    let text: String = fs::read_to_string(path)
        .with_context(|| format!("reading {}", path.display()))?;
    let document: Document = serde_yaml_ng::from_str(&text)
        .with_context(|| format!("parsing {}", path.display()))?;
    Ok(document)
}

#[derive(Error, Debug)]
pub enum ImportError {
    #[error(transparent)]
    Name(#[from] NameError),
    #[error(transparent)]
    Slug(#[from] SlugError),
}
