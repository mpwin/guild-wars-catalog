use crate::Name;

#[derive(Debug)]
pub struct Skin {
    pub id: SkinId,
    pub name: Name,
    pub kind: SkinKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SkinId(u32);

impl SkinId {
    pub fn new(value: u32) -> Self {
        Self(value)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

#[derive(Debug)]
pub enum SkinKind {
    Weapon(WeaponKind),
    Armor { slot: ArmorSlot, weight: ArmorWeight },
    Back,
}

#[derive(Debug)]
pub enum WeaponKind {
    Axe,
    Dagger,
    Focus,
    Greatsword,
    Hammer,
    HarpoonGun,
    Longbow,
    Mace,
    Pistol,
    Rifle,
    Scepter,
    Shield,
    ShortBow,
    Spear,
    Staff,
    Sword,
    Torch,
    Trident,
    Warhorn,
}

#[derive(Debug)]
pub enum ArmorSlot {
    Head,
    HeadAquatic,
    Shoulder,
    Chest,
    Hand,
    Leg,
    Foot,
}

#[derive(Debug)]
pub enum ArmorWeight {
    Heavy,
    Medium,
    Light,
}
