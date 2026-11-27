use crate::armour::ArmourItem;
use crate::constants::{backpack_grid, STACK_MAX};
use crate::weapons::WeaponItem;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemStack {
    pub id: String,
    pub name: String,
    pub kind: ItemKind,
    pub qty: i32,
    pub map_level: i32,
    #[serde(default)]
    pub weapon: Option<WeaponItem>,
    #[serde(default)]
    pub armour: Option<ArmourItem>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    Weapon,
    Armour,
    Consumable,
    Misc,
    Light, // torch/lamp — left hand
}

impl ItemKind {
    pub fn short_glyph(self) -> &'static str {
        match self {
            ItemKind::Weapon => "W",
            ItemKind::Armour => "A",
            ItemKind::Consumable => "C",
            ItemKind::Misc => "?",
            ItemKind::Light => "L",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Backpack {
    pub slots: Vec<Option<ItemStack>>,
    #[serde(default = "default_cols")]
    pub cols: usize,
    #[serde(default = "default_rows")]
    pub rows: usize,
}

fn default_cols() -> usize { 4 }
fn default_rows() -> usize { 3 }

impl Backpack {
    pub fn for_level(level: i32) -> Self {
        let (n, cols, rows) = backpack_grid(level);
        Self {
            slots: vec![None; n],
            cols,
            rows,
        }
    }

    pub fn starter() -> Self {
        let mut bp = Self::for_level(1);
        let mk_w = |id: &str, name: &str| ItemStack {
            id: id.into(),
            name: name.into(),
            kind: ItemKind::Weapon,
            qty: 1,
            map_level: 1,
            weapon: Some(crate::weapons::WeaponItem {
                def_id: id.into(),
                map_level: 1,
                name_a: name.into(),
                name_b: None,
                rare: false,
                special: None,
            }),
            armour: None,
        };
        bp.slots[0] = Some(mk_w("sword", "Sword"));
        bp.slots[1] = Some(mk_w("warhammer", "Warhammer"));
        bp.slots[2] = Some(mk_w("spear", "Spear"));
        bp.slots[3] = Some(mk_w("javelin", "Javelin"));
        bp.slots[4] = Some(mk_w("bow", "Bow"));
        bp.slots[5] = Some(ItemStack {
            id: "torch".into(),
            name: "Torch".into(),
            kind: ItemKind::Light,
            qty: 3,
            map_level: 1,
            weapon: None,
            armour: None,
        });
        bp.slots[6] = Some(ItemStack {
            id: "lamp".into(),
            name: "Lamp".into(),
            kind: ItemKind::Light,
            qty: 1,
            map_level: 1,
            weapon: None,
            armour: None,
        });
        bp.slots[7] = Some(crate::loot::armour_to_stack(crate::armour::ArmourItem::normal(
            crate::armour::ArmourMaterial::Leather,
            1,
        )));
        bp
    }

    pub fn resize_for_level(&mut self, level: i32) {
        let (n, cols, rows) = backpack_grid(level);
        self.cols = cols;
        self.rows = rows;
        if self.slots.len() < n {
            self.slots.resize(n, None);
        } else if self.slots.len() > n {
            // Keep items; drop overflow only if trailing empties — otherwise keep larger
            let has_overflow = self.slots.iter().skip(n).any(|s| s.is_some());
            if !has_overflow {
                self.slots.truncate(n);
            }
        }
    }

    pub fn take(&mut self, idx: usize) -> Option<ItemStack> {
        if idx >= self.slots.len() {
            return None;
        }
        self.slots[idx].take()
    }

    pub fn add(&mut self, mut item: ItemStack) -> bool {
        let stackable = matches!(item.kind, ItemKind::Consumable | ItemKind::Misc | ItemKind::Light)
            && item.weapon.is_none()
            && item.armour.is_none();
        if stackable {
            for slot in self.slots.iter_mut() {
                if let Some(s) = slot {
                    if s.id == item.id && s.map_level == item.map_level {
                        let space = STACK_MAX - s.qty;
                        if space > 0 {
                            let take = space.min(item.qty);
                            s.qty += take;
                            item.qty -= take;
                            if item.qty <= 0 {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        for slot in self.slots.iter_mut() {
            if slot.is_none() {
                *slot = Some(item);
                return true;
            }
        }
        false
    }

    pub fn slot_is_equipped(
        &self,
        idx: usize,
        right_weapon: Option<&str>,
        left_light: Option<&str>,
        armour_name: Option<&str>,
    ) -> bool {
        let Some(item) = self.slots.get(idx).and_then(|s| s.as_ref()) else {
            return false;
        };
        match item.kind {
            ItemKind::Weapon => right_weapon.map(|id| id == item.id).unwrap_or(false),
            ItemKind::Light => left_light.map(|id| id == item.id).unwrap_or(false),
            ItemKind::Armour => armour_name.map(|n| n == item.name).unwrap_or(false),
            _ => false,
        }
    }
}