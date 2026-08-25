pub fn skins() -> SkinsFetched {
    SkinsFetched {
        fetched: 0,
        skipped: 0,
    }
}

pub struct SkinsFetched {
    pub fetched: u32,
    pub skipped: u32,
}
