//! Pass 10 spell framework: enums, catalog, mana costs, helpers.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ManaCost {
    /// A: current character level
    A,
    /// B: level − Magic, min 1
    B,
    /// C: level per second while active (drain)
    C,
    /// D: 100% of current mana
    D,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageMode {
    /// A: Magic attribute per second of duration
    A,
    /// B: map/zone level per second
    B,
    /// C: no damage
    C,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimMode {
    A, // alternate colour
    B, // spin
    C, // blink visible
    D, // none
    E, // solid colour for duration
    F, // 1s flash
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OriginMode {
    A, // caster position
    B, // targeted tile
    C, // targeted actor
    D, // entire zone
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RangeMode {
    A, // distance = Magic
    B, // radius = Magic
    C, // entire zone
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeMode {
    A, // single tile
    B, // line
    C, // circle
    D, // cone
    E, // entire zone
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DurationMode {
    A, // Magic seconds
    B, // until dispelled
    C, // until reaches target
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeedMode {
    A, // Magic cells/sec
    B, // zone level / sec
    C, // entire map simultaneous
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimColour {
    White,
    Red,
    LightBlue,
    Black,
    Green,
    Yellow,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellEffectKind {
    SenseMagic,
    MagicLock,
    Fire,
    Frost,
    Spin,
    Push,
    Accelerate,
    Slow,
    Firebomb,
    IceBlast,
    Lightning,
    Shield,
    Scattershot,
    IceAge,
    Nightfall,
    Dawn,
    Firestorm,
    Curse,
    Benediction,
}

#[derive(Clone, Debug)]
pub struct SpellDef {
    pub id: i32,
    pub key: &'static str,
    pub name: &'static str,
    pub bracket_lo: i32,
    pub bracket_hi: i32,
    pub mana: ManaCost,
    pub damage: DamageMode,
    pub anim: AnimMode,
    pub colour: AnimColour,
    pub origin: OriginMode,
    pub range: RangeMode,
    pub shape: ShapeMode,
    pub duration: DurationMode,
    pub speed: SpeedMode,
    pub effect: SpellEffectKind,
}

pub fn spell_by_id(id: i32) -> Option<&'static SpellDef> {
    SPELLS.iter().find(|s| s.id == id)
}

pub fn spell_by_key(key: &str) -> Option<&'static SpellDef> {
    SPELLS.iter().find(|s| s.key == key)
}

pub fn spells_in_bracket(zone_level: i32) -> Vec<&'static SpellDef> {
    SPELLS
        .iter()
        .filter(|s| zone_level >= s.bracket_lo && zone_level <= s.bracket_hi)
        .collect()
}

pub fn can_acquire(spell: &SpellDef, zone_level: i32) -> bool {
    zone_level >= spell.bracket_lo && zone_level <= spell.bracket_hi
}

/// Instant mana spend amount (for A/B/D). Returns None for C (channel).
pub fn mana_cost_amount(spell: &SpellDef, level: i32, magic: i32, current_mana: i32) -> Option<i32> {
    match spell.mana {
        ManaCost::A => Some(level.max(1)),
        ManaCost::B => Some((level - magic).max(1)),
        ManaCost::C => None,
        ManaCost::D => Some(current_mana.max(0)),
    }
}

pub fn duration_secs(mode: DurationMode, magic: i32) -> f32 {
    match mode {
        DurationMode::A => magic.max(1) as f32,
        DurationMode::B => 9999.0, // until dispelled
        DurationMode::C => 0.5,    // until reaches target — short travel window
    }
}

pub fn range_cells(mode: RangeMode, magic: i32) -> f32 {
    match mode {
        RangeMode::A => magic.max(1) as f32,
        RangeMode::B => magic.max(1) as f32,
        RangeMode::C => 9999.0,
    }
}

/// Damage per second for DoT / sustained.
pub fn damage_per_sec(mode: DamageMode, magic: i32, zone_level: i32) -> i32 {
    match mode {
        DamageMode::A => magic.max(0),
        DamageMode::B => zone_level.max(1),
        DamageMode::C => 0,
    }
}

/// Legacy helpers used by older call sites.
pub fn damage_from_letter(letter: char, magic: i32) -> i32 {
    match letter {
        'A' => magic.max(1),
        'B' => 5 + magic / 10,
        'C' => 0,
        _ => magic.max(1),
    }
}

pub fn range_from_letter(letter: char, magic: i32) -> f32 {
    match letter {
        'A' => magic.max(1) as f32,
        'B' => magic.max(1) as f32,
        'C' => 9999.0,
        _ => magic.max(1) as f32,
    }
}

pub fn spell_ids_1_to_40() -> Vec<i32> {
    SPELLS
        .iter()
        .filter(|s| s.bracket_hi <= 40)
        .map(|s| s.id)
        .collect()
}

pub static SPELLS: &[SpellDef] = &[
    // —— 1–20 ——
    SpellDef {
        id: 1,
        key: "sense_magic",
        name: "Sense magic",
        bracket_lo: 1,
        bracket_hi: 20,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::A,
        colour: AnimColour::White,
        origin: OriginMode::A,
        range: RangeMode::B,
        shape: ShapeMode::C,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::SenseMagic,
    },
    SpellDef {
        id: 2,
        key: "magic_lock",
        name: "Magic lock",
        bracket_lo: 1,
        bracket_hi: 20,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::A,
        colour: AnimColour::White,
        origin: OriginMode::C,
        range: RangeMode::A,
        shape: ShapeMode::A,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::MagicLock,
    },
    SpellDef {
        id: 3,
        key: "fire",
        name: "Fire",
        bracket_lo: 1,
        bracket_hi: 20,
        mana: ManaCost::A,
        damage: DamageMode::A,
        anim: AnimMode::A,
        colour: AnimColour::Red,
        origin: OriginMode::C,
        range: RangeMode::A,
        shape: ShapeMode::A,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Fire,
    },
    SpellDef {
        id: 4,
        key: "frost",
        name: "Frost",
        bracket_lo: 1,
        bracket_hi: 20,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::A,
        colour: AnimColour::LightBlue,
        origin: OriginMode::C,
        range: RangeMode::A,
        shape: ShapeMode::A,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Frost,
    },
    SpellDef {
        id: 5,
        key: "spin",
        name: "Spin",
        bracket_lo: 1,
        bracket_hi: 20,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::B,
        colour: AnimColour::None,
        origin: OriginMode::C,
        range: RangeMode::A,
        shape: ShapeMode::A,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Spin,
    },
    SpellDef {
        id: 6,
        key: "push",
        name: "Push",
        bracket_lo: 1,
        bracket_hi: 20,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::D,
        colour: AnimColour::None,
        origin: OriginMode::C,
        range: RangeMode::A,
        shape: ShapeMode::A,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Push,
    },
    // —— 21–40 ——
    SpellDef {
        id: 7,
        key: "accelerate",
        name: "Accelerate",
        bracket_lo: 21,
        bracket_hi: 40,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::A,
        colour: AnimColour::White,
        origin: OriginMode::C,
        range: RangeMode::A,
        shape: ShapeMode::A,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Accelerate,
    },
    SpellDef {
        id: 8,
        key: "slow",
        name: "Slow",
        bracket_lo: 21,
        bracket_hi: 40,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::D,
        colour: AnimColour::None,
        origin: OriginMode::C,
        range: RangeMode::A,
        shape: ShapeMode::A,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Slow,
    },
    SpellDef {
        id: 9,
        key: "firebomb",
        name: "Firebomb",
        bracket_lo: 21,
        bracket_hi: 40,
        mana: ManaCost::A,
        damage: DamageMode::A,
        anim: AnimMode::A,
        colour: AnimColour::Red,
        origin: OriginMode::A,
        range: RangeMode::A,
        shape: ShapeMode::B,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Firebomb,
    },
    SpellDef {
        id: 10,
        key: "ice_blast",
        name: "Ice blast",
        bracket_lo: 21,
        bracket_hi: 40,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::A,
        colour: AnimColour::LightBlue,
        origin: OriginMode::A,
        range: RangeMode::A,
        shape: ShapeMode::D,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::IceBlast,
    },
    SpellDef {
        id: 11,
        key: "lightning",
        name: "Lightning",
        bracket_lo: 21,
        bracket_hi: 40,
        mana: ManaCost::A,
        damage: DamageMode::A,
        anim: AnimMode::A,
        colour: AnimColour::White,
        origin: OriginMode::A,
        range: RangeMode::A,
        shape: ShapeMode::B,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Lightning,
    },
    SpellDef {
        id: 12,
        key: "shield",
        name: "Shield",
        bracket_lo: 21,
        bracket_hi: 40,
        mana: ManaCost::A,
        damage: DamageMode::C,
        anim: AnimMode::B,
        colour: AnimColour::None,
        origin: OriginMode::C,
        range: RangeMode::A,
        shape: ShapeMode::A,
        duration: DurationMode::A,
        speed: SpeedMode::A,
        effect: SpellEffectKind::Shield,
    },
    // —— 41–60 empty ——
    // —— 61–80 ——
    SpellDef {
        id: 13,
        key: "scattershot",
        name: "Scattershot",
        bracket_lo: 61,
        bracket_hi: 80,
        mana: ManaCost::D,
        damage: DamageMode::A,
        anim: AnimMode::E,
        colour: AnimColour::White,
        origin: OriginMode::A,
        range: RangeMode::B,
        shape: ShapeMode::B,
        duration: DurationMode::A,
        speed: SpeedMode::C,
        effect: SpellEffectKind::Scattershot,
    },
    // —— 81–100 ——
    SpellDef {
        id: 14,
        key: "ice_age",
        name: "Ice age",
        bracket_lo: 81,
        bracket_hi: 100,
        mana: ManaCost::D,
        damage: DamageMode::C,
        anim: AnimMode::E,
        colour: AnimColour::LightBlue,
        origin: OriginMode::D,
        range: RangeMode::C,
        shape: ShapeMode::E,
        duration: DurationMode::A,
        speed: SpeedMode::C,
        effect: SpellEffectKind::IceAge,
    },
    SpellDef {
        id: 15,
        key: "nightfall",
        name: "Nightfall",
        bracket_lo: 81,
        bracket_hi: 100,
        mana: ManaCost::D,
        damage: DamageMode::C,
        anim: AnimMode::E,
        colour: AnimColour::Black,
        origin: OriginMode::D,
        range: RangeMode::C,
        shape: ShapeMode::E,
        duration: DurationMode::A,
        speed: SpeedMode::C,
        effect: SpellEffectKind::Nightfall,
    },
    SpellDef {
        id: 16,
        key: "dawn",
        name: "Dawn",
        bracket_lo: 81,
        bracket_hi: 100,
        mana: ManaCost::D,
        damage: DamageMode::C,
        anim: AnimMode::F,
        colour: AnimColour::White,
        origin: OriginMode::D,
        range: RangeMode::C,
        shape: ShapeMode::E,
        duration: DurationMode::A,
        speed: SpeedMode::C,
        effect: SpellEffectKind::Dawn,
    },
    SpellDef {
        id: 17,
        key: "firestorm",
        name: "Firestorm",
        bracket_lo: 81,
        bracket_hi: 100,
        mana: ManaCost::D,
        damage: DamageMode::A,
        anim: AnimMode::A,
        colour: AnimColour::Red,
        origin: OriginMode::D,
        range: RangeMode::C,
        shape: ShapeMode::E,
        duration: DurationMode::A,
        speed: SpeedMode::C,
        effect: SpellEffectKind::Firestorm,
    },
    SpellDef {
        id: 18,
        key: "curse",
        name: "Curse",
        bracket_lo: 81,
        bracket_hi: 100,
        mana: ManaCost::D,
        damage: DamageMode::A,
        anim: AnimMode::A,
        colour: AnimColour::Green,
        origin: OriginMode::D,
        range: RangeMode::C,
        shape: ShapeMode::E,
        duration: DurationMode::A,
        speed: SpeedMode::C,
        effect: SpellEffectKind::Curse,
    },
    SpellDef {
        id: 19,
        key: "benediction",
        name: "Benediction",
        bracket_lo: 81,
        bracket_hi: 100,
        mana: ManaCost::D,
        damage: DamageMode::A,
        anim: AnimMode::A,
        colour: AnimColour::Yellow,
        origin: OriginMode::D,
        range: RangeMode::C,
        shape: ShapeMode::E,
        duration: DurationMode::A,
        speed: SpeedMode::C,
        effect: SpellEffectKind::Benediction,
    },
];
