use std::path::Path;

const DATA_DIR: &str = "data/releases";

pub async fn all() -> anyhow::Result<()> {
    let releases = seed::release::all(Path::new(DATA_DIR))?;

    for release in releases {
        println!("{:?}", release);
    }

    Ok(())
}
