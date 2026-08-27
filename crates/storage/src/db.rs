use sqlx::PgPool;

pub struct Db {
    pub pool: PgPool,
}

impl Db {
    pub async fn connect(url: &str) -> sqlx::Result<Self> {
        let pool = PgPool::connect(url).await?;
        Ok(Self { pool })
    }
}
