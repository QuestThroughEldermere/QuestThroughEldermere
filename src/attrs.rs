use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Attr {
    Strength,
    Dexterity,
    Speed,
    Brains,
    Magic,
    Perception,
}

pub const ATTRS: [Attr; 6] = [
    Attr::Strength,
    Attr::Dexterity,
    Attr::Speed,
    Attr::Brains,
    Attr::Magic,
    Attr::Perception,
];

impl Attr {
    pub fn label(self) -> &'static str {
        match self {
            Attr::Strength => "Strength",
            Attr::Dexterity => "Dexterity",
            Attr::Speed => "Speed",
            Attr::Brains => "Brains",
            Attr::Magic => "Magic",
            Attr::Perception => "Perception",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Attr::Strength => "Str",
            Attr::Dexterity => "Dex",
            Attr::Speed => "Spd",
            Attr::Brains => "Brn",
            Attr::Magic => "Mag",
            Attr::Perception => "Per",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AttrBlock {
    pub strength: i32,
    pub dexterity: i32,
    pub speed: i32,
    pub brains: i32,
    pub magic: i32,
    pub perception: i32,
}

impl Default for AttrBlock {
    fn default() -> Self {
        Self {
            strength: 1,
            dexterity: 1,
            speed: 1,
            brains: 1,
            magic: 1,
            perception: 1,
        }
    }
}

impl AttrBlock {
    pub fn get(&self, a: Attr) -> i32 {
        match a {
            Attr::Strength => self.strength,
            Attr::Dexterity => self.dexterity,
            Attr::Speed => self.speed,
            Attr::Brains => self.brains,
            Attr::Magic => self.magic,
            Attr::Perception => self.perception,
        }
    }

    pub fn set(&mut self, a: Attr, v: i32) {
        let v = v.clamp(0, 100);
        match a {
            Attr::Strength => self.strength = v,
            Attr::Dexterity => self.dexterity = v,
            Attr::Speed => self.speed = v,
            Attr::Brains => self.brains = v,
            Attr::Magic => self.magic = v,
            Attr::Perception => self.perception = v,
        }
    }

    pub fn add(&mut self, a: Attr, delta: i32) {
        self.set(a, self.get(a) + delta);
    }

    pub fn sum(&self) -> i32 {
        ATTRS.iter().map(|a| self.get(*a)).sum()
    }

    /// Distribute `points` across attrs using a simple template for monsters.
    pub fn from_points_template(points: i32) -> Self {
        let mut b = Self::default();
        // Prefer combat-relevant attrs for a melee hostile.
        let order = [
            Attr::Strength,
            Attr::Speed,
            Attr::Dexterity,
            Attr::Perception,
            Attr::Brains,
            Attr::Magic,
        ];
        let mut remaining = points - 6; // already 1 each
        let mut i = 0;
        while remaining > 0 {
            b.add(order[i % order.len()], 1);
            remaining -= 1;
            i += 1;
        }
        b
    }
}

/// Draft XP curve: round(12 * ln(level + 1) + 8)
pub fn xp_to_next(level: i32) -> i32 {
    let l = level.max(1) as f64;
    (12.0 * (l + 1.0).ln() + 8.0).round() as i32
}

pub fn attack_interval_secs(speed: i32) -> f32 {
    ((100.0 - speed as f32) / 100.0).max(0.2)
}

pub fn move_speed_px(speed: i32) -> f32 {
    crate::constants::BASE_MOVE_PX_S * (1.0 + speed as f32 / 100.0)
}

pub fn max_hp(level: i32, strength: i32) -> i32 {
    level + strength
}

/// Max mana = level + Magic (mirrors HP = level + Strength).
pub fn max_mana(level: i32, magic: i32) -> i32 {
    level + magic
}

/// Regen tick interval from a 1–100 attribute: max(0.05, 1.0 − attr/100).
pub fn regen_interval_secs(attr: i32) -> f32 {
    (1.0 - attr as f32 / 100.0).max(0.05)
}
