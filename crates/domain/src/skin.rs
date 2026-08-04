use thiserror::Error;

#[derive(Debug)]
pub struct Skin {
    pub id: SkinId,
    pub name: SkinName,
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

#[derive(PartialEq, Debug)]
pub struct SkinName(String);

impl SkinName {
    pub fn new(raw: &str) -> Result<Self, SkinNameError> {
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            return Err(SkinNameError::Empty);
        }

        Ok(Self(trimmed.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(PartialEq, Debug, Error)]
pub enum SkinNameError {
    #[error("skin name cannot be empty")]
    Empty,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_normal_name() {
        let name = SkinName::new("Machined Greatsword").unwrap();
        assert_eq!(name.as_str(), "Machined Greatsword");
    }

    #[test]
    fn trims_surrounding_whitespace() {
        let name = SkinName::new("  Machined Greatsword  ").unwrap();
        assert_eq!(name.as_str(), "Machined Greatsword");
    }

    #[test]
    fn rejects_an_empty_name() {
        assert_eq!(SkinName::new(""), Err(SkinNameError::Empty));
    }

    #[test]
    fn rejects_a_whitespace_only_name() {
        assert_eq!(SkinName::new("   "), Err(SkinNameError::Empty));
    }
}
