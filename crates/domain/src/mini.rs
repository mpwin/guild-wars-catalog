use crate::Name;

pub struct Mini {
    pub id: MiniId,
    pub name: Name,
}

pub struct MiniId(pub u32);
