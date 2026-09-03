use serde::Deserialize;

#[derive(Deserialize)]
pub struct Collection {
    pub name: String,
    pub items: Vec<Item>,
}

#[derive(Deserialize)]
pub enum Item {
    // #[serde(rename = "achv")]
    // Achievement(u32),
    #[serde(rename = "skin")]
    Skin(u32),
}
