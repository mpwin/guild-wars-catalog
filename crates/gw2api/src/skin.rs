use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Skin {
    pub id: u32,
    pub name: String,

    #[serde(flatten)]
    pub kind: Kind,
}

#[derive(Deserialize, Debug)]
#[serde(tag = "type", content = "details")]
pub enum Kind {
    Weapon(WeaponDetails),
    Armor(ArmorDetails),
    Back,
    Gathering,
}

#[derive(Deserialize, Debug)]
pub struct WeaponDetails {
    #[serde(rename = "type")]
    pub kind: WeaponKind,
}

#[derive(Deserialize, PartialEq, Debug)]
pub enum WeaponKind {
    Axe,
    Dagger,
    Focus,
    Greatsword,
    Hammer,
    Longbow,
    Mace,
    Pistol,
    Rifle,
    Scepter,
    Shield,
    Shortbow,
    Spear,
    Speargun,
    Staff,
    Sword,
    Trident,
    Torch,
    Warhorn,
}

#[derive(Deserialize, Debug)]
pub struct ArmorDetails {
    #[serde(rename = "type")]
    pub kind: ArmorKind,
    pub weight_class: WeightClass,
}

#[derive(Deserialize, PartialEq, Debug)]
pub enum ArmorKind {
    Helm,
    HelmAquatic,
    Shoulders,
    Coat,
    Gloves,
    Leggings,
    Boots,
}

#[derive(Deserialize, PartialEq, Debug)]
pub enum WeightClass {
    Heavy,
    Medium,
    Light,
    Clothing,
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADAMANT_GUARD_GREATSWORD: &str = r#"{
        "name": "Adamant Guard Greatsword",
        "type": "Weapon",
        "flags": [
            "ShowInWardrobe"
        ],
        "restrictions": [],
        "rarity": "Basic",
        "id": 4308,
        "icon": "https://render.guildwars2.com/file/4BD9DB0304A290D461AD70315361F9F0E650C0CB/575196.png",
        "details": {
            "type": "Greatsword",
            "damage_type": "Physical"
        }
    }"#;

    const DREADNOUGHT_HAUBERK: &str = r#"{
        "name": "Dreadnought Hauberk",
        "type": "Armor",
        "flags": [
            "ShowInWardrobe"
        ],
        "restrictions": [
            "Charr"
        ],
        "rarity": "Basic",
        "id": 359,
        "icon": "https://render.guildwars2.com/file/2572F523D9DF46E9A874692E044E6CCEAB327F12/61131.png",
        "details": {
            "type": "Coat",
            "weight_class": "Heavy"
        }
    }"#;

    const THE_ASCENSION: &str = r#"{
        "name": "The Ascension",
        "type": "Back",
        "flags": [
            "ShowInWardrobe",
            "HideIfLocked"
        ],
        "restrictions": [],
        "rarity": "Legendary",
        "id": 6561,
        "icon": "https://render.guildwars2.com/file/C72336A9140CC9F2B34CCFCDCE2B217B380A1ADC/1313065.png"
    }"#;

    #[test]
    fn reads_a_weapon_skin() {
        let skin: Skin = serde_json::from_str(ADAMANT_GUARD_GREATSWORD).unwrap();

        assert_eq!(skin.id, 4308);
        assert_eq!(skin.name, "Adamant Guard Greatsword");

        let Kind::Weapon(details) = skin.kind else {
            panic!("expected Kind::Weapon, got {:?}", skin.kind);
        };

        assert_eq!(details.kind, WeaponKind::Greatsword);
    }

    #[test]
    fn reads_an_armor_skin() {
        let skin: Skin = serde_json::from_str(DREADNOUGHT_HAUBERK).unwrap();

        assert_eq!(skin.id, 359);
        assert_eq!(skin.name, "Dreadnought Hauberk");

        let Kind::Armor(details) = skin.kind else {
            panic!("expected Kind::Armor, got {:?}", skin.kind);
        };

        assert_eq!(details.kind, ArmorKind::Coat);
        assert_eq!(details.weight_class, WeightClass::Heavy);
    }

    #[test]
    fn reads_a_back_skin() {
        let skin: Skin = serde_json::from_str(THE_ASCENSION).unwrap();

        assert_eq!(skin.id, 6561);
        assert_eq!(skin.name, "The Ascension");
    }
}
