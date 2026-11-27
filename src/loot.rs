use crate::armour::{random_normal_armour, ArmourItem};
use crate::constants::gold_bracket_range;
use crate::inventory::{ItemKind, ItemStack};
use crate::weapons::{random_normal_weapon, WeaponItem};

#[derive(Clone, Debug)]
pub struct DropResult {
    pub items: Vec<ItemStack>,
    pub gold: i32,
    pub log: Vec<String>,
}

const THEMATIC: &[&str] = &[
    "Bone Charm",
    "Wolf Tooth",
    "Tattered Banner",
    "Rusty Key",
    "Herb Pouch",
    "Cracked Mirror",
    "Old Coin Purse",
    "Map Scrap",
    "Flint Stone",
    "Glowmushroom",
];

/// Independent rolls per design-content-pass2.
pub fn roll_monster_drops(monster_name: &str, map_level: i32) -> DropResult {
    let mut items = Vec::new();
    let mut log = Vec::new();
    let mut gold = 0;

    // 80% gold
    if fastrand::u8(1..=100) <= 80 {
        let (lo, hi) = gold_bracket_range(map_level);
        gold = fastrand::i32(lo..=hi);
        log.push(format!("Loot: {gold} gold."));
    }

    // 20% normal weapon
    if fastrand::u8(1..=100) <= 20 {
        let w = random_normal_weapon(map_level);
        log.push(format!("Loot: {}.", w.display_name()));
        items.push(weapon_to_stack(w));
    }

    // 20% normal armour
    if fastrand::u8(1..=100) <= 20 {
        let a = random_normal_armour(map_level);
        log.push(format!("Loot: {} (AR {}).", a.display_name(), a.armour_rating()));
        items.push(armour_to_stack(a));
    }

    // 20% thematic object
    if fastrand::u8(1..=100) <= 20 {
        let name = THEMATIC[fastrand::usize(0..THEMATIC.len())];
        log.push(format!("Loot: {name}."));
        items.push(ItemStack {
            id: format!("obj_{}", name.to_lowercase().replace(' ', "_")),
            name: name.into(),
            kind: ItemKind::Misc,
            qty: 1,
            map_level,
            weapon: None,
            armour: None,
        });
    }

    // 1% rare weapon
    if fastrand::u8(1..=100) <= 1 {
        let w = WeaponItem::rare_random(map_level);
        log.push(format!("Rare weapon: {}!", w.display_name()));
        items.push(weapon_to_stack(w));
    }

    // 1% rare armour
    if fastrand::u8(1..=100) <= 1 {
        let a = ArmourItem::rare_from_monster(monster_name, map_level);
        log.push(format!("Rare armour: {}!", a.display_name()));
        items.push(armour_to_stack(a));
    }

    // 80% monster meat
    if fastrand::u8(1..=100) <= 80 {
        let meat = format!("{monster_name} Meat");
        log.push(format!("Loot: {meat}."));
        items.push(ItemStack {
            id: "monster_meat".into(),
            name: meat,
            kind: ItemKind::Consumable,
            qty: 1,
            map_level,
            weapon: None,
            armour: None,
        });
    }

    DropResult { items, gold, log }
}

pub fn weapon_to_stack(w: WeaponItem) -> ItemStack {
    ItemStack {
        id: w.def_id.clone(),
        name: w.display_name(),
        kind: ItemKind::Weapon,
        qty: 1,
        map_level: w.map_level,
        weapon: Some(w),
        armour: None,
    }
}

pub fn armour_to_stack(a: ArmourItem) -> ItemStack {
    ItemStack {
        id: format!("armour_{}", a.material.label().to_lowercase()),
        name: a.display_name(),
        kind: ItemKind::Armour,
        qty: 1,
        map_level: a.map_level,
        weapon: None,
        armour: Some(a),
    }
}