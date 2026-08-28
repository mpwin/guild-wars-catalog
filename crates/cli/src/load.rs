use std::path::Path;

use storage::db::Db;

const DATA_DIR: &str = "data/releases";

pub async fn all(db: &Db) -> anyhow::Result<()> {
    let releases = seed::release::all(Path::new(DATA_DIR))?;

    for release in releases {
        match seed::release::import(release) {
            Some(release) => {
                db.save_release(&release).await?;
            },
            None => {},
        }
    }

    Ok(())
}
