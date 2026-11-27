use crate::constants::bracket_bonus;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageType {
    A, // crushing
    B, // cutting
    C, // piercing
}

impl DamageType {
    pub fn label(self) -> &'static str {
        match self {
            DamageType::A => "crush",
            DamageType::B => "cut",
            DamageType::C => "pierce",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeaponRange {
    A,
    B,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeaponSkill {
    Melee,
    Ranged,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum WeaponSpecial {
    ExtraDamage,
    ExtraVsType { monster_tag: String },
    ProcFire,
    ProcFrost,
    Lifesteal,
    StunChance,
    CritBoost,
    ChainLightning,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: &'static str,
    pub name: &'static str,
    pub damage_type: DamageType,
    pub range: WeaponRange,
    pub skill: WeaponSkill,
}

pub const WEAPONS: &[WeaponDef] = &[
    WeaponDef { id: "battleaxe", name: "Battleaxe", damage_type: DamageType::B, range: WeaponRange::A, skill: WeaponSkill::Melee },
    WeaponDef { id: "dagger", name: "Dagger", damage_type: DamageType::B, range: WeaponRange::A, skill: WeaponSkill::Melee },
    WeaponDef { id: "sword", name: "Sword", damage_type: DamageType::B, range: WeaponRange::A, skill: WeaponSkill::Melee },
    WeaponDef { id: "club", name: "Club", damage_type: DamageType::A, range: WeaponRange::A, skill: WeaponSkill::Melee },
    WeaponDef { id: "quarterstaff", name: "Quarterstaff", damage_type: DamageType::A, range: WeaponRange::A, skill: WeaponSkill::Melee },
    WeaponDef { id: "bow", name: "Bow", damage_type: DamageType::C, range: WeaponRange::B, skill: WeaponSkill::Ranged },
    WeaponDef { id: "sling", name: "Sling", damage_type: DamageType::A, range: WeaponRange::B, skill: WeaponSkill::Ranged },
    WeaponDef { id: "crossbow", name: "Crossbow", damage_type: DamageType::C, range: WeaponRange::B, skill: WeaponSkill::Ranged },
    WeaponDef { id: "warhammer", name: "Warhammer", damage_type: DamageType::A, range: WeaponRange::A, skill: WeaponSkill::Melee },
    WeaponDef { id: "spear", name: "Spear", damage_type: DamageType::C, range: WeaponRange::A, skill: WeaponSkill::Melee },
    WeaponDef { id: "javelin", name: "Javelin", damage_type: DamageType::C, range: WeaponRange::B, skill: WeaponSkill::Ranged },
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponItem {
    pub def_id: String,
    pub map_level: i32,
    pub name_a: String,
    pub name_b: Option<String>,
    pub rare: bool,
    pub special: Option<WeaponSpecial>,
}

impl WeaponItem {
    pub fn display_name(&self) -> String {
        self.name_b.clone().unwrap_or_else(|| self.name_a.clone())
    }

    pub fn normal(def: &WeaponDef, map_level: i32) -> Self {
        Self {
            def_id: def.id.into(),
            map_level,
            name_a: def.name.into(),
            name_b: None,
            rare: false,
            special: None,
        }
    }

    pub fn rare_random(map_level: i32) -> Self {
        let def = &WEAPONS[fastrand::usize(0..WEAPONS.len())];
        let bonus = bracket_bonus(map_level);
        let _ = bonus;
        let specials = [
            WeaponSpecial::ExtraDamage,
            WeaponSpecial::ExtraVsType { monster_tag: "humanoid".into() },
            WeaponSpecial::ProcFire,
            WeaponSpecial::ProcFrost,
            WeaponSpecial::Lifesteal,
            WeaponSpecial::StunChance,
            WeaponSpecial::CritBoost,
            WeaponSpecial::ChainLightning,
        ];
        let special = specials[fastrand::usize(0..specials.len())].clone();
        let fantasy = [
            format!("Fang of {}", def.name),
            format!("Ember{}", def.name),
            format!("Night{}", def.name),
            format!("Storm{}", def.name),
            format!("Blood{}", def.name),
            format!("Wyrm{}", def.name),
        ];
        Self {
            def_id: def.id.into(),
            map_level,
            name_a: def.name.into(),
            name_b: Some(fantasy[fastrand::usize(0..fantasy.len())].clone()),
            rare: true,
            special: Some(special),
        }
    }
}

pub fn find_weapon(id: &str) -> Option<&'static WeaponDef> {
    WEAPONS.iter().find(|w| w.id == id)
}

pub fn random_normal_weapon(map_level: i32) -> WeaponItem {
    let def = &WEAPONS[fastrand::usize(0..WEAPONS.len())];
    WeaponItem::normal(def, map_level)
}

pub fn weapon_range_cells(def: &WeaponDef, strength: i32) -> f32 {
    match def.range {
        WeaponRange::A => 1.6,
        WeaponRange::B => (strength * 2).max(1) as f32,
    }
}