use crate::constants::bracket_bonus;
use crate::weapons::DamageType;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmourCategory {
    Light,  // A
    Medium, // B
    Heavy,  // C
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmourMaterial {
    Silk,   // A -> Light
    Cloth,  // B -> Light
    Leather,// C -> Medium
    Bronze, // D -> Heavy
    Iron,   // E -> Heavy
    Steel,  // F -> Heavy
}

impl ArmourMaterial {
    pub fn label(self) -> &'static str {
        match self {
            ArmourMaterial::Silk => "Silk",
            ArmourMaterial::Cloth => "Cloth",
            ArmourMaterial::Leather => "Leather",
            ArmourMaterial::Bronze => "Bronze",
            ArmourMaterial::Iron => "Iron",
            ArmourMaterial::Steel => "Steel",
        }
    }

    pub fn category(self) -> ArmourCategory {
        match self {
            ArmourMaterial::Silk | ArmourMaterial::Cloth => ArmourCategory::Light,
            ArmourMaterial::Leather => ArmourCategory::Medium,
            ArmourMaterial::Bronze | ArmourMaterial::Iron | ArmourMaterial::Steel => {
                ArmourCategory::Heavy
            }
        }
    }

    pub fn all() -> &'static [ArmourMaterial] {
        &[
            ArmourMaterial::Silk,
            ArmourMaterial::Cloth,
            ArmourMaterial::Leather,
            ArmourMaterial::Bronze,
            ArmourMaterial::Iron,
            ArmourMaterial::Steel,
        ]
    }
}

impl ArmourCategory {
    pub fn label(self) -> &'static str {
        match self {
            ArmourCategory::Light => "Light",
            ArmourCategory::Medium => "Medium",
            ArmourCategory::Heavy => "Heavy",
        }
    }

    pub fn base_ar(self, map_level: i32) -> i32 {
        match self {
            ArmourCategory::Light => map_level,
            ArmourCategory::Medium => map_level + 5,
            ArmourCategory::Heavy => map_level + 10,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ArmourSpecial {
    VisionBonus50,
    PlusAttr(crate::attrs::Attr),
    ResistType { dtype: DamageType, bonus: i32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArmourItem {
    pub material: ArmourMaterial,
    pub map_level: i32,
    pub name_a: String,
    pub name_b: Option<String>,
    pub rare: bool,
    pub special: Option<ArmourSpecial>,
    pub monster_skin: Option<String>,
}

impl ArmourItem {
    pub fn category(&self) -> ArmourCategory {
        self.material.category()
    }

    pub fn armour_rating(&self) -> i32 {
        self.category().base_ar(self.map_level)
    }

    pub fn display_name(&self) -> String {
        if let Some(b) = &self.name_b {
            b.clone()
        } else {
            self.name_a.clone()
        }
    }

    pub fn normal(material: ArmourMaterial, map_level: i32) -> Self {
        let cat = material.category();
        Self {
            material,
            map_level,
            name_a: format!("{} {}", cat.label(), material.label()),
            name_b: None,
            rare: false,
            special: None,
            monster_skin: None,
        }
    }

    pub fn rare_from_monster(monster_name: &str, map_level: i32) -> Self {
        let skins = ["Hide", "Skin", "Scale", "Carapace", "Fur"];
        let skin = skins[fastrand::usize(0..skins.len())];
        let fantasy = [
            format!("{monster_name}'s {skin}"),
            format!("Cloak of the {monster_name}"),
            format!("{skin} of Nightwalk"),
            format!("Ward of the {monster_name}"),
        ];
        let name_b = fantasy[fastrand::usize(0..fantasy.len())].clone();
        let bonus = bracket_bonus(map_level);
        let special = match fastrand::u8(0..3) {
            0 => ArmourSpecial::VisionBonus50,
            1 => {
                let attrs = [
                    crate::attrs::Attr::Strength,
                    crate::attrs::Attr::Dexterity,
                    crate::attrs::Attr::Speed,
                    crate::attrs::Attr::Brains,
                    crate::attrs::Attr::Magic,
                    crate::attrs::Attr::Perception,
                ];
                ArmourSpecial::PlusAttr(attrs[fastrand::usize(0..attrs.len())])
            }
            _ => {
                let dts = [DamageType::A, DamageType::B, DamageType::C];
                ArmourSpecial::ResistType {
                    dtype: dts[fastrand::usize(0..dts.len())],
                    bonus,
                }
            }
        };
        // Rare monster-skin treated as Leather/Medium visually unless heavy theme
        let material = ArmourMaterial::Leather;
        Self {
            material,
            map_level,
            name_a: format!("Medium {}", material.label()),
            name_b: Some(name_b),
            rare: true,
            special: Some(special),
            monster_skin: Some(monster_name.into()),
        }
    }

    pub fn resist_vs(&self, dtype: DamageType) -> i32 {
        match &self.special {
            Some(ArmourSpecial::ResistType { dtype: d, bonus }) if *d == dtype => *bonus,
            _ => 0,
        }
    }

    pub fn vision_mult(&self) -> f32 {
        match &self.special {
            Some(ArmourSpecial::VisionBonus50) => 1.5,
            _ => 1.0,
        }
    }
}

pub fn random_normal_armour(map_level: i32) -> ArmourItem {
    let mats = ArmourMaterial::all();
    ArmourItem::normal(mats[fastrand::usize(0..mats.len())], map_level)
}