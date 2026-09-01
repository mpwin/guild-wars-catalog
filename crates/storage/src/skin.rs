use domain::skin::{ArmorSlot, ArmorWeight, Skin, SkinKind, WeaponKind};

use crate::db::Db;

impl Db {
    pub async fn save_skin(&self, skin: &Skin) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO skins (id, name, kind, weapon_kind, armor_slot, armor_weight)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (id) DO UPDATE
            SET name = EXCLUDED.name,
                kind = EXCLUDED.kind,
                weapon_kind = EXCLUDED.weapon_kind,
                armor_slot = EXCLUDED.armor_slot,
                armor_weight = EXCLUDED.armor_weight
            "#,
            id(skin),
            name(skin),
            kind(skin),
            weapon_kind(skin),
            armor_slot(skin),
            armor_weight(skin),
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

fn id(skin: &Skin) -> i64 {
    i64::from(skin.id.get())
}

fn name(skin: &Skin) -> &str {
    skin.name.as_str()
}

fn kind(skin: &Skin) -> &str {
    match &skin.kind {
        SkinKind::Weapon(_) => "Weapon",
        SkinKind::Armor { slot: _, weight: _ } => "Armor",
        SkinKind::Back => "Back",
    }
}

fn weapon_kind(skin: &Skin) -> Option<&'static str> {
    let SkinKind::Weapon(kind) = &skin.kind else {
        return None;
    };

    Some(match kind {
        WeaponKind::Axe => "Axe",
        WeaponKind::Dagger => "Dagger",
        WeaponKind::Focus => "Focus",
        WeaponKind::Greatsword => "Greatsword",
        WeaponKind::Hammer => "Hammer",
        WeaponKind::HarpoonGun => "Harpoon Gun",
        WeaponKind::Longbow => "Longbow",
        WeaponKind::Mace => "Mace",
        WeaponKind::Pistol => "Pistol",
        WeaponKind::Rifle => "Rifle",
        WeaponKind::Scepter => "Scepter",
        WeaponKind::Shield => "Shield",
        WeaponKind::ShortBow => "Short Bow",
        WeaponKind::Spear => "Spear",
        WeaponKind::Staff => "Staff",
        WeaponKind::Sword => "Sword",
        WeaponKind::Torch => "Torch",
        WeaponKind::Trident => "Trident",
        WeaponKind::Warhorn => "Warhorn",
    })
}

fn armor_slot(skin: &Skin) -> Option<&'static str> {
    let SkinKind::Armor { slot, .. } = &skin.kind else {
        return None;
    };

    Some(match slot {
        ArmorSlot::Head => "Head",
        ArmorSlot::HeadAquatic => "Head Aquatic",
        ArmorSlot::Shoulder => "Shoulder",
        ArmorSlot::Chest => "Chest",
        ArmorSlot::Hand => "Hand",
        ArmorSlot::Leg => "Leg",
        ArmorSlot::Foot => "Foot",
    })
}

fn armor_weight(skin: &Skin) -> Option<&'static str> {
    let SkinKind::Armor { weight, .. } = &skin.kind else {
        return None;
    };

    Some(match weight {
        ArmorWeight::Heavy => "Heavy",
        ArmorWeight::Medium => "Medium",
        ArmorWeight::Light => "Light",
    })
}
