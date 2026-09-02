use std::path::Path;

use anyhow::Context;
use storage::db::Db;

const DATA_DIR: &str = "data/releases";

pub async fn all(db: &Db) -> anyhow::Result<()> {
    let documents = seed::all(Path::new(DATA_DIR))?;

    for (position, document) in documents.into_iter().enumerate() {
        let release = seed::release::import(&document.release)
            .with_context(|| format!("importing release {}", document.release.name))?;
        db.save_release(&release, position as i32).await?;

        for (position, map) in document.maps.into_iter().enumerate() {
            let map = seed::map::import(&map, &release.slug)
                .with_context(|| format!("importing map {}", map.name))?;
            db.save_map(&map, position as i32).await?;
        }
    }
    Ok(())
}
