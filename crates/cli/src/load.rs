use std::path::Path;

use storage::db::Db;

const DATA_DIR: &str = "data/releases";

pub async fn all(db: &Db) -> anyhow::Result<()> {
    for document in seed::all(Path::new(DATA_DIR))? {
        if let Some(release) = seed::release::import(document.release) {
            db.save_release(&release).await?;
        }
    }
    Ok(())
}
