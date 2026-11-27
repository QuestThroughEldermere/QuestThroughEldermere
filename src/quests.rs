//! Settlement quests (pass 15).

use crate::combat::kill_xp;
use crate::constants::{CELL_H, CELL_W, MAP_COLS, MAP_ROWS};
use crate::map::GameMap;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind {
    Herb,
    Flower,
    Wood,
    Metal,
    Stone,
    Mushroom,
}

impl ResourceKind {
    pub fn label(self) -> &'static str {
        match self {
            ResourceKind::Herb => "herb",
            ResourceKind::Flower => "flower",
            ResourceKind::Wood => "wood",
            ResourceKind::Metal => "metal",
            ResourceKind::Stone => "stone",
            ResourceKind::Mushroom => "mushroom",
        }
    }

    pub fn glyph(self) -> char {
        match self {
            ResourceKind::Herb => 'h',
            ResourceKind::Flower => 'f',
            ResourceKind::Wood => 'w',
            ResourceKind::Metal => 'm',
            ResourceKind::Stone => 's',
            ResourceKind::Mushroom => 'u',
        }
    }

    pub fn all() -> &'static [ResourceKind] {
        &[
            ResourceKind::Herb,
            ResourceKind::Flower,
            ResourceKind::Wood,
            ResourceKind::Metal,
            ResourceKind::Stone,
            ResourceKind::Mushroom,
        ]
    }

    pub fn random() -> Self {
        let all = Self::all();
        all[fastrand::usize(0..all.len())]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestKind {
    Slay5,
    Slay10,
    Collect5,
    Collect10,
    FindItem,
    Escort,
    Explore,
}

impl QuestKind {
    pub fn random() -> Self {
        match fastrand::u8(0..7) {
            0 => QuestKind::Slay5,
            1 => QuestKind::Slay10,
            2 => QuestKind::Collect5,
            3 => QuestKind::Collect10,
            4 => QuestKind::FindItem,
            5 => QuestKind::Escort,
            _ => QuestKind::Explore,
        }
    }

    pub fn reward_kills(self) -> i32 {
        match self {
            QuestKind::Slay5 | QuestKind::Collect5 | QuestKind::FindItem | QuestKind::Escort | QuestKind::Explore => 5,
            QuestKind::Slay10 | QuestKind::Collect10 => 10,
        }
    }

    pub fn slay_target(self) -> Option<i32> {
        match self {
            QuestKind::Slay5 => Some(5),
            QuestKind::Slay10 => Some(10),
            _ => None,
        }
    }

    pub fn collect_target(self) -> Option<i32> {
        match self {
            QuestKind::Collect5 => Some(5),
            QuestKind::Collect10 => Some(10),
            _ => None,
        }
    }

    pub fn title(self, resource: Option<ResourceKind>) -> String {
        match self {
            QuestKind::Slay5 => "Slay 5 monsters".into(),
            QuestKind::Slay10 => "Slay 10 monsters".into(),
            QuestKind::Collect5 => format!("Collect 5 {}", resource.map(|r| r.label()).unwrap_or("goods")),
            QuestKind::Collect10 => format!("Collect 10 {}", resource.map(|r| r.label()).unwrap_or("goods")),
            QuestKind::FindItem => "Find a lost personal item".into(),
            QuestKind::Escort => "Escort a lost traveller home".into(),
            QuestKind::Explore => "Explore the entire map".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct QuestGiver {
    pub id: usize,
    pub name: String,
    pub x: usize,
    pub y: usize,
    /// Pending offer until accepted (rerolled if declined/none).
    pub offer: QuestKind,
}

#[derive(Clone, Debug)]
pub struct ActiveQuest {
    pub kind: QuestKind,
    pub giver_id: usize,
    pub giver_x: usize,
    pub giver_y: usize,
    pub map_x: i32,
    pub map_y: i32,
    /// Map/zone level when the quest was accepted (journal display).
    pub zone_level: i32,
    pub progress: i32,
    pub target: i32,
    pub resource: Option<ResourceKind>,
    pub ready: bool,
}

#[derive(Clone, Debug)]
pub struct Collectible {
    pub x: usize,
    pub y: usize,
    pub kind: ResourceKind,
}

#[derive(Clone, Debug)]
pub struct EscortNpc {
    pub x: f32,
    pub y: f32,
    pub found: bool,
}

#[derive(Clone, Debug, Default)]
pub struct QuestWorld {
    pub givers: Vec<QuestGiver>,
    pub active: Option<ActiveQuest>,
    pub collectibles: Vec<Collectible>,
    pub lost_item: Option<(usize, usize)>,
    pub escort: Option<EscortNpc>,
    next_giver_id: usize,
}

impl QuestWorld {
    pub fn clear_map_props(&mut self) {
        self.givers.clear();
        self.collectibles.clear();
        self.lost_item = None;
        self.escort = None;
    }

    pub fn place_givers(&mut self, map: &GameMap) {
        self.givers.clear();
        let (hx, hy) = map.hut_rest;
        // Always one hut quest NPC near the rest fire.
        self.push_giver(near_safe(map, hx, hy), "Hut Elder");
        // Village/town: extra NPCs at shops / settlement tiles.
        match map.settlement {
            crate::map::SettlementKind::Hut => {}
            crate::map::SettlementKind::Village | crate::map::SettlementKind::Town => {
                let mut shops = Vec::new();
                for y in 0..MAP_ROWS {
                    for x in 0..MAP_COLS {
                        if matches!(map.get(x, y), crate::map::Terrain::Shop) {
                            shops.push((x, y));
                        }
                    }
                }
                // Cap so towns aren't flooded; each shop NPC can give quests.
                let names = ["Shopkeep", "Trader", "Guard", "Scribe", "Healer", "Smith", "Miller", "Watch"];
                for (i, &(sx, sy)) in shops.iter().enumerate().take(names.len()) {
                    let (gx, gy) = near_safe(map, sx, sy);
                    self.push_giver((gx, gy), names[i % names.len()]);
                }
                if shops.is_empty() {
                    let (gx, gy) = near_safe(map, hx + 6, hy);
                    self.push_giver((gx, gy), "Villager");
                }
            }
        }
    }

    fn push_giver(&mut self, pos: (usize, usize), name: &str) {
        let id = self.next_giver_id;
        self.next_giver_id += 1;
        self.givers.push(QuestGiver {
            id,
            name: name.into(),
            x: pos.0,
            y: pos.1,
            offer: QuestKind::random(),
        });
    }

    pub fn nearest_giver(&self, cx: usize, cy: usize, range: i32) -> Option<usize> {
        let mut best: Option<(usize, i32)> = None;
        for (i, g) in self.givers.iter().enumerate() {
            let d = (g.x as i32 - cx as i32).abs() + (g.y as i32 - cy as i32).abs();
            if d <= range && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    pub fn reward_xp(map_level: i32, kind: QuestKind) -> i32 {
        let n = kind.reward_kills();
        let mut total = 0;
        for _ in 0..n {
            total += kill_xp(map_level);
        }
        total
    }

    pub fn accept(
        &mut self,
        giver_idx: usize,
        map: &GameMap,
        map_x: i32,
        map_y: i32,
    ) -> Result<String, String> {
        if self.active.is_some() {
            return Err("You already have an active quest. Finish or abandon it first (talk again).".into());
        }
        let Some(g) = self.givers.get(giver_idx).cloned() else {
            return Err("No one here.".into());
        };
        let kind = g.offer;
        let resource = match kind {
            QuestKind::Collect5 | QuestKind::Collect10 => Some(ResourceKind::random()),
            _ => None,
        };
        let target = kind
            .slay_target()
            .or_else(|| kind.collect_target())
            .unwrap_or(1);
        self.collectibles.clear();
        self.lost_item = None;
        self.escort = None;

        match kind {
            QuestKind::Collect5 | QuestKind::Collect10 => {
                let n = kind.collect_target().unwrap_or(5) as usize;
                let rk = resource.unwrap();
                for _ in 0..n {
                    if let Some((x, y)) = random_wild_cell(map) {
                        self.collectibles.push(Collectible { x, y, kind: rk });
                    }
                }
            }
            QuestKind::FindItem => {
                if let Some(p) = random_wild_cell(map) {
                    self.lost_item = Some(p);
                }
            }
            QuestKind::Escort => {
                if let Some((x, y)) = random_wild_cell(map) {
                    self.escort = Some(EscortNpc {
                        x: x as f32 * CELL_W,
                        y: y as f32 * CELL_H,
                        found: false,
                    });
                }
            }
            _ => {}
        }

        self.active = Some(ActiveQuest {
            kind,
            giver_id: g.id,
            giver_x: g.x,
            giver_y: g.y,
            map_x,
            map_y,
            zone_level: map.zone_level,
            progress: 0,
            target,
            resource,
            ready: false,
        });

        Ok(format!(
            "{}: \"{}\". Talk again [E] to turn in when done.",
            g.name,
            kind.title(resource)
        ))
    }

    pub fn abandon(&mut self) -> String {
        self.active = None;
        self.collectibles.clear();
        self.lost_item = None;
        self.escort = None;
        "Quest abandoned.".into()
    }

    /// Journal delete/abandon (same as abandon for the single open-quest soft limit).
    pub fn abandon_from_journal(&mut self) -> String {
        if self.active.is_none() {
            return "No open quests in the journal.".into();
        }
        self.abandon()
    }

    pub fn open_quests(&self) -> Vec<&ActiveQuest> {
        self.active.iter().collect()
    }

    pub fn on_monster_killed(&mut self) {
        let Some(a) = self.active.as_mut() else { return };
        if let Some(t) = a.kind.slay_target() {
            a.progress = (a.progress + 1).min(t);
            if a.progress >= t {
                a.ready = true;
            }
        }
    }

    pub fn try_pickup_at(&mut self, cx: usize, cy: usize) -> Option<String> {
        if let Some(idx) = self.collectibles.iter().position(|c| c.x == cx && c.y == cy) {
            let c = self.collectibles.remove(idx);
            if let Some(a) = self.active.as_mut() {
                if matches!(a.kind, QuestKind::Collect5 | QuestKind::Collect10)
                    && a.resource == Some(c.kind)
                {
                    a.progress = (a.progress + 1).min(a.target);
                    if a.progress >= a.target {
                        a.ready = true;
                    }
                    return Some(format!(
                        "Picked up {} ({}/{}).",
                        c.kind.label(),
                        a.progress,
                        a.target
                    ));
                }
            }
            return Some(format!("Picked up {}.", c.kind.label()));
        }
        if self.lost_item == Some((cx, cy)) {
            self.lost_item = None;
            if let Some(a) = self.active.as_mut() {
                if a.kind == QuestKind::FindItem {
                    a.progress = 1;
                    a.ready = true;
                    return Some("You found the lost item!".into());
                }
            }
            return Some("You found a lost item.".into());
        }
        None
    }

    pub fn tick_explore(&mut self, map: &GameMap) {
        let Some(a) = self.active.as_mut() else { return };
        if a.kind != QuestKind::Explore || a.ready {
            return;
        }
        let total = map.explored.len();
        let done = map.explored.iter().filter(|&&e| e).count();
        a.progress = done as i32;
        a.target = total as i32;
        if done >= total && total > 0 {
            a.ready = true;
        }
    }

    pub fn tick_escort(&mut self, map: &GameMap, px: f32, py: f32, dt: f32, vision: f32) {
        let Some(esc) = self.escort.as_mut() else { return };
        let (pcx, pcy) = (
            (px / CELL_W).floor() as usize,
            (py / CELL_H).floor() as usize,
        );
        let (ecx, ecy) = (
            (esc.x / CELL_W).floor() as usize,
            (esc.y / CELL_H).floor() as usize,
        );
        let dist = crate::map::cell_dist(pcx, pcy, ecx, ecy);
        if dist <= vision {
            esc.found = true;
        }
        if esc.found && dist <= vision {
            // Follow player when in sight
            let dx = px - esc.x;
            let dy = py - esc.y;
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            if len > CELL_W * 1.2 {
                let spd = 70.0;
                let (nx, ny) = map.try_move_actor(esc.x, esc.y, dx / len * spd * dt, dy / len * spd * dt);
                esc.x = nx;
                esc.y = ny;
            }
        }
        // Ready when escort near giver and player near giver
        if let Some(a) = self.active.as_mut() {
            if a.kind == QuestKind::Escort && esc.found {
                let (egx, egy) = (
                    (esc.x / CELL_W).floor() as isize,
                    (esc.y / CELL_H).floor() as isize,
                );
                let near_g = (egx - a.giver_x as isize).abs() <= 2 && (egy - a.giver_y as isize).abs() <= 2;
                let player_near = (pcx as isize - a.giver_x as isize).abs() <= 2
                    && (pcy as isize - a.giver_y as isize).abs() <= 2;
                if near_g && player_near {
                    a.ready = true;
                    a.progress = 1;
                }
            }
        }
    }

    pub fn try_turn_in(&mut self, giver_idx: usize, map_level: i32) -> Result<(String, i32), String> {
        let g = self.givers.get(giver_idx).ok_or("No one here.")?.clone();
        let Some(a) = self.active.clone() else {
            return Err("No active quest.".into());
        };
        if a.giver_id != g.id {
            return Err("This is not the quest giver you accepted from.".into());
        }
        if !a.ready {
            return Err(format!(
                "Quest incomplete: {} ({}/{}).",
                a.kind.title(a.resource),
                a.progress,
                a.target
            ));
        }
        let xp = Self::reward_xp(map_level, a.kind);
        self.active = None;
        self.collectibles.clear();
        self.lost_item = None;
        self.escort = None;
        // Reroll offer for this giver
        if let Some(gg) = self.givers.get_mut(giver_idx) {
            gg.offer = QuestKind::random();
        }
        Ok((format!("Quest complete! +{xp} XP."), xp))
    }

    pub fn status_line(&self) -> Option<String> {
        let a = self.active.as_ref()?;
        Some(format!(
            "Quest: {} ({}/{}){}",
            a.kind.title(a.resource),
            a.progress,
            a.target,
            if a.ready { " — READY [E]" } else { "" }
        ))
    }
}

fn near_safe(map: &GameMap, ox: usize, oy: usize) -> (usize, usize) {
    for r in 0..12 {
        for dy in -(r as i32)..=(r as i32) {
            for dx in -(r as i32)..=(r as i32) {
                let x = ox as i32 + dx;
                let y = oy as i32 + dy;
                if x < 2 || y < 2 || x >= MAP_COLS as i32 - 2 || y >= MAP_ROWS as i32 - 2 {
                    continue;
                }
                let ux = x as usize;
                let uy = y as usize;
                if map.get(ux, uy).is_safe() && map.can_stand(ux as isize, uy as isize) {
                    return (ux, uy);
                }
            }
        }
    }
    (ox.min(MAP_COLS - 2), oy.min(MAP_ROWS - 2))
}

fn random_wild_cell(map: &GameMap) -> Option<(usize, usize)> {
    for _ in 0..500 {
        let x = fastrand::usize(3..MAP_COLS.saturating_sub(3));
        let y = fastrand::usize(3..MAP_ROWS.saturating_sub(3));
        if map.can_stand_monster(x as isize, y as isize) {
            return Some((x, y));
        }
    }
    None
}

pub fn draw_quest_entities(
    qw: &QuestWorld,
    origin_x: f32,
    origin_y: f32,
    visible: &[bool],
) {
    for g in &qw.givers {
        let i = GameMap::idx(g.x, g.y);
        if !visible.get(i).copied().unwrap_or(false) {
            continue;
        }
        let px = origin_x + g.x as f32 * CELL_W;
        let py = origin_y + g.y as f32 * CELL_H - CELL_H;
        draw_rectangle(px, py, CELL_W, CELL_H * 2.0, Color::from_rgba(40, 50, 20, 200));
        draw_text("&", px, py + CELL_H - 3.0, 16.0, Color::from_rgba(255, 230, 100, 255));
        draw_text("Q", px, py + CELL_H * 2.0 - 3.0, 14.0, Color::from_rgba(255, 230, 100, 255));
    }
    for c in &qw.collectibles {
        let i = GameMap::idx(c.x, c.y);
        if !visible.get(i).copied().unwrap_or(false) {
            continue;
        }
        let px = origin_x + c.x as f32 * CELL_W;
        let py = origin_y + c.y as f32 * CELL_H;
        draw_text(
            &c.kind.glyph().to_string(),
            px,
            py + CELL_H - 2.0,
            14.0,
            Color::from_rgba(120, 255, 140, 255),
        );
    }
    if let Some((x, y)) = qw.lost_item {
        let i = GameMap::idx(x, y);
        if visible.get(i).copied().unwrap_or(false) {
            let px = origin_x + x as f32 * CELL_W;
            let py = origin_y + y as f32 * CELL_H;
            draw_text("?", px, py + CELL_H - 2.0, 16.0, Color::from_rgba(255, 200, 80, 255));
        }
    }
    if let Some(esc) = &qw.escort {
        let ecx = (esc.x / CELL_W).floor() as usize;
        let ecy = (esc.y / CELL_H).floor() as usize;
        let i = GameMap::idx(ecx, ecy.min(MAP_ROWS - 1));
        if visible.get(i).copied().unwrap_or(false) {
            let px = origin_x + (esc.x / CELL_W).floor() * CELL_W;
            let py = origin_y + (esc.y / CELL_H).floor() * CELL_H - CELL_H;
            draw_rectangle(px, py, CELL_W, CELL_H * 2.0, Color::from_rgba(20, 40, 60, 200));
            draw_text("@", px, py + CELL_H - 3.0, 16.0, Color::from_rgba(180, 220, 255, 255));
            draw_text("e", px, py + CELL_H * 2.0 - 3.0, 16.0, Color::from_rgba(180, 220, 255, 255));
        }
    }
}
