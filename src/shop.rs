//! Adjacent NPC/shop inventories and trade pricing (pass 16).

use crate::armour::ArmourItem;
use crate::inventory::{Backpack, ItemKind, ItemStack};
use crate::loot::{armour_to_stack, weapon_to_stack};
use crate::weapons::WeaponItem;
use std::collections::HashMap;

/// Stable key for a shop/NPC partner on the current map.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ShopKey {
    pub x: usize,
    pub y: usize,
}

pub fn item_buy_price(item: &ItemStack) -> i32 {
    let base = match item.kind {
        ItemKind::Weapon => 12 + item.map_level * 6,
        ItemKind::Armour => 14 + item.map_level * 7,
        ItemKind::Light => 4,
        ItemKind::Consumable => 3,
        ItemKind::Misc => 5 + item.map_level,
    };
    (base * item.qty.max(1)).max(1)
}

/// Sell value is half of buy price (rounded down, min 1).
pub fn item_sell_price(item: &ItemStack) -> i32 {
    (item_buy_price(item) / 2).max(1)
}

pub fn generate_shop_stock(map_level: i32, partner_name: &str) -> Backpack {
    let mut bp = Backpack::for_level(1.max(map_level / 20 + 1));
    // Force a usable 4x3 grid for shops
    bp.cols = 4;
    bp.rows = 3;
    bp.slots = vec![None; 12];

    let zl = map_level.max(1);
    let mut i = 0usize;
    let push = |bp: &mut Backpack, i: &mut usize, item: ItemStack| {
        if *i < bp.slots.len() {
            bp.slots[*i] = Some(item);
            *i += 1;
        }
    };

    push(
        &mut bp,
        &mut i,
        weapon_to_stack(WeaponItem {
            def_id: "sword".into(),
            map_level: zl,
            name_a: format!("Sword L{zl}"),
            name_b: None,
            rare: false,
            special: None,
        }),
    );
    push(
        &mut bp,
        &mut i,
        weapon_to_stack(WeaponItem {
            def_id: "dagger".into(),
            map_level: zl,
            name_a: format!("Dagger L{zl}"),
            name_b: None,
            rare: false,
            special: None,
        }),
    );
    push(
        &mut bp,
        &mut i,
        armour_to_stack(ArmourItem::normal(
            crate::armour::ArmourMaterial::Leather,
            zl,
        )),
    );
    push(
        &mut bp,
        &mut i,
        armour_to_stack(ArmourItem::normal(crate::armour::ArmourMaterial::Cloth, zl)),
    );
    push(
        &mut bp,
        &mut i,
        ItemStack {
            id: "torch".into(),
            name: "Torch".into(),
            kind: ItemKind::Light,
            qty: 5,
            map_level: 1,
            weapon: None,
            armour: None,
        },
    );
    push(
        &mut bp,
        &mut i,
        ItemStack {
            id: "herb_bundle".into(),
            name: "Herb bundle".into(),
            kind: ItemKind::Misc,
            qty: 1,
            map_level: zl,
            weapon: None,
            armour: None,
        },
    );
    push(
        &mut bp,
        &mut i,
        ItemStack {
            id: format!("ration_{partner_name}"),
            name: "Travel ration".into(),
            kind: ItemKind::Consumable,
            qty: 3,
            map_level: zl,
            weapon: None,
            armour: None,
        },
    );
    // One extra random thematic-ish misc
    push(
        &mut bp,
        &mut i,
        ItemStack {
            id: "shop_trinket".into(),
            name: "Market trinket".into(),
            kind: ItemKind::Misc,
            qty: 1,
            map_level: zl,
            weapon: None,
            armour: None,
        },
    );
    bp
}

#[derive(Clone, Debug, Default)]
pub struct ShopLedger {
    pub stocks: HashMap<ShopKey, Backpack>,
}

impl ShopLedger {
    pub fn clear(&mut self) {
        self.stocks.clear();
    }

    pub fn ensure(&mut self, key: ShopKey, map_level: i32, name: &str) -> &mut Backpack {
        if !self.stocks.contains_key(&key) {
            self.stocks
                .insert(key.clone(), generate_shop_stock(map_level, name));
        }
        self.stocks.get_mut(&key).unwrap()
    }
}
