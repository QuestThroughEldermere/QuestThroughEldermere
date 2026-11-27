use crate::constants::{CELL_H, CELL_W, MAP_COLS, MAP_ROWS};
use macroquad::prelude::*;

/// Deterministic mix of world seed + map coordinates (never shared across maps).
pub fn map_seed(world_seed: u64, wx: i32, wy: i32) -> u64 {
    let mut s = world_seed
        ^ (wx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (wy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    s = s.wrapping_mul(0xD6E8_FEB8_66D0_FBC7);
    s ^ (s >> 32)
}

/// Zone difficulty from distance to origin (1..100).
pub fn zone_level_at(wx: i32, wy: i32) -> i32 {
    (1 + wx.unsigned_abs() as i32 + wy.unsigned_abs() as i32).clamp(1, 100)
}

/// Tiny deterministic RNG local to one map generate (does not touch global fastrand).
struct MapRng {
    state: u64,
}

impl MapRng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed | 1, // avoid zero state
        }
    }

    fn next_u64(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn gen_usize(&mut self, lo: usize, hi: usize) -> usize {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_u64() as usize % (hi - lo))
    }

    fn chance(&mut self, percent: u32) -> bool {
        (self.next_u64() % 100) < percent as u64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Open,
    Rock,
    Vegetation,
    Desert,
    Water,
    ExitN,
    ExitS,
    ExitE,
    ExitW,
    // Settlements
    HutFloor,
    HutWall,
    VillageFloor,
    TownFloor,
    Shop,
    Well,
    Farm,
    FirePit,
}

impl Terrain {
    pub fn walkable(self) -> bool {
        matches!(
            self,
            Terrain::Open
                | Terrain::ExitN
                | Terrain::ExitS
                | Terrain::ExitE
                | Terrain::ExitW
                | Terrain::HutFloor
                | Terrain::VillageFloor
                | Terrain::TownFloor
                | Terrain::Shop
                | Terrain::Well
                | Terrain::Farm
                | Terrain::FirePit
        )
    }

    pub fn blocks_vision(self) -> bool {
        matches!(self, Terrain::Rock | Terrain::Vegetation | Terrain::Desert | Terrain::HutWall)
    }

    pub fn is_safe(self) -> bool {
        matches!(
            self,
            Terrain::HutFloor
                | Terrain::HutWall
                | Terrain::VillageFloor
                | Terrain::TownFloor
                | Terrain::Shop
                | Terrain::Well
                | Terrain::Farm
                | Terrain::FirePit
        )
    }

    pub fn provides_light(self) -> bool {
        matches!(self, Terrain::FirePit)
    }

    pub fn glyph(self) -> char {
        match self {
            Terrain::Open => '.',
            Terrain::Rock => '#',
            Terrain::Vegetation => '*',
            Terrain::Desert => '~',
            Terrain::Water => '=',
            Terrain::ExitN => '^',
            Terrain::ExitS => 'v',
            Terrain::ExitE => '>',
            Terrain::ExitW => '<',
            Terrain::HutFloor => '+',
            Terrain::HutWall => 'H',
            Terrain::VillageFloor => ',',
            Terrain::TownFloor => ':',
            Terrain::Shop => '$',
            Terrain::Well => 'o',
            Terrain::Farm => '%',
            Terrain::FirePit => '!',
        }
    }

    pub fn color(self) -> Color {
        match self {
            Terrain::Open => Color::from_rgba(18, 22, 30, 255),
            Terrain::Rock => Color::from_rgba(90, 92, 105, 255),
            Terrain::Vegetation => Color::from_rgba(28, 90, 42, 255),
            Terrain::Desert => Color::from_rgba(120, 100, 48, 255),
            Terrain::Water => Color::from_rgba(28, 55, 130, 255),
            Terrain::ExitN | Terrain::ExitS | Terrain::ExitE | Terrain::ExitW => {
                Color::from_rgba(200, 180, 40, 255)
            }
            Terrain::HutFloor => Color::from_rgba(70, 50, 30, 255),
            Terrain::HutWall => Color::from_rgba(110, 80, 50, 255),
            Terrain::VillageFloor => Color::from_rgba(40, 70, 35, 255),
            Terrain::TownFloor => Color::from_rgba(80, 80, 85, 255),
            Terrain::Shop => Color::from_rgba(140, 110, 40, 255),
            Terrain::Well => Color::from_rgba(60, 90, 140, 255),
            Terrain::Farm => Color::from_rgba(90, 120, 40, 255),
            Terrain::FirePit => Color::from_rgba(180, 80, 20, 255),
        }
    }

    pub fn glyph_color(self) -> Color {
        match self {
            Terrain::Open => Color::from_rgba(170, 175, 185, 255),
            Terrain::Rock => Color::from_rgba(210, 210, 220, 255),
            Terrain::Vegetation => Color::from_rgba(120, 230, 130, 255),
            Terrain::Desert => Color::from_rgba(230, 210, 120, 255),
            Terrain::Water => Color::from_rgba(140, 190, 255, 255),
            Terrain::ExitN | Terrain::ExitS | Terrain::ExitE | Terrain::ExitW => {
                Color::from_rgba(255, 230, 80, 255)
            }
            Terrain::HutFloor => Color::from_rgba(220, 180, 120, 255),
            Terrain::HutWall => Color::from_rgba(240, 200, 140, 255),
            Terrain::VillageFloor => Color::from_rgba(160, 220, 140, 255),
            Terrain::TownFloor => Color::from_rgba(200, 200, 210, 255),
            Terrain::Shop => Color::from_rgba(255, 220, 100, 255),
            Terrain::Well => Color::from_rgba(160, 200, 255, 255),
            Terrain::Farm => Color::from_rgba(200, 240, 100, 255),
            Terrain::FirePit => Color::from_rgba(255, 160, 60, 255),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettlementKind {
    Hut,
    Village,
    Town,
}

#[derive(Clone)]
pub struct GameMap {
    pub cells: Vec<Terrain>,
    pub zone_level: i32,
    pub name: String,
    pub settlement: SettlementKind,
    pub explored: Vec<bool>,
    pub hut_rest: (usize, usize),
    /// World grid coordinates for this map (unique identity with world_seed).
    pub wx: i32,
    pub wy: i32,
    pub gen_seed: u64,
}

impl GameMap {
    pub fn idx(x: usize, y: usize) -> usize {
        y * MAP_COLS + x
    }

    pub fn get(&self, x: usize, y: usize) -> Terrain {
        if x >= MAP_COLS || y >= MAP_ROWS {
            return Terrain::Rock;
        }
        self.cells[Self::idx(x, y)]
    }

    pub fn set(&mut self, x: usize, y: usize, t: Terrain) {
        if x < MAP_COLS && y < MAP_ROWS {
            self.cells[Self::idx(x, y)] = t;
        }
    }

    pub fn settlement_for_level(level: i32) -> SettlementKind {
        if level > 0 && level % 20 == 0 {
            SettlementKind::Town
        } else if level > 0 && level % 5 == 0 {
            SettlementKind::Village
        } else {
            SettlementKind::Hut
        }
    }

    /// Fresh independent generate from world seed + coords. Never clones another map's grid.
    pub fn generate(world_seed: u64, wx: i32, wy: i32) -> Self {
        let level = zone_level_at(wx, wy);
        Self::generate_with_level(world_seed, wx, wy, level)
    }

    /// Demo/helper: force a zone level while still seeding layout from coords.
    pub fn generate_with_level(world_seed: u64, wx: i32, wy: i32, level: i32) -> Self {
        let level = level.clamp(1, 100);
        let gen_seed = map_seed(world_seed, wx, wy);
        let mut rng = MapRng::new(gen_seed);
        let settlement = Self::settlement_for_level(level);
        let name = match settlement {
            SettlementKind::Hut => format!("Wilds L{level} ({wx},{wy})"),
            SettlementKind::Village => format!("Village L{level} ({wx},{wy})"),
            SettlementKind::Town => format!("Town L{level} ({wx},{wy})"),
        };
        let cells = vec![Terrain::Open; MAP_COLS * MAP_ROWS];
        let mut m = Self {
            cells,
            zone_level: level,
            name,
            settlement,
            explored: vec![false; MAP_COLS * MAP_ROWS],
            hut_rest: (16, 40),
            wx,
            wy,
            gen_seed,
        };
        m.carve_borders_and_exits();
        m.scatter_nature_seeded(&mut rng);
        // Settlement origin varies per map seed (kept clear of borders).
        match settlement {
            SettlementKind::Hut => {
                let ox = m.rng_settle_x(&mut rng, 9, 20);
                let oy = m.rng_settle_y(&mut rng, 7, 18);
                m.place_hut(ox, oy);
            }
            SettlementKind::Village => {
                let ox = m.rng_settle_x(&mut rng, 28, 24);
                let oy = m.rng_settle_y(&mut rng, 16, 20);
                m.place_village(ox, oy);
            }
            SettlementKind::Town => {
                let ox = m.rng_settle_x(&mut rng, 40, 22);
                let oy = m.rng_settle_y(&mut rng, 22, 18);
                m.place_town(ox, oy);
            }
        }
        m
    }

    fn rng_settle_x(&self, rng: &mut MapRng, width: usize, margin: usize) -> usize {
        let lo = margin.max(4);
        let hi = MAP_COLS.saturating_sub(width + margin).max(lo + 1);
        rng.gen_usize(lo, hi)
    }

    fn rng_settle_y(&self, rng: &mut MapRng, height: usize, margin: usize) -> usize {
        let lo = margin.max(4);
        let hi = MAP_ROWS.saturating_sub(height + margin).max(lo + 1);
        rng.gen_usize(lo, hi)
    }

    /// Back-compat for demos: unique layout per level (seeded by level as wx).
    pub fn for_zone(level: i32) -> Self {
        const DEMO_WORLD: u64 = 0xE1DE_0E0E_0000_0013;
        Self::generate_with_level(DEMO_WORLD, level, 0, level)
    }

    pub fn starter() -> Self {
        Self::for_zone(1)
    }

    fn carve_borders_and_exits(&mut self) {
        for x in 0..MAP_COLS {
            self.set(x, 0, Terrain::Rock);
            self.set(x, MAP_ROWS - 1, Terrain::Rock);
        }
        for y in 0..MAP_ROWS {
            self.set(0, y, Terrain::Rock);
            self.set(MAP_COLS - 1, y, Terrain::Rock);
        }
        let mid_x = MAP_COLS / 2;
        let mid_y = MAP_ROWS / 2;
        self.set(mid_x, 0, Terrain::ExitN);
        self.set(mid_x, MAP_ROWS - 1, Terrain::ExitS);
        self.set(MAP_COLS - 1, mid_y, Terrain::ExitE);
        self.set(0, mid_y, Terrain::ExitW);
        self.set(mid_x, 1, Terrain::Open);
        self.set(mid_x, MAP_ROWS - 2, Terrain::Open);
        self.set(MAP_COLS - 2, mid_y, Terrain::Open);
        self.set(1, mid_y, Terrain::Open);
    }

    /// Seeded nature scatter — each (world_seed, wx, wy) yields a distinct layout.
    fn scatter_nature_seeded(&mut self, rng: &mut MapRng) {
        let rock_blobs = 4 + rng.gen_usize(0, 5);
        for _ in 0..rock_blobs {
            let ox = rng.gen_usize(6, MAP_COLS.saturating_sub(12));
            let oy = rng.gen_usize(6, MAP_ROWS.saturating_sub(10));
            let bw = 4 + rng.gen_usize(0, 6);
            let bh = 3 + rng.gen_usize(0, 5);
            for dy in 0..bh {
                for dx in 0..bw {
                    let x = ox + dx;
                    let y = oy + dy;
                    if x > 3 && y > 3 && x < MAP_COLS - 3 && y < MAP_ROWS - 3 {
                        self.set(x, y, Terrain::Rock);
                    }
                }
            }
        }

        let veg_blobs = 3 + rng.gen_usize(0, 4);
        for _ in 0..veg_blobs {
            let ox = rng.gen_usize(5, MAP_COLS.saturating_sub(14));
            let oy = rng.gen_usize(5, MAP_ROWS.saturating_sub(12));
            let bw = 5 + rng.gen_usize(0, 8);
            let bh = 4 + rng.gen_usize(0, 6);
            let skip = 2 + rng.gen_usize(0, 3);
            for dy in 0..bh {
                for dx in 0..bw {
                    if (dx + dy) % skip == 0 {
                        continue;
                    }
                    let x = ox + dx;
                    let y = oy + dy;
                    if x < MAP_COLS - 2 && y < MAP_ROWS - 2 {
                        let t = self.get(x, y);
                        if matches!(t, Terrain::Open) {
                            self.set(x, y, Terrain::Vegetation);
                        }
                    }
                }
            }
        }

        let desert_n = rng.gen_usize(0, 3);
        for _ in 0..desert_n {
            let ox = rng.gen_usize(8, MAP_COLS.saturating_sub(24));
            let oy = rng.gen_usize(8, MAP_ROWS.saturating_sub(18));
            let bw = 8 + rng.gen_usize(0, 14);
            let bh = 5 + rng.gen_usize(0, 10);
            for y in oy..oy.saturating_add(bh).min(MAP_ROWS - 2) {
                for x in ox..ox.saturating_add(bw).min(MAP_COLS - 2) {
                    if !matches!(self.get(x, y), Terrain::Rock) {
                        self.set(x, y, Terrain::Desert);
                    }
                }
            }
        }

        let water_n = rng.gen_usize(0, 3);
        for _ in 0..water_n {
            let ox = rng.gen_usize(8, MAP_COLS.saturating_sub(22));
            let oy = rng.gen_usize(8, MAP_ROWS.saturating_sub(16));
            let bw = 6 + rng.gen_usize(0, 12);
            let bh = 4 + rng.gen_usize(0, 8);
            for y in oy..oy.saturating_add(bh).min(MAP_ROWS - 2) {
                for x in ox..ox.saturating_add(bw).min(MAP_COLS - 2) {
                    if rng.chance(85) {
                        self.set(x, y, Terrain::Water);
                    }
                }
            }
        }

        // A few scattered lone rocks for extra fingerprinting.
        let singles = 20 + rng.gen_usize(0, 40);
        for _ in 0..singles {
            let x = rng.gen_usize(4, MAP_COLS - 4);
            let y = rng.gen_usize(4, MAP_ROWS - 4);
            if matches!(self.get(x, y), Terrain::Open) {
                self.set(x, y, if rng.chance(50) {
                    Terrain::Rock
                } else {
                    Terrain::Vegetation
                });
            }
        }

        // Keep exit approaches open so travel stays possible.
        let mid_x = MAP_COLS / 2;
        let mid_y = MAP_ROWS / 2;
        for y in 1..6 {
            self.set(mid_x, y, Terrain::Open);
            self.set(mid_x, MAP_ROWS - 1 - y, Terrain::Open);
        }
        for x in 1..6 {
            self.set(x, mid_y, Terrain::Open);
            self.set(MAP_COLS - 1 - x, mid_y, Terrain::Open);
        }
    }

    fn place_hut(&mut self, ox: usize, oy: usize) {
        for dy in 0..7 {
            for dx in 0..9 {
                let wall = dy == 0 || dy == 6 || dx == 0 || dx == 8;
                self.set(ox + dx, oy + dy, if wall { Terrain::HutWall } else { Terrain::HutFloor });
            }
        }
        // Door
        self.set(ox + 4, oy + 6, Terrain::HutFloor);
        self.set(ox + 3, oy + 3, Terrain::FirePit);
        self.hut_rest = (ox + 4, oy + 3);
        // Clear approach
        for y in oy + 7..oy + 10 {
            if y < MAP_ROWS - 1 {
                self.set(ox + 4, y, Terrain::Open);
            }
        }
    }

    fn place_village(&mut self, ox: usize, oy: usize) {
        for dy in 0..16 {
            for dx in 0..28 {
                self.set(ox + dx, oy + dy, Terrain::VillageFloor);
            }
        }
        // Central hut
        self.place_hut(ox + 10, oy + 5);
        // Shops / well / farms
        self.set(ox + 3, oy + 3, Terrain::Shop);
        self.set(ox + 5, oy + 3, Terrain::Shop);
        self.set(ox + 7, oy + 3, Terrain::Shop);
        self.set(ox + 20, oy + 8, Terrain::Well);
        for dx in 0..6 {
            self.set(ox + 2 + dx, oy + 13, Terrain::Farm);
        }
        self.set(ox + 14, oy + 2, Terrain::FirePit);
    }

    fn place_town(&mut self, ox: usize, oy: usize) {
        for dy in 0..22 {
            for dx in 0..40 {
                self.set(ox + dx, oy + dy, Terrain::TownFloor);
            }
        }
        self.place_hut(ox + 16, oy + 8);
        for (sx, sy) in [(2, 2), (5, 2), (8, 2), (11, 2), (2, 5), (5, 5), (30, 2), (33, 2)] {
            self.set(ox + sx, oy + sy, Terrain::Shop);
        }
        self.set(ox + 20, oy + 4, Terrain::Well);
        self.set(ox + 18, oy + 4, Terrain::FirePit);
        for dx in 0..10 {
            self.set(ox + 2 + dx, oy + 18, Terrain::Farm);
        }
    }

    pub fn spawn_player_pos(&self) -> (f32, f32) {
        // Near hut but outside
        let (hx, hy) = self.hut_rest;
        ((hx as f32 + 6.0) * CELL_W, (hy as f32 + 4.0) * CELL_H)
    }

    /// Place player just inside the map after traveling from a given exit direction.
    /// `from_dx/from_dy` is the travel delta that was applied (e.g. east = 1,0 → enter from west).
    pub fn spawn_at_entry(&self, from_dx: i32, from_dy: i32) -> (f32, f32) {
        let mid_x = MAP_COLS / 2;
        let mid_y = MAP_ROWS / 2;
        let (cx, cy) = if from_dx > 0 {
            (3usize, mid_y) // came from west
        } else if from_dx < 0 {
            (MAP_COLS - 4, mid_y)
        } else if from_dy > 0 {
            (mid_x, 3usize) // came from north
        } else if from_dy < 0 {
            (mid_x, MAP_ROWS - 4)
        } else {
            return self.spawn_player_pos();
        };
        (cx as f32 * CELL_W, cy as f32 * CELL_H)
    }

    pub fn can_stand(&self, foot_x: isize, foot_y: isize) -> bool {
        if foot_x < 0 || foot_y < 1 {
            return false;
        }
        let fx = foot_x as usize;
        let fy = foot_y as usize;
        if fx >= MAP_COLS || fy >= MAP_ROWS {
            return false;
        }
        if !self.get(fx, fy).walkable() {
            return false;
        }
        let head = self.get(fx, fy - 1);
        // Allow 1x2 in settlements even if head cell is a hut wall glyph (doorframe).
        head.walkable() || (self.get(fx, fy).is_safe() && !matches!(head, Terrain::Rock | Terrain::Vegetation | Terrain::Desert))
    }

    /// Monsters may not stand on hut/village/town (or other safe settlement) tiles.
    pub fn can_stand_monster(&self, foot_x: isize, foot_y: isize) -> bool {
        if !self.can_stand(foot_x, foot_y) {
            return false;
        }
        let fx = foot_x as usize;
        let fy = foot_y as usize;
        if self.get(fx, fy).is_safe() {
            return false;
        }
        // Also refuse if the head cell is settlement-safe (doorframes / hut walls).
        if fy > 0 && self.get(fx, fy - 1).is_safe() {
            return false;
        }
        true
    }

    pub fn try_move_actor(&self, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
        self.try_move_filtered(x, y, dx, dy, false)
    }

    /// Monster movement — never steps onto settlement/safe tiles.
    pub fn try_move_monster(&self, x: f32, y: f32, dx: f32, dy: f32) -> (f32, f32) {
        self.try_move_filtered(x, y, dx, dy, true)
    }

    fn try_move_filtered(&self, x: f32, y: f32, dx: f32, dy: f32, monster: bool) -> (f32, f32) {
        let max_x = (MAP_COLS as f32 - 1.0) * CELL_W;
        let max_y = (MAP_ROWS as f32 - 1.0) * CELL_H;
        let try_pos = |px: f32, py: f32| -> Option<(f32, f32)> {
            let nx = px.clamp(CELL_W, max_x);
            let ny = py.clamp(CELL_H, max_y);
            let foot_x = (nx / CELL_W).floor() as isize;
            let foot_y = (ny / CELL_H).floor() as isize;
            let ok = if monster {
                self.can_stand_monster(foot_x, foot_y)
            } else {
                self.can_stand(foot_x, foot_y)
            };
            if ok {
                Some((nx, ny))
            } else {
                None
            }
        };
        if let Some(p) = try_pos(x + dx, y + dy) {
            return p;
        }
        if let Some(p) = try_pos(x + dx, y) {
            return p;
        }
        if let Some(p) = try_pos(x, y + dy) {
            return p;
        }
        (x, y)
    }

    /// If a monster is somehow on a settlement tile, shove it to the nearest wild foot cell.
    pub fn eject_monster_from_settlement(&self, x: f32, y: f32) -> (f32, f32) {
        let fx = (x / CELL_W).floor() as isize;
        let fy = (y / CELL_H).floor() as isize;
        if self.can_stand_monster(fx, fy) {
            return (x, y);
        }
        for r in 1isize..40 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let nx = fx + dx;
                    let ny = fy + dy;
                    if self.can_stand_monster(nx, ny) {
                        return (nx as f32 * CELL_W, ny as f32 * CELL_H);
                    }
                }
            }
        }
        (x, y)
    }

    pub fn mark_explored(&mut self, visible: &[bool]) {
        for i in 0..self.explored.len().min(visible.len()) {
            if visible[i] {
                self.explored[i] = true;
            }
        }
    }


    /// Random walkable foot cell outside settlements (not safe tiles).
    pub fn random_wild_spawn(&self) -> Option<(f32, f32)> {
        for _ in 0..400 {
            let fx = fastrand::usize(2..MAP_COLS.saturating_sub(2));
            let fy = fastrand::usize(2..MAP_ROWS.saturating_sub(2));
            if !self.can_stand_monster(fx as isize, fy as isize) {
                continue;
            }
            return Some((fx as f32 * CELL_W, fy as f32 * CELL_H));
        }
        None
    }

    pub fn near_light(&self, cx: usize, cy: usize, radius: i32) -> bool {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let x = cx as i32 + dx;
                let y = cy as i32 + dy;
                if x >= 0 && y >= 0 && (x as usize) < MAP_COLS && (y as usize) < MAP_ROWS {
                    if self.get(x as usize, y as usize).provides_light() {
                        return true;
                    }
                }
            }
        }
        false
    }
}

pub fn has_los(map: &GameMap, x0: usize, y0: usize, x1: usize, y1: usize) -> bool {
    let (mut x, mut y) = (x0 as i32, y0 as i32);
    let (x1, y1) = (x1 as i32, y1 as i32);
    let (x0s, y0s) = (x, y);
    let dx = (x1 - x).abs();
    let sx = if x < x1 { 1 } else { -1 };
    let dy = -(y1 - y).abs();
    let sy = if y < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        if !(x == x0s && y == y0s) && !(x == x1 && y == y1) {
            if x < 0 || y < 0 || x >= MAP_COLS as i32 || y >= MAP_ROWS as i32 {
                return false;
            }
            if map.get(x as usize, y as usize).blocks_vision() {
                return false;
            }
        }
        if x == x1 && y == y1 {
            return true;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

pub fn cell_dist(ax: usize, ay: usize, bx: usize, by: usize) -> f32 {
    let dx = ax as f32 - bx as f32;
    let dy = ay as f32 - by as f32;
    (dx * dx + dy * dy).sqrt()
}

/// Screen-space circular FOV (square cells → circle).
pub fn compute_visibility(map: &GameMap, ox: usize, oy: usize, range: f32) -> Vec<bool> {
    let mut vis = vec![false; MAP_COLS * MAP_ROWS];
    let r = range.ceil() as i32 + 1;
    for dy in -r..=r {
        for dx in -r..=r {
            let x = ox as i32 + dx;
            let y = oy as i32 + dy;
            if x < 0 || y < 0 || x >= MAP_COLS as i32 || y >= MAP_ROWS as i32 {
                continue;
            }
            // With CELL_W == CELL_H, Euclidean cell distance is circular on screen.
            let dist = ((dx * dx + dy * dy) as f32).sqrt();
            if dist > range {
                continue;
            }
            if has_los(map, ox, oy, x as usize, y as usize) {
                vis[GameMap::idx(x as usize, y as usize)] = true;
            }
        }
    }
    if ox < MAP_COLS && oy < MAP_ROWS {
        vis[GameMap::idx(ox, oy)] = true;
        if oy > 0 {
            vis[GameMap::idx(ox, oy - 1)] = true;
        }
    }
    vis
}

pub fn draw_map(map: &GameMap, visible: &[bool], origin_x: f32, origin_y: f32) {
    for y in 0..MAP_ROWS {
        for x in 0..MAP_COLS {
            let i = GameMap::idx(x, y);
            let vis = visible.get(i).copied().unwrap_or(false);
            let exp = map.explored.get(i).copied().unwrap_or(false);
            let t = map.get(x, y);
            let px = origin_x + x as f32 * CELL_W;
            let py = origin_y + y as f32 * CELL_H;
            if !vis && !exp {
                draw_rectangle(px, py, CELL_W, CELL_H, BLACK);
                continue;
            }
            let mut bg = t.color();
            let mut fg = t.glyph_color();
            if !vis && exp {
                // Memory fog: dim explored terrain; no actors drawn by caller.
                bg.r *= 0.35;
                bg.g *= 0.35;
                bg.b *= 0.45;
                fg.r *= 0.4;
                fg.g *= 0.4;
                fg.b *= 0.5;
                fg.a = 0.85;
            }
            draw_rectangle(px, py, CELL_W, CELL_H, bg);
            draw_text(&t.glyph().to_string(), px, py + CELL_H - 2.0, 12.0, fg);
        }
    }
}