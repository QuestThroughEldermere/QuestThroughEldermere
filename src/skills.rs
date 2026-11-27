use crate::attrs::Attr;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SkillId {
    Melee,
    Ranged,
    Tracking,
    Swimming,
    MetalSmithing,
    PhysicalConditioning,
    Alchemy,
    Cooking,
    Woodworking,
    Lockpicking,
    Riding,
    Trapping,
    MagicItemCreation,
}

pub const ALL_SKILLS: [SkillId; 13] = [
    SkillId::Melee,
    SkillId::Ranged,
    SkillId::Tracking,
    SkillId::Swimming,
    SkillId::MetalSmithing,
    SkillId::PhysicalConditioning,
    SkillId::Alchemy,
    SkillId::Cooking,
    SkillId::Woodworking,
    SkillId::Lockpicking,
    SkillId::Riding,
    SkillId::Trapping,
    SkillId::MagicItemCreation,
];

impl SkillId {
    pub fn label(self) -> &'static str {
        match self {
            SkillId::Melee => "Melee",
            SkillId::Ranged => "Ranged",
            SkillId::Tracking => "Tracking",
            SkillId::Swimming => "Swimming",
            SkillId::MetalSmithing => "Metal smithing",
            SkillId::PhysicalConditioning => "Physical Conditioning",
            SkillId::Alchemy => "Alchemy",
            SkillId::Cooking => "Cooking",
            SkillId::Woodworking => "Woodworking",
            SkillId::Lockpicking => "Lockpicking",
            SkillId::Riding => "Riding",
            SkillId::Trapping => "Trapping",
            SkillId::MagicItemCreation => "Magic item creation",
        }
    }

    pub fn linked_attr(self) -> Attr {
        match self {
            SkillId::Melee | SkillId::PhysicalConditioning => Attr::Strength,
            SkillId::Ranged | SkillId::Lockpicking | SkillId::Riding | SkillId::Trapping => {
                Attr::Dexterity
            }
            SkillId::Swimming => Attr::Speed,
            SkillId::Tracking
            | SkillId::MetalSmithing
            | SkillId::Alchemy
            | SkillId::Cooking
            | SkillId::Woodworking => Attr::Brains,
            SkillId::MagicItemCreation => Attr::Magic,
        }
    }
}

/// Cost to buy skill level N = N² (from previous level N-1).
pub fn cost_to_buy_level(target_level: i32) -> i32 {
    target_level * target_level
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SkillSet {
    pub levels: HashMap<SkillId, i32>,
}

impl SkillSet {
    pub fn level(&self, id: SkillId) -> i32 {
        *self.levels.get(&id).unwrap_or(&0)
    }

    pub fn set_level(&mut self, id: SkillId, level: i32) {
        if level <= 0 {
            self.levels.remove(&id);
        } else {
            self.levels.insert(id, level);
        }
    }

    /// Grant free starter skill at least level 1 (does not spend bank).
    pub fn grant_free(&mut self, id: SkillId) {
        let cur = self.level(id);
        if cur < 1 {
            self.set_level(id, 1);
        }
    }

    /// Try to buy next level from bank. Returns false if unaffordable.
    pub fn buy_next(&mut self, id: SkillId, bank: &mut i32) -> bool {
        let next = self.level(id) + 1;
        let cost = cost_to_buy_level(next);
        if *bank < cost {
            return false;
        }
        *bank -= cost;
        self.set_level(id, next);
        true
    }
}

/// Skill check: 1 + skill_level independent attempts vs attribute % chance.
/// Returns true on first success.
pub fn skill_check(attr_value: i32, skill_level: i32) -> bool {
    let attempts = 1 + skill_level.max(0);
    let chance = attr_value.clamp(1, 100) as u8;
    for _ in 0..attempts {
        if fastrand::u8(1..=100) <= chance {
            return true;
        }
    }
    false
}
