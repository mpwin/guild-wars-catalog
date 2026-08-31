use serde::Deserialize;

#[derive(Deserialize)]
pub struct Release {
    pub name: String,
    pub slug: String,
}

pub fn import(release: Release) -> Option<domain::release::Release> {
    let name = domain::Name::new(&release.name).ok()?;
    let slug = domain::release::ReleaseSlug::new(&release.slug).ok()?;
    Some(domain::release::Release { name, slug })
}
