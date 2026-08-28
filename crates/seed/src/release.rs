use std::fs;
use std::io;
use std::path::Path;

use anyhow::Context;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Release {
    pub name: String,
    pub slug: String,
}

#[derive(Deserialize)]
struct Document {
    release: Release,
}

pub fn all(dir: &Path) -> anyhow::Result<Vec<Release>> {
    let mut paths = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;

    paths.sort();
    paths.iter().map(|path| read(path)).collect()
}

fn read(path: &Path) -> anyhow::Result<Release> {
    let text = std::fs::read_to_string(path)?;
    let yaml_doc: Document = serde_yaml_ng::from_str(&text)?;
    Ok(yaml_doc.release)
}

pub fn import(release: Release) -> Option<domain::release::Release> {
    let name = domain::release::ReleaseName::new(&release.name).ok()?;
    let slug = domain::release::ReleaseSlug::new(&release.slug).ok()?;
    Some(domain::release::Release { name, slug })
}
