use serde::Deserialize;

#[derive(Deserialize)]
pub struct Release {
    pub name: String,
    pub slug: String,
}

pub fn import(release: Release) -> Option<domain::release::Release> {
    use domain::release as domain;

    let name = domain::ReleaseName::new(&release.name).ok()?;
    let slug = domain::ReleaseSlug::new(&release.slug).ok()?;
    Some(domain::Release { name, slug })
}
