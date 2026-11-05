use domain::{
    Name,
    skin::{Skin, SkinId},
};
use serde::{Deserialize, de::IgnoredAny};

use crate::client::Client;

impl Client {
    pub async fn skin_ids(&self) -> reqwest::Result<Vec<SkinId>> {
        let ids: Vec<u32> = self.get("skins", &()).await?;
        Ok(ids.into_iter().map(SkinId).collect())
    }

    pub async fn skins(&self, ids: &[SkinId]) -> reqwest::Result<Vec<Skin>> {
        let ids = ids
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let skins: Vec<ApiSkin> = self.get("skins", &[("ids", ids)]).await?;
        Ok(skins.into_iter().filter_map(import).collect())
    }
}

fn import(skin: ApiSkin) -> Option<Skin> {
    let id = SkinId(skin.id);
    let name = Name::new(&skin.name).ok()?;
    let kind = match skin.kind {
        Kind::Weapon(details) => domain::skin::SkinKind::Weapon(weapon(details.kind)?),
        Kind::Armor(details) => domain::skin::SkinKind::Armor {
            slot: details.kind.into(),
            weight: weight(details.weight_class)?,
        },
        Kind::Back => domain::skin::SkinKind::Back,
        Kind::Gathering(_) => return None,
    };

    Some(Skin { id, name, kind })
}

fn weapon(kind: WeaponKind) -> Option<domain::skin::WeaponKind> {
    use domain::skin::WeaponKind as Domain;

    match kind {
        WeaponKind::Axe => Some(Domain::Axe),
        WeaponKind::Dagger => Some(Domain::Dagger),
        WeaponKind::Focus => Some(Domain::Focus),
        WeaponKind::Greatsword => Some(Domain::Greatsword),
        WeaponKind::Hammer => Some(Domain::Hammer),
        WeaponKind::LargeBundle => None,
        WeaponKind::Longbow => Some(Domain::Longbow),
        WeaponKind::Mace => Some(Domain::Mace),
        WeaponKind::Pistol => Some(Domain::Pistol),
        WeaponKind::Rifle => Some(Domain::Rifle),
        WeaponKind::Scepter => Some(Domain::Scepter),
        WeaponKind::Shield => Some(Domain::Shield),
        WeaponKind::Shortbow => Some(Domain::ShortBow),
        WeaponKind::SmallBundle => None,
        WeaponKind::Spear => Some(Domain::Spear),
        WeaponKind::Speargun => Some(Domain::HarpoonGun),
        WeaponKind::Staff => Some(Domain::Staff),
        WeaponKind::Sword => Some(Domain::Sword),
        WeaponKind::Torch => Some(Domain::Torch),
        WeaponKind::Toy => None,
        WeaponKind::ToyTwoHanded => None,
        WeaponKind::Trident => Some(Domain::Trident),
        WeaponKind::Warhorn => Some(Domain::Warhorn),
    }
}

fn weight(class: WeightClass) -> Option<domain::skin::ArmorWeight> {
    match class {
        WeightClass::Heavy => Some(domain::skin::ArmorWeight::Heavy),
        WeightClass::Medium => Some(domain::skin::ArmorWeight::Medium),
        WeightClass::Light => Some(domain::skin::ArmorWeight::Light),
        WeightClass::Clothing => None,
    }
}

impl From<ArmorKind> for domain::skin::ArmorSlot {
    fn from(kind: ArmorKind) -> Self {
        match kind {
            ArmorKind::Helm => Self::Head,
            ArmorKind::HelmAquatic => Self::HeadAquatic,
            ArmorKind::Shoulders => Self::Shoulder,
            ArmorKind::Coat => Self::Chest,
            ArmorKind::Gloves => Self::Hand,
            ArmorKind::Leggings => Self::Leg,
            ArmorKind::Boots => Self::Foot,
        }
    }
}

#[derive(Deserialize, Debug)]
struct ApiSkin {
    id: u32,
    name: String,

    #[serde(flatten)]
    kind: Kind,
}

#[derive(Deserialize, Debug)]
#[serde(tag = "type", content = "details")]
enum Kind {
    Weapon(WeaponDetails),
    Armor(ArmorDetails),
    Back,
    Gathering(IgnoredAny),
}

#[derive(Deserialize, Debug)]
struct WeaponDetails {
    #[serde(rename = "type")]
    kind: WeaponKind,
}

#[derive(Deserialize, PartialEq, Debug)]
enum WeaponKind {
    Axe,
    Dagger,
    Focus,
    Greatsword,
    Hammer,
    LargeBundle,
    Longbow,
    Mace,
    Pistol,
    Rifle,
    Scepter,
    Shield,
    Shortbow,
    SmallBundle,
    Spear,
    Speargun,
    Staff,
    Sword,
    Torch,
    Toy,
    ToyTwoHanded,
    Trident,
    Warhorn,
}

#[derive(Deserialize, Debug)]
struct ArmorDetails {
    #[serde(rename = "type")]
    kind: ArmorKind,
    weight_class: WeightClass,
}

#[derive(Deserialize, PartialEq, Debug)]
enum ArmorKind {
    Helm,
    HelmAquatic,
    Shoulders,
    Coat,
    Gloves,
    Leggings,
    Boots,
}

#[derive(Deserialize, PartialEq, Debug)]
enum WeightClass {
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
        let skin: ApiSkin = serde_json::from_str(ADAMANT_GUARD_GREATSWORD).unwrap();

        assert_eq!(skin.id, 4308);
        assert_eq!(skin.name, "Adamant Guard Greatsword");

        let Kind::Weapon(details) = skin.kind else {
            panic!("expected Kind::Weapon, got {:?}", skin.kind);
        };

        assert_eq!(details.kind, WeaponKind::Greatsword);
    }

    #[test]
    fn reads_an_armor_skin() {
        let skin: ApiSkin = serde_json::from_str(DREADNOUGHT_HAUBERK).unwrap();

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
        let skin: ApiSkin = serde_json::from_str(THE_ASCENSION).unwrap();

        assert_eq!(skin.id, 6561);
        assert_eq!(skin.name, "The Ascension");
    }

    #[test]
    fn imports_a_weapon_skin() {
        let skin = import(serde_json::from_str(ADAMANT_GUARD_GREATSWORD).unwrap()).unwrap();

        assert_eq!(skin.id, domain::skin::SkinId(4308));
        assert_eq!(skin.name.as_str(), "Adamant Guard Greatsword");
        assert!(matches!(
            skin.kind,
            domain::skin::SkinKind::Weapon(domain::skin::WeaponKind::Greatsword)
        ));
    }

    #[test]
    fn imports_an_armor_skin() {
        let skin = import(serde_json::from_str(DREADNOUGHT_HAUBERK).unwrap()).unwrap();

        assert!(matches!(
            skin.kind,
            domain::skin::SkinKind::Armor {
                slot: domain::skin::ArmorSlot::Chest,
                weight: domain::skin::ArmorWeight::Heavy,
            }
        ));
    }

    #[test]
    fn imports_a_back_skin() {
        let skin = import(serde_json::from_str(THE_ASCENSION).unwrap()).unwrap();

        assert!(matches!(skin.kind, domain::skin::SkinKind::Back));
    }

    #[test]
    fn skips_a_nameless_skin() {
        let skin = ApiSkin {
            id: 1,
            name: String::from(""),
            kind: Kind::Weapon(WeaponDetails {
                kind: WeaponKind::Greatsword,
            }),
        };

        assert!(import(skin).is_none());
    }
}
