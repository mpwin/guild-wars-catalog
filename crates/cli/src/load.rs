use std::path::Path;

use anyhow::Context;
use storage::db::Db;

const DATA_DIR: &str = "data/releases";

pub async fn all(db: &Db) -> anyhow::Result<()> {
    for document in seed::all(Path::new(DATA_DIR))? {
        let release = seed::release::import(&document.release)
            .with_context(|| format!("importing release {}", document.release.name))?;
        db.save_release(&release).await?;

        for map in document.maps {
            let map = seed::map::import(&map, &release.slug)
                .with_context(|| format!("importing map {}", map.name))?;
            db.save_map(&map).await?;
        }
    }
    Ok(())
}
