use crate::armour::ArmourItem;
use crate::attrs::{move_speed_px, xp_to_next, Attr, ATTRS};
use crate::audio;
use crate::character::{Actor, CreateFocus, CreationState, Race, Sex};
use crate::combat::{
    apply_damage, can_auto_attack, kill_xp, ready_to_attack, reset_cooldown, tick_cooldown,
    try_attack,
};
use crate::constants::*;
use crate::inventory::{Backpack, ItemKind};
use crate::loot;
use crate::helpdocs::{self, DocPage};
use crate::magic::{self, CastContext, MagicWorld};
use crate::timeofday;
use crate::map::{cell_dist, compute_visibility, draw_map, has_los, GameMap};
use crate::quests::{self, QuestWorld};
use crate::save::{self, SaveGame};
use crate::shop::{self, ShopKey, ShopLedger};
use crate::skills::{cost_to_buy_level, ALL_SKILLS};
use crate::spells::{can_acquire, spell_by_id, spells_in_bracket};
use crate::weapons::{find_weapon, DamageType};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Create,
    Play,
    Backpack,
    Journal,
    Menu,
    Docs,
    LevelUp,
    Dead,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TradePane {
    Bag,
    Shop,
}

pub struct Game {
    pub screen: Screen,
    pub create: CreationState,
    pub player: Option<Actor>,
    pub backpack: Backpack,
    pub map: GameMap,
    pub monsters: Vec<Actor>,
    pub log: Vec<String>,
    pub flash_timer: f32,
    pub flash_color: Color,
    pub save_slot_focus: usize,
    pub menu_msg: String,
    pub skill_cursor: usize,
    pub attr_cursor: usize,
    pub bp_cursor: usize,
    /// When Some, after N play frames capture PNG and quit.
    pub demo_screenshot_path: Option<String>,
    pub demo_frames_left: i32,
    pub demo_reveal_all: bool,
    pub demo_freeze_combat: bool,
    pub shop_day: u64,
    /// Seconds until next timed wild spawn (+1/min, cap 10). Advanced by wall clock while on Play.
    pub spawn_timer: f32,
    /// Last wall-clock sample for spawn timer (None while paused / not on Play).
    pub spawn_clock: Option<Instant>,
    pub menu_audio_focus: usize,
    pub saw_aggro: bool,
    pub music_rotate_timer: f32,
    pub magic: MagicWorld,
    pub docs_pages: Vec<DocPage>,
    pub docs_topic: usize,
    pub docs_scroll: usize,
    /// None = topic list; Some = reading that topic index.
    pub docs_reading: Option<usize>,
    /// Where to return when leaving Docs.
    pub docs_return: Screen,
    /// Per-run world seed; each map (wx,wy) generates independently from this.
    pub world_seed: u64,
    pub map_x: i32,
    pub map_y: i32,
    /// Generate-once cache — never clone grids between distinct coords.
    pub map_cache: HashMap<(i32, i32), GameMap>,
    /// Level-up screen: false = attributes panel, true = skills panel (Tab toggles).
    pub level_up_skills: bool,
    pub quests: QuestWorld,
    /// Pass 16: adjacent B opens bag + shop; T trades.
    pub trade_mode: bool,
    pub trade_pane: TradePane,
    pub shop_cursor: usize,
    pub shop_partner: Option<(ShopKey, String)>,
    pub shops: ShopLedger,
    pub journal_cursor: usize,
}

impl Game {
    pub fn new() -> Self {
        Self {
            screen: Screen::Title,
            create: CreationState::new(),
            player: None,
            backpack: Backpack::starter(),
            map: GameMap::starter(),
            monsters: vec![],
            log: vec!["Welcome to Quest Through Eldermere.".into()],
            flash_timer: 0.0,
            flash_color: WHITE,
            save_slot_focus: 0,
            menu_msg: String::new(),
            skill_cursor: 0,
            attr_cursor: 0,
            bp_cursor: 0,
            demo_screenshot_path: None,
            demo_frames_left: 0,
            demo_reveal_all: false,
            demo_freeze_combat: false,
            shop_day: timeofday::game_day_id(),
            spawn_timer: 60.0,
            spawn_clock: None,
            menu_audio_focus: 0,
            saw_aggro: false,
            music_rotate_timer: audio::MUSIC_ROTATE_SECS,
            magic: MagicWorld::default(),
            docs_pages: helpdocs::load_all_pages(),
            docs_topic: 0,
            docs_scroll: 0,
            docs_reading: None,
            docs_return: Screen::Title,
            world_seed: fastrand::u64(..),
            map_x: 0,
            map_y: 0,
            map_cache: HashMap::new(),
            level_up_skills: false,
            quests: QuestWorld::default(),
            trade_mode: false,
            trade_pane: TradePane::Bag,
            shop_cursor: 0,
            shop_partner: None,
            shops: ShopLedger::default(),
            journal_cursor: 0,
        }
    }


    fn apply_letterbox_camera(&self) {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        let scale = (sw / LOGICAL_W).min(sh / LOGICAL_H);
        let w = LOGICAL_W * scale;
        let h = LOGICAL_H * scale;
        let x = (sw - w) * 0.5;
        let y = (sh - h) * 0.5;
        set_camera(&Camera2D {
            zoom: vec2(2.0 / LOGICAL_W * (w / sw), 2.0 / LOGICAL_H * (h / sh)),
            target: vec2(LOGICAL_W * 0.5, LOGICAL_H * 0.5),
            offset: vec2((x + w * 0.5 - sw * 0.5) / (sw * 0.5), -((y + h * 0.5 - sh * 0.5) / (sh * 0.5))),
            rotation: 0.0,
            render_target: None,
            viewport: None,
        });
    }

    fn push_log(&mut self, s: impl Into<String>) {
        self.log.push(s.into());
        if self.log.len() > 8 {
            self.log.remove(0);
        }
    }

    fn start_play(&mut self, mut player: Actor) {
        self.world_seed = fastrand::u64(..);
        self.map_cache.clear();
        self.map_x = 0;
        self.map_y = 0;
        self.ensure_map_and_neighbors(0, 0);
        self.map = self
            .map_cache
            .get(&(0, 0))
            .cloned()
            .unwrap_or_else(|| GameMap::generate(self.world_seed, 0, 0));
        let (x, y) = self.map.spawn_player_pos();
        player.x = x;
        player.y = y;
        self.monsters.clear();
        self.reset_spawn_timer();
        self.seed_wild_monsters(5);
        self.quests = QuestWorld::default();
        self.quests.place_givers(&self.map);
        self.shops.clear();
        self.backpack = Backpack::starter();
        self.player = Some(player);
        self.screen = Screen::Play;
        audio::ensure_music("overworld");
        self.push_log("You enter the wilds. Hut is safe (R rest, T torch).");
        self.push_log("Quest NPCs (&Q): press E to talk / accept / turn in.");
        self.push_log(format!(
            "Map (0,0) seed {:016x} — exits lead to fresh maps.",
            self.map.gen_seed
        ));
    }

    fn reset_spawn_timer(&mut self) {
        self.spawn_timer = 60.0;
        self.spawn_clock = None;
    }

    /// Generate map (wx,wy) once into cache from its own seed — never clone another map's cells.
    fn ensure_map(&mut self, wx: i32, wy: i32) {
        if self.map_cache.contains_key(&(wx, wy)) {
            return;
        }
        let m = GameMap::generate(self.world_seed, wx, wy);
        self.map_cache.insert((wx, wy), m);
    }

    /// When entering/starting map N, also ensure distinct adjacent neighbors exist.
    fn ensure_map_and_neighbors(&mut self, wx: i32, wy: i32) {
        self.ensure_map(wx, wy);
        for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            self.ensure_map(wx + dx, wy + dy);
        }
    }

    fn stash_current_map(&mut self) {
        self.map_cache.insert((self.map_x, self.map_y), self.map.clone());
    }

    fn enter_world_map(&mut self, wx: i32, wy: i32, from_dx: i32, from_dy: i32) {
        self.stash_current_map();
        self.ensure_map_and_neighbors(wx, wy);
        self.map_x = wx;
        self.map_y = wy;
        self.map = self
            .map_cache
            .get(&(wx, wy))
            .cloned()
            .unwrap_or_else(|| GameMap::generate(self.world_seed, wx, wy));
        self.magic = MagicWorld::default();
        if let Some(p) = self.player.as_mut() {
            let (x, y) = self.map.spawn_at_entry(from_dx, from_dy);
            p.x = x;
            p.y = y;
        }
        self.monsters.clear();
        self.reset_spawn_timer();
        self.saw_aggro = false;
        self.seed_wild_monsters(5);
        // Keep active quest across maps; refresh local givers. Map-bound props only on quest map.
        let keep = self.quests.active.clone();
        self.quests.clear_map_props();
        self.quests.active = keep;
        self.quests.place_givers(&self.map);
        self.shops.clear();
        self.trade_mode = false;
        self.shop_partner = None;
        if let Some(a) = self.quests.active.clone() {
            if a.map_x == wx && a.map_y == wy {
                // Re-seed map props if returning to the quest's map without them
                if matches!(
                    a.kind,
                    crate::quests::QuestKind::Collect5
                        | crate::quests::QuestKind::Collect10
                        | crate::quests::QuestKind::FindItem
                        | crate::quests::QuestKind::Escort
                ) && self.quests.collectibles.is_empty()
                    && self.quests.lost_item.is_none()
                    && self.quests.escort.is_none()
                    && !a.ready
                {
                    // Soft: progress kept; remaining pickups not re-scattered (player must finish elsewhere or abandon).
                }
            }
        }
    }



    pub fn enter_demo_world(&mut self, screenshot_path: Option<String>) {
        self.enter_demo(if screenshot_path.as_ref().map(|s| s.contains("backpack")).unwrap_or(false) { "backpack" } else { "play" }, screenshot_path);
    }

    pub fn enter_demo(&mut self, mode: &str, screenshot_path: Option<String>) {
        use crate::attrs::AttrBlock;
        use crate::skills::SkillSet;
        let attrs = AttrBlock {
            strength: 12,
            dexterity: 8,
            speed: 10,
            brains: 6,
            magic: 6,
            perception: 16,
        };
        let mut skills = SkillSet::default();
        skills.set_level(crate::skills::SkillId::Melee, 2);
        let mut player = Actor::new_player(
            "DemoHero".into(),
            Race::Human,
            Sex::Other,
            3,
            attrs,
            skills,
            5,
        );
        let zone = if mode == "village" { 5 } else if mode == "town" { 20 } else { 1 };
        self.map = GameMap::for_zone(zone);
        let (sx, sy) = self.map.spawn_player_pos();
        player.x = sx;
        player.y = sy;
        self.demo_freeze_combat = false;
        self.demo_reveal_all = false;
        if mode == "fog" {
            player.equipped_left = None; // show memory without light boost
            player.x = 35.0 * CELL_W;
            player.y = 45.0 * CELL_H;
            player.attrs.perception = 8;
            let mut goblin = Actor::new_monster("Glade Raider", 1, 0.0, 0.0);
            goblin.x = 70.0 * CELL_W;
            goblin.y = 45.0 * CELL_H;
            self.monsters = vec![goblin];
            for x in 30..85 {
                for y in 40..52 {
                    if x < MAP_COLS && y < MAP_ROWS {
                        self.map.explored[GameMap::idx(x, y)] = true;
                    }
                }
            }
            self.demo_freeze_combat = true;
            self.log = vec![
                "Fog demo: explored memory visible; monster hidden out of sight.".into(),
                "Only current FOV shows living threats.".into(),
            ];
        } else if mode == "backpack" {
            self.backpack = Backpack::starter();
            player.equipped_right = Some("sword".into());
            player.equipped_left = Some("torch".into());
            if let Some(arm) = self.backpack.slots.iter().flatten().find_map(|s| s.armour.clone()) {
                player.equipped_armour = Some(arm);
            }
            self.monsters.clear();
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            self.bp_cursor = 0;
            self.log = vec!["Backpack GUI demo - yellow = equipped.".into()];
            self.player = Some(player);
            self.screen = Screen::Backpack;
            if let Some(path) = screenshot_path {
                self.demo_screenshot_path = Some(path);
                self.demo_frames_left = 14;
            }
            return;
        } else if mode == "docs" {
            self.docs_pages = helpdocs::load_all_pages();
            self.docs_topic = 0;
            self.docs_scroll = 0;
            self.docs_reading = None;
            self.docs_return = Screen::Title;
            self.player = None;
            self.screen = Screen::Docs;
            self.demo_freeze_combat = true;
            if let Some(path) = screenshot_path {
                self.demo_screenshot_path = Some(path);
                self.demo_frames_left = 18;
            }
            return;
        } else if mode == "xpbar" || mode == "sleep" {
            self.map = GameMap::for_zone(1);
            let mut hx = 10.0 * CELL_W;
            let mut hy = 10.0 * CELL_H;
            let mut found = false;
            for y in 0..MAP_ROWS {
                for x in 0..MAP_COLS {
                    if matches!(self.map.get(x, y), crate::map::Terrain::HutFloor) {
                        hx = x as f32 * CELL_W;
                        hy = y as f32 * CELL_H;
                        found = true;
                        break;
                    }
                }
                if found {
                    break;
                }
            }
            player.x = hx;
            player.y = hy;
            player.level = 3;
            player.xp = 7;
            player.recompute_hp_cap();
            player.hp = player.max_hp;
            player.recompute_mana_cap();
            player.mana = (player.max_mana * 2) / 3;
            self.monsters.clear();
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            if mode == "sleep" {
                let _ = timeofday::sleep_until_morning();
            }
            self.log = vec![
                "Pass 11: HP / MP / XP bars stacked.".into(),
                "Backspace in hut/village/town sleeps until morning.".into(),
                format!("Day part: {}", timeofday::day_part_label()),
            ];
            self.player = Some(player);
            self.screen = Screen::Play;
            if let Some(path) = screenshot_path {
                self.demo_screenshot_path = Some(path);
                self.demo_frames_left = 16;
            }
            return;
        } else if mode == "spells" {
            player.attrs.magic = 18;
            player.level = 10;
            player.recompute_mana_cap();
            player.mana = player.max_mana;
            player.known_spells = vec![1, 3, 4, 6, 9, 11, 12]; // sense, fire, frost, push, firebomb, lightning, shield
            player.selected_spell = 1; // Fire
            player.x = 40.0 * CELL_W;
            player.y = 40.0 * CELL_H;
            let mut goblin = Actor::new_monster("Glade Raider", 5, 0.0, 0.0);
            goblin.x = 44.0 * CELL_W;
            goblin.y = 40.0 * CELL_H;
            goblin.apply_burn(8.0, 18.0);
            goblin.anim_alt_on = true;
            let mut iced = Actor::new_monster("Bog Imp", 5, 0.0, 0.0);
            iced.x = 48.0 * CELL_W;
            iced.y = 42.0 * CELL_H;
            iced.apply_freeze(10.0);
            iced.anim_alt_on = true;
            self.monsters = vec![goblin, iced];
            player.target = Some(0);
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            self.magic.zone_effects.push(magic::ZoneEffect {
                kind: magic::ZoneEffectKind::SenseMagic,
                timer: 30.0,
                caster_is_player: true,
            });
            self.flash_timer = 0.6;
            self.flash_color = Color::from_rgba(255, 80, 40, 160);
            self.log = vec![
                "Pass 10 spells demo: Fire burn + Frost freeze + Sense magic.".into(),
                "Mana A/B/D costs live; [/] cycle, M cast, K buy in shops.".into(),
            ];
            self.player = Some(player);
            self.screen = Screen::Play;
            if let Some(path) = screenshot_path {
                self.demo_screenshot_path = Some(path);
                self.demo_frames_left = 16;
            }
            return;
        } else if mode == "portraits" {
            self.monsters.clear();
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            self.create = CreationState::new();
            self.create.name = "DemoHero".into();
            self.create.race_idx = 0;
            self.create.sex_idx = 0;
            self.create.face_index = 0;
            self.create.focus = CreateFocus::Face;
            self.player = None;
            self.screen = Screen::Create;
            if let Some(path) = screenshot_path {
                self.demo_screenshot_path = Some(path);
                self.demo_frames_left = 14;
            }
            return;
        } else if mode == "menu" || mode == "menu-audio" {
            // continue into play setup then open menu below
        } else if mode == "spawns" {
            self.monsters.clear();
            for _ in 0..6 {
                if let Some((x, y)) = self.map.random_wild_spawn() {
                    let mut m = Actor::new_monster("Glade Raider", self.map.zone_level, x, y);
                    m.x = x;
                    m.y = y;
                    self.monsters.push(m);
                }
            }
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            self.log = vec![
                format!("{} wild monsters on map (cap 10; +1 / 1 min).", self.monsters.len()),
                "They wander until they spot you.".into(),
            ];
        } else if mode == "maps" {
            // Show a non-origin map so layout is clearly not a clone of starter wilds.
            self.world_seed = 0xE1DE_0013_A455_5EED;
            self.map_cache.clear();
            self.map_x = 1;
            self.map_y = 0;
            self.ensure_map_and_neighbors(1, 0);
            self.map = self
                .map_cache
                .get(&(1, 0))
                .cloned()
                .unwrap_or_else(|| GameMap::generate(self.world_seed, 1, 0));
            let (sx, sy) = self.map.spawn_player_pos();
            player.x = sx;
            player.y = sy;
            self.monsters.clear();
            self.seed_wild_monsters(5);
            self.reset_spawn_timer();
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            let origin = GameMap::generate(self.world_seed, 0, 0);
            let same_cells = origin.cells == self.map.cells;
            self.log = vec![
                format!(
                    "Pass 13 maps: ({},{}) seed {:016x} L{}",
                    self.map.wx, self.map.wy, self.map.gen_seed, self.map.zone_level
                ),
                format!(
                    "Neighbors pre-gen: {}. Clone of (0,0)? {}.",
                    self.map_cache.len(),
                    if same_cells { "YES (BUG)" } else { "no — fresh" }
                ),
                "5 on enter; +1/min wall-clock; max 10.".into(),
            ];
        } else if mode == "quests" || mode == "pass15" || mode == "hud" {
            self.map = GameMap::for_zone(1);
            let (sx, sy) = self.map.spawn_player_pos();
            player.x = sx;
            player.y = sy;
            self.monsters.clear();
            self.seed_wild_monsters(3);
            self.quests = QuestWorld::default();
            self.quests.place_givers(&self.map);
            // Accept a collect quest so props are visible
            if !self.quests.givers.is_empty() {
                let _ = self.quests.accept(0, &self.map, 0, 0);
            }
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            self.player = Some(player);
            self.screen = Screen::Play;
            self.log = vec![
                "Pass 15 HUD: left sheet + bars top-right outside map.".into(),
                "Quest NPC &Q — press E to talk. Collectibles on map.".into(),
                self.quests.status_line().unwrap_or_else(|| "No quest".into()),
            ];
            if let Some(path) = screenshot_path {
                self.demo_screenshot_path = Some(path);
                self.demo_frames_left = 16;
            }
            return;
        } else if mode == "journal" || mode == "trade" || mode == "pass16" {
            // Village zone so shop tiles exist; stand next to &Q / $ for trade.
            self.map = GameMap::for_zone(5);
            self.quests = QuestWorld::default();
            self.quests.place_givers(&self.map);
            if let Some(g) = self.quests.givers.first() {
                player.x = (g.x as f32 + 1.0) * CELL_W;
                player.y = (g.y as f32) * CELL_H;
            } else {
                let (sx, sy) = self.map.spawn_player_pos();
                player.x = sx;
                player.y = sy;
            }
            player.gold = 200;
            self.monsters.clear();
            if !self.quests.givers.is_empty() {
                let _ = self.quests.accept(0, &self.map, self.map.wx, self.map.wy);
            }
            // Nudge progress so journal shows a non-zero fraction
            if let Some(a) = self.quests.active.as_mut() {
                a.progress = (a.target / 2).max(1).min(a.target.saturating_sub(1));
            }
            self.backpack = Backpack::starter();
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            self.player = Some(player);
            self.log = vec![
                "Pass 16: J = journal (level + progress; Delete abandons).".into(),
                "Adjacent NPC/shop: B = bag + shop; Tab panes; T trades.".into(),
                self.quests.status_line().unwrap_or_else(|| "No quest".into()),
            ];
            if mode == "journal" {
                self.journal_cursor = 0;
                self.screen = Screen::Journal;
            } else {
                // Default pass16 / trade → dual-pane trade UI
                self.bp_cursor = 0;
                self.shop_cursor = 0;
                self.open_backpack();
            }
            if let Some(path) = screenshot_path {
                self.demo_screenshot_path = Some(path);
                self.demo_frames_left = 18;
            }
            return;
        } else if mode == "levelup" || mode == "pass14" {
            // Skills panel visible (Tab toggles attrs ↔ skills). Also prove Map level HUD via brief play fallback.
            self.map = GameMap::for_zone(1);
            let (hx, hy) = self.map.hut_rest;
            player.x = (hx as f32 + 2.0) * CELL_W;
            player.y = (hy as f32 + 2.0) * CELL_H;
            player.unspent_attr = 2;
            player.unspent_skill = 3;
            player.level = 2;
            player.xp = 4;
            player.recompute_hp_cap();
            player.hp = player.max_hp;
            player.recompute_mana_cap();
            self.monsters.clear();
            self.seed_wild_monsters(5);
            // Nudge any spawn that somehow landed safe
            for m in self.monsters.iter_mut() {
                let (ex, ey) = self.map.eject_monster_from_settlement(m.x, m.y);
                m.x = ex;
                m.y = ey;
            }
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            self.level_up_skills = true; // show skills panel (the Tab target)
            self.player = Some(player);
            self.screen = Screen::LevelUp;
            self.log = vec![
                "Pass 14: Tab opens skills panel (was silent buy).".into(),
                "Monsters blocked from hut/village/town tiles.".into(),
                format!("Map level HUD: {} (top-right in play).", self.map.zone_level),
            ];
            if let Some(path) = screenshot_path {
                self.demo_screenshot_path = Some(path);
                self.demo_frames_left = 16;
            }
            return;
        } else if mode == "village" || mode == "town" {
            player.x = (self.map.hut_rest.0 as f32) * CELL_W;
            player.y = (self.map.hut_rest.1 as f32 + 3.0) * CELL_H;
            self.monsters.clear();
            self.demo_reveal_all = true;
            self.demo_freeze_combat = true;
            self.log = vec![
                format!("Settlement demo zone {}.", zone),
                "Safe hut/shops/well/farms. Press R to rest.".into(),
            ];
        } else {
            let mut goblin = Actor::new_monster("Glade Raider", zone, 0.0, 0.0);
            goblin.x = player.x + 8.0 * CELL_W;
            goblin.y = player.y;
            self.monsters = vec![goblin];
            self.demo_reveal_all = screenshot_path.is_some();
            self.demo_freeze_combat = screenshot_path.is_some();
            self.log = vec!["Demo play.".into(), "Cyan @Y = player | Red @O = Raider.".into()];
        }
        self.backpack = Backpack::starter();
        self.player = Some(player);
        if mode == "menu" || mode == "menu-audio" {
            self.screen = Screen::Menu;
            self.menu_audio_focus = 0;
            self.menu_msg = "Audio settings demo".into();
            audio::ensure_music("menu");
        } else {
            self.screen = Screen::Play;
            audio::ensure_music("overworld");
        }
        if let Some(path) = screenshot_path {
            self.demo_screenshot_path = Some(path);
            self.demo_frames_left = 12;
        }
    }

    pub async fn frame(&mut self) {
        let dt = get_frame_time().min(0.05);
        clear_background(BLACK);
        self.apply_letterbox_camera();
        draw_rectangle(0.0, 0.0, LOGICAL_W, LOGICAL_H, Color::from_rgba(12, 12, 18, 255));

        if self.flash_timer > 0.0 {
            self.flash_timer -= dt;
        }

        match self.screen {
            Screen::Title => {
                self.spawn_clock = None;
                self.ui_title();
            }
            Screen::Create => {
                self.spawn_clock = None;
                self.ui_create();
            }
            Screen::Play => self.tick_play(dt),
            Screen::Backpack => {
                self.spawn_clock = None;
                self.ui_backpack();
            }
            Screen::Journal => {
                self.spawn_clock = None;
                self.ui_journal();
            }
            Screen::Menu => {
                self.spawn_clock = None;
                self.ui_menu();
            }
            Screen::Docs => {
                self.spawn_clock = None;
                self.ui_docs();
            }
            Screen::LevelUp => {
                self.spawn_clock = None;
                self.ui_level_up();
            }
            Screen::Dead => {
                self.spawn_clock = None;
                self.ui_dead();
            }
        }

        if self.flash_timer > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                LOGICAL_W,
                LOGICAL_H,
                Color {
                    r: self.flash_color.r,
                    g: self.flash_color.g,
                    b: self.flash_color.b,
                    a: 0.35 * (self.flash_timer / 1.0).min(1.0),
                },
            );
        }

        // Pass 14: no bottom-left title overlay (title stays on the title screen only).

        // Demo screenshot capture after play has rendered a few frames.
        if matches!(
            self.screen,
            Screen::Play
                | Screen::Backpack
                | Screen::Journal
                | Screen::Create
                | Screen::Menu
                | Screen::LevelUp
                | Screen::Docs
        ) {
            if let Some(path) = self.demo_screenshot_path.clone() {
                if self.demo_frames_left > 0 {
                    self.demo_frames_left -= 1;
                }
                if self.demo_frames_left == 0 {
                    set_default_camera();
                    let img = get_screen_data();
                    img.export_png(&path);
                    println!("DEMO_SCREENSHOT_SAVED={}", path);
                    std::process::exit(0);
                }
            }
        }
    }

    fn ui_title(&mut self) {
        draw_text(GAME_TITLE, 560.0, 320.0, 64.0, Color::from_rgba(220, 200, 120, 255));
        draw_text("ASCII fantasy - vertical slice", 700.0, 380.0, 28.0, LIGHTGRAY);
        draw_text("[Enter] New character    [L] Load slot 1    [D] Documentation", 560.0, 480.0, 28.0, WHITE);
        draw_text("WASD move  |  Space attack  |  [/] spells  |  M cast  |  Ctrl+S save", 560.0, 540.0, 22.0, GRAY);

        if is_key_pressed(KeyCode::Enter) {
            self.create = CreationState::new();
            self.create.apply_race_skills();
            self.screen = Screen::Create;
        }
        if is_key_pressed(KeyCode::L) {
            match save::load_from_slot(0) {
                Ok(sg) => self.apply_save(sg),
                Err(e) => self.menu_msg = e,
            }
        }
        if is_key_pressed(KeyCode::D) {
            self.open_docs(Screen::Title);
        }
        if !self.menu_msg.is_empty() {
            draw_text(&self.menu_msg, 700.0, 600.0, 22.0, RED);
        }
    }

    fn apply_save(&mut self, sg: SaveGame) {
        self.world_seed = if sg.world_seed != 0 {
            sg.world_seed
        } else {
            fastrand::u64(..)
        };
        self.map_cache.clear();
        self.map_x = sg.map_x;
        self.map_y = sg.map_y;
        self.ensure_map_and_neighbors(self.map_x, self.map_y);
        let mut map = self
            .map_cache
            .get(&(self.map_x, self.map_y))
            .cloned()
            .unwrap_or_else(|| GameMap::generate(self.world_seed, self.map_x, self.map_y));
        if !sg.explored.is_empty() && sg.explored.len() == map.explored.len() {
            map.explored = sg.explored;
        }
        if !sg.map_name.is_empty() {
            map.name = sg.map_name;
        }
        // Prefer saved zone_level when regenerating from older saves without coords.
        if sg.zone_level > 0 {
            map.zone_level = sg.zone_level;
        }
        self.map = map;
        self.map_cache
            .insert((self.map_x, self.map_y), self.map.clone());
        self.player = Some(sg.player);
        self.backpack = sg.backpack;
        self.monsters.clear();
        if sg.monster_alive {
            if let Some(m) = sg.monster {
                self.monsters.push(m);
            }
        }
        self.log = sg.log_tail;
        self.reset_spawn_timer();
        if self.alive_monster_count() < 5 {
            self.seed_wild_monsters(5 - self.alive_monster_count());
        }
        self.quests.clear_map_props();
        self.quests.place_givers(&self.map);
        self.screen = Screen::Play;
        self.push_log("Game loaded.");
    }

    fn ui_create(&mut self) {
        draw_text("Character Creation", 40.0, 40.0, 40.0, GOLD);
        draw_text(
            "40 attribute points across all six attributes (max 20). Humans +1. 10 skill points + free race starters.",
            40.0,
            70.0,
            20.0,
            LIGHTGRAY,
        );
        // Explicitly no "10 points among five attrs" copy.

        let race = self.create.race();
        draw_text(&format!("Name: {}_", self.create.name), 40.0, 120.0, 28.0, if self.create.focus == CreateFocus::Name { YELLOW } else { WHITE });
        draw_text(
            &format!("Race: {}  (^/^)  budget {}", race.label(), self.create.attr_budget()),
            40.0,
            160.0,
            26.0,
            if self.create.focus == CreateFocus::Race { YELLOW } else { WHITE },
        );
        draw_text(
            &format!("Sex: {}  (^/^)", self.create.sex().label()),
            40.0,
            195.0,
            26.0,
            if self.create.focus == CreateFocus::Sex { YELLOW } else { WHITE },
        );
        draw_text(
            &format!("Face: {} / 8  ([ / ])", self.create.face_index + 1),
            40.0,
            230.0,
            26.0,
            if self.create.focus == CreateFocus::Face { YELLOW } else { WHITE },
        );

        // ASCII face ~200 | 200 panel
        self.draw_face(1400.0, 100.0, self.create.face_index, race, self.create.sex(), Some(self.create.name.as_str()));

        draw_text(
            &format!(
                "Attributes  remaining {}  (Tab focus  |  ^^ select  |  +/- spend)",
                self.create.attr_remaining()
            ),
            40.0,
            280.0,
            24.0,
            if self.create.focus == CreateFocus::Attrs { YELLOW } else { WHITE },
        );
        for (i, a) in ATTRS.iter().enumerate() {
            let y = 320.0 + i as f32 * 28.0;
            let mark = if self.create.focus == CreateFocus::Attrs && self.attr_cursor == i {
                ">"
            } else {
                " "
            };
            draw_text(
                &format!("{} {}: {}", mark, a.label(), self.create.attrs.get(*a)),
                60.0,
                y,
                24.0,
                WHITE,
            );
        }

        draw_text(
            &format!(
                "Skills  bank {}  (cost to buy level N = N | )  free starters do not spend bank",
                self.create.skill_bank
            ),
            40.0,
            520.0,
            22.0,
            if self.create.focus == CreateFocus::Skills { YELLOW } else { WHITE },
        );
        for (i, sk) in ALL_SKILLS.iter().take(8).enumerate() {
            let y = 550.0 + i as f32 * 22.0;
            let lvl = self.create.skills.level(*sk);
            let next_cost = cost_to_buy_level(lvl + 1);
            let free = race.starter_skills().contains(sk);
            let mark = if self.create.focus == CreateFocus::Skills && self.skill_cursor == i {
                ">"
            } else {
                " "
            };
            draw_text(
                &format!(
                    "{} {} L{}  next {}p{}",
                    mark,
                    sk.label(),
                    lvl,
                    next_cost,
                    if free && lvl >= 1 { " [race]" } else { "" }
                ),
                60.0,
                y,
                20.0,
                WHITE,
            );
        }

        draw_text(&self.create.message, 40.0, 760.0, 20.0, Color::from_rgba(180, 200, 255, 255));
        draw_text("[Enter] begin when attrs spent  |  [Esc] title  |  F1-F6 jump focus", 40.0, 800.0, 20.0, GRAY);

        self.handle_create_input();
    }

    fn draw_face(&self, x: f32, y: f32, idx: usize, race: Race, sex: Sex, name: Option<&str>) {
        crate::portraits::draw_portrait(x, y, race, sex, idx, name);
    }

    fn handle_create_input(&mut self) {
        // Focus jump
        if is_key_pressed(KeyCode::F1) {
            self.create.focus = CreateFocus::Name;
        }
        if is_key_pressed(KeyCode::F2) {
            self.create.focus = CreateFocus::Race;
        }
        if is_key_pressed(KeyCode::F3) {
            self.create.focus = CreateFocus::Sex;
        }
        if is_key_pressed(KeyCode::F4) {
            self.create.focus = CreateFocus::Face;
        }
        if is_key_pressed(KeyCode::F5) {
            self.create.focus = CreateFocus::Attrs;
        }
        if is_key_pressed(KeyCode::F6) {
            self.create.focus = CreateFocus::Skills;
        }
        if is_key_pressed(KeyCode::Tab) {
            self.create.focus = match self.create.focus {
                CreateFocus::Name => CreateFocus::Race,
                CreateFocus::Race => CreateFocus::Sex,
                CreateFocus::Sex => CreateFocus::Face,
                CreateFocus::Face => CreateFocus::Attrs,
                CreateFocus::Attrs => CreateFocus::Skills,
                CreateFocus::Skills => CreateFocus::Name,
            };
        }
        if is_key_pressed(KeyCode::Escape) {
            self.screen = Screen::Title;
            return;
        }

        match self.create.focus {
            CreateFocus::Name => {
                while let Some(c) = get_char_pressed() {
                    if c == '\u{8}' || c == '\u{7f}' {
                        self.create.name.pop();
                    } else if is_name_char(c) && self.create.name.len() < 24 {
                        self.create.name.push(c);
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    self.create.name.pop();
                }
            }
            CreateFocus::Race => {
                if is_key_pressed(KeyCode::Left) {
                    if self.create.race_idx == 0 {
                        self.create.race_idx = Race::all().len() - 1;
                    } else {
                        self.create.race_idx -= 1;
                    }
                    // Clamp spent if budget shrinks
                    while self.create.attr_remaining() < 0 {
                        // pull from Perception first
                        if self.create.attrs.perception > ATTR_FLOOR {
                            self.create.bump_attr(Attr::Perception, -1);
                        } else {
                            break;
                        }
                    }
                    self.create.apply_race_skills();
                }
                if is_key_pressed(KeyCode::Right) {
                    self.create.race_idx = (self.create.race_idx + 1) % Race::all().len();
                    self.create.apply_race_skills();
                }
            }
            CreateFocus::Sex => {
                if is_key_pressed(KeyCode::Left) {
                    if self.create.sex_idx == 0 {
                        self.create.sex_idx = Sex::all().len() - 1;
                    } else {
                        self.create.sex_idx -= 1;
                    }
                }
                if is_key_pressed(KeyCode::Right) {
                    self.create.sex_idx = (self.create.sex_idx + 1) % Sex::all().len();
                }
            }
            CreateFocus::Face => {
                if is_key_pressed(KeyCode::LeftBracket) || is_key_pressed(KeyCode::Left) {
                    self.create.face_index = (self.create.face_index + 7) % 8;
                }
                if is_key_pressed(KeyCode::RightBracket) || is_key_pressed(KeyCode::Right) {
                    self.create.face_index = (self.create.face_index + 1) % 8;
                }
            }
            CreateFocus::Attrs => {
                if is_key_pressed(KeyCode::Up) {
                    self.attr_cursor = (self.attr_cursor + ATTRS.len() - 1) % ATTRS.len();
                }
                if is_key_pressed(KeyCode::Down) {
                    self.attr_cursor = (self.attr_cursor + 1) % ATTRS.len();
                }
                let a = ATTRS[self.attr_cursor];
                if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
                    self.create.bump_attr(a, 1);
                }
                if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
                    self.create.bump_attr(a, -1);
                }
            }
            CreateFocus::Skills => {
                let n = 8.min(ALL_SKILLS.len());
                if is_key_pressed(KeyCode::Up) {
                    self.skill_cursor = (self.skill_cursor + n - 1) % n;
                }
                if is_key_pressed(KeyCode::Down) {
                    self.skill_cursor = (self.skill_cursor + 1) % n;
                }
                if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
                    let sk = ALL_SKILLS[self.skill_cursor];
                    let _ = self.create.skills.buy_next(sk, &mut self.create.skill_bank);
                }
            }
        }

        if is_key_pressed(KeyCode::Enter) {
            match self.create.finish() {
                Some(p) => self.start_play(p),
                None => {
                    self.create.message = if self.create.name.trim().is_empty() {
                        "Enter a name (letters, digits, space, hyphen).".into()
                    } else {
                        format!("Spend all attribute points ({} left).", self.create.attr_remaining())
                    };
                }
            }
        }
    }

    fn tick_play(&mut self, dt: f32) {
        // Input chords
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);

        if ctrl && is_key_pressed(KeyCode::S) {
            self.quick_save(0);
        }
        if ctrl && is_key_pressed(KeyCode::M) {
            audio::toggle_music();
            let s = audio::settings();
            self.push_log(if s.music_enabled {
                format!("Music ON ({:.0}%)", s.music_volume * 100.0)
            } else {
                "Music OFF".into()
            });
        }
        if ctrl && is_key_pressed(KeyCode::B) {
            audio::sfx_backpack();
            self.open_backpack();
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            audio::sfx_ui();
            audio::ensure_music("menu");
            self.screen = Screen::Menu;
            return;
        }
        if is_key_pressed(KeyCode::B) && !ctrl {
            audio::sfx_backpack();
            self.open_backpack();
            return;
        }
        if is_key_pressed(KeyCode::J) {
            audio::sfx_ui();
            self.journal_cursor = 0;
            self.screen = Screen::Journal;
            return;
        }

        // Movement WASD + diagonals W+A, W+D, S+A, S+D
        let mut mx = 0.0f32;
        let mut my = 0.0f32;
        let w = is_key_down(KeyCode::W);
        let a = is_key_down(KeyCode::A);
        let s = is_key_down(KeyCode::S);
        let d = is_key_down(KeyCode::D);
        if w {
            my -= 1.0;
        }
        if s {
            my += 1.0;
        }
        if a {
            mx -= 1.0;
        }
        if d {
            mx += 1.0;
        }
        if mx != 0.0 || my != 0.0 {
            let len = (mx * mx + my * my).sqrt();
            mx /= len;
            my /= len;
            if let Some(p) = self.player.as_mut() {
                if p.can_act() {
                    let spd = move_speed_px(p.effective_speed());
                    let (nx, ny) = self.map.try_move_actor(p.x, p.y, mx * spd * dt, my * spd * dt);
                    // Soft: magically locked cells block entry
                    let (cx, cy) = (
                        (nx / crate::constants::CELL_W).floor().max(0.0) as usize,
                        (ny / crate::constants::CELL_H).floor().max(0.0) as usize,
                    );
                    if self.magic.locked_cells.iter().any(|&(lx, ly)| lx == cx && ly == cy) {
                        // stay put
                    } else {
                        p.x = nx;
                        p.y = ny;
                    }
                }
            }
        }

        // Numpad quickslots 1-6 (6 = 6)
        for (i, key) in [
            KeyCode::Kp1,
            KeyCode::Kp2,
            KeyCode::Kp3,
            KeyCode::Kp4,
            KeyCode::Kp5,
            KeyCode::Kp6,
        ]
        .iter()
        .enumerate()
        {
            if is_key_pressed(*key) {
                self.use_quickslot(i);
            }
        }

        // Tab target cycle
        if is_key_pressed(KeyCode::Tab) {
            self.cycle_target();
        }

        // Spell cycle [ ]
        if let Some(p) = self.player.as_mut() {
            if !p.known_spells.is_empty() {
                if is_key_pressed(KeyCode::LeftBracket) {
                    p.selected_spell = (p.selected_spell + p.known_spells.len() - 1) % p.known_spells.len();
                }
                if is_key_pressed(KeyCode::RightBracket) {
                    p.selected_spell = (p.selected_spell + 1) % p.known_spells.len();
                }
            }
        }
        if is_key_pressed(KeyCode::M) && !ctrl {
            self.cast_selected();
        }
        if is_key_pressed(KeyCode::K) && !ctrl {
            self.try_buy_spell();
        }

        // Combat cooldowns
        if let Some(p) = self.player.as_mut() {
            tick_cooldown(p, dt);
            if p.shield_timer > 0.0 {
                p.shield_timer -= dt;
                if p.shield_timer <= 0.0 {
                    p.shield = 0;
                    p.shield_timer = 0.0;
                    // log after borrow
                }
            }
        }
        for m in self.monsters.iter_mut() {
            tick_cooldown(m, dt);
        }

        // HP / mana regeneration (player)
        if !self.demo_freeze_combat {
            if let Some(p) = self.player.as_mut() {
                p.tick_regen(dt);
            }
        }

        // Magic status + zone effects (pass 10)
        if !self.demo_freeze_combat {
            self.tick_magic(dt);
        }

        // Wild spawn timer: wall-clock minutes while on Play (not menu/backpack).
        // Frame-dt was capped at 50ms, so heavy ASCII frames made “1 min” take much longer.
        if !self.demo_freeze_combat && self.demo_screenshot_path.is_none() {
            let now = Instant::now();
            if let Some(last) = self.spawn_clock {
                let elapsed = now.duration_since(last).as_secs_f32().min(2.0);
                self.spawn_timer -= elapsed;
                while self.spawn_timer <= 0.0 {
                    self.spawn_timer += 60.0;
                    self.try_spawn_monster();
                }
            }
            self.spawn_clock = Some(now);

            self.music_rotate_timer -= dt;
            if self.music_rotate_timer <= 0.0 {
                self.music_rotate_timer = audio::MUSIC_ROTATE_SECS;
                audio::next_playlist_track();
            }
        } else {
            self.spawn_clock = None;
        }
        let demo_freeze = self.demo_freeze_combat || self.demo_screenshot_path.is_some();
        if !demo_freeze {
            // Space attack + auto-attack
            let space = is_key_pressed(KeyCode::Space) || is_key_down(KeyCode::Space);
            self.resolve_player_attack(space);

            // Monster AI: attack on sight within their vision
            self.monster_ai(dt);
        }

        // Zone exits — change map and playlist track
        static mut EXIT_COOL: f32 = 0.0;
        unsafe {
            EXIT_COOL = (EXIT_COOL - dt).max(0.0);
            if EXIT_COOL <= 0.0 {
                if let Some(p) = &self.player {
                    let (cx, cy) = p.foot_cell();
                    if matches!(
                        self.map.get(cx, cy),
                        crate::map::Terrain::ExitN
                            | crate::map::Terrain::ExitS
                            | crate::map::Terrain::ExitE
                            | crate::map::Terrain::ExitW
                    ) {
                        self.travel_exit();
                        EXIT_COOL = 1.5;
                    }
                }
            }
        }

        if is_key_pressed(KeyCode::R) {
            self.try_rest();
        }
        if is_key_pressed(KeyCode::Backspace) {
            self.try_sleep_until_morning();
        }
        if is_key_pressed(KeyCode::T) {
            self.toggle_left_light();
        }
        if is_key_pressed(KeyCode::E) {
            self.try_quest_talk();
        }

        // Quest world ticks (pickup / explore / escort follow)
        if !demo_freeze {
            let quest_tick = self.player.as_ref().map(|p| {
                let (cx, cy) = p.foot_cell();
                let armour_vm = p.equipped_armour.as_ref().map(|a| a.vision_mult()).unwrap_or(1.0);
                let near_fire = self.map.near_light(cx, cy, 2);
                let has_light = p.left_holds_light() || near_fire;
                let vision = timeofday::vision_range_cells(p.attrs.perception, p.race, has_light, armour_vm);
                (cx, cy, p.x, p.y, vision)
            });
            if let Some((cx, cy, px, py, vision)) = quest_tick {
                if let Some(msg) = self.quests.try_pickup_at(cx, cy) {
                    self.push_log(msg);
                }
                self.quests.tick_explore(&self.map);
                self.quests.tick_escort(&self.map, px, py, dt, vision);
            }
        }

        self.draw_play();

        if let Some(p) = &self.player {
            if !p.alive {
                audio::sfx_death();
                self.screen = Screen::Dead;
            } else if p.unspent_attr > 0 || p.unspent_skill > 0 {
                // optional: don't force level-up screen every frame; open with L
            }
        }
        if is_key_pressed(KeyCode::U) {
            if let Some(p) = &self.player {
                if p.unspent_attr > 0 || p.unspent_skill > 0 {
                    self.level_up_skills = false;
                    self.screen = Screen::LevelUp;
                }
            }
        }
    }

    fn use_quickslot(&mut self, idx: usize) {
        if idx >= self.backpack.slots.len() {
            return;
        }
        if let Some(Some(item)) = self.backpack.slots.get(idx) {
            if item.kind == crate::inventory::ItemKind::Weapon {
                if let Some(p) = self.player.as_mut() {
                    p.equipped_right = Some(item.id.clone());
                    let name = item.name.clone();
                    self.push_log(format!("Equipped {}.", name));
                }
            } else {
                self.push_log(format!("Quickslot {}: {} (stub).", idx + 1, item.name));
            }
        } else {
            self.push_log(format!("Quickslot {} empty.", idx + 1));
        }
    }

    fn cycle_target(&mut self) {
        let Some(p) = self.player.clone() else { return };
        let (px, py) = p.foot_cell();
        let range = p.vision_range();
        let mut candidates: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                if !m.alive {
                    return false;
                }
                let (mx, my) = m.foot_cell();
                cell_dist(px, py, mx, my) <= range && has_los(&self.map, px, py, mx, my)
            })
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            if let Some(p) = self.player.as_mut() {
                p.target = None;
            }
            self.push_log("No targets in vision.");
            return;
        }
        candidates.sort();
        let cur = self.player.as_ref().and_then(|p| p.target);
        let next = match cur {
            Some(c) => candidates.iter().copied().find(|i| *i > c).unwrap_or(candidates[0]),
            None => candidates[0],
        };
        if let Some(p) = self.player.as_mut() {
            p.target = Some(next);
        }
        let name = self.monsters[next].name.clone();
        self.push_log(format!("Target: {}", name));
    }

    fn resolve_player_attack(&mut self, want: bool) {
        let Some(p) = self.player.as_ref() else { return };
        if !ready_to_attack(p) {
            return;
        }
        let tid = p.target.or_else(|| {
            // Auto-pick nearest attackable
            let (px, py) = p.foot_cell();
            self.monsters
                .iter()
                .enumerate()
                .filter(|(_, m)| m.alive && can_auto_attack(p, m, &self.map))
                .min_by(|(_, a), (_, b)| {
                    let da = cell_dist(px, py, a.foot_cell().0, a.foot_cell().1);
                    let db = cell_dist(px, py, b.foot_cell().0, b.foot_cell().1);
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i)
        });
        let Some(ti) = tid else {
            if want && is_key_pressed(KeyCode::Space) {
                self.push_log("No target in range.");
            }
            return;
        };
        if ti >= self.monsters.len() || !self.monsters[ti].alive {
            return;
        }
        let engaged = can_auto_attack(p, &self.monsters[ti], &self.map);
        if !(want || engaged) {
            return;
        }
        if !engaged && want {
            self.push_log("Out of range / not attackable.");
            return;
        }

        let weapon_level = self
            .player
            .as_ref()
            .and_then(|p| p.equipped_right.as_ref())
            .and_then(|id| {
                self.backpack
                    .slots
                    .iter()
                    .flatten()
                    .find(|s| &s.id == id)
                    .map(|s| s.map_level)
            })
            .unwrap_or(ZONE_LEVEL);

        // Split borrows via indices
        let result = {
            let player = self.player.as_ref().unwrap();
            let monster = &self.monsters[ti];
            let wspec = self.backpack.slots.iter().flatten().find(|s| {
                player.equipped_right.as_ref().map(|id| &s.id == id).unwrap_or(false)
            }).and_then(|s| s.weapon.as_ref()).and_then(|w| w.special.as_ref());
            let dtype = player.equipped_right.as_ref().and_then(|id| find_weapon(id)).map(|d| d.damage_type).unwrap_or(DamageType::A);
            let darm = None; // monsters typically unarmoured in slice
            try_attack(player, monster, &self.map, weapon_level, wspec, darm, dtype)
        };
        reset_cooldown(self.player.as_mut().unwrap());
        if result.hit {
            apply_damage(&mut self.monsters[ti], result.damage);
            audio::sfx_hit();
            self.push_log(result.log);
            if !self.monsters[ti].alive {
                let ml = self.monsters[ti].level;
                let xp = kill_xp(ml);
                self.push_log(format!("{} slain! +{} XP", self.monsters[ti].name, xp));
                self.quests.on_monster_killed();
                let drops = loot::roll_monster_drops(&self.monsters[ti].name, self.map.zone_level);
                if let Some(pl) = self.player.as_mut() { pl.gold += drops.gold; }
                for it in drops.items { let _ = self.backpack.add(it); }
                for line in drops.log { self.push_log(line); }
                let mut leveled_to = None;
                if let Some(p) = self.player.as_mut() {
                    p.xp += xp;
                    let gained = p.apply_level_ups();
                    if gained > 0 {
                        audio::sfx_level();
                        leveled_to = Some(p.level);
                    }
                }
                if let Some(lvl) = leveled_to {
                    self.push_log(format!("Level up! Now level {}. Press U to spend points.", lvl));
                }
            }
        } else {
            audio::sfx_miss();
            self.push_log(result.log);
        }
        if let Some(p) = self.player.as_mut() {
            p.target = Some(ti);
        }
    }

    fn open_backpack(&mut self) {
        self.trade_mode = false;
        self.shop_partner = None;
        self.trade_pane = TradePane::Bag;
        self.shop_cursor = 0;
        if let Some((key, name)) = self.find_trade_partner() {
            let zl = self.map.zone_level;
            self.shops.ensure(key.clone(), zl, &name);
            self.shop_partner = Some((key, name));
            self.trade_mode = true;
            self.push_log("Trade open — Tab panes, T to trade.");
        }
        self.screen = Screen::Backpack;
    }

    /// Adjacent to a quest NPC or standing on/near a Shop tile.
    fn find_trade_partner(&self) -> Option<(ShopKey, String)> {
        let Some(p) = self.player.as_ref() else { return None };
        let (cx, cy) = p.foot_cell();
        if let Some(gi) = self.quests.nearest_giver(cx, cy, 1) {
            let g = &self.quests.givers[gi];
            return Some((ShopKey { x: g.x, y: g.y }, g.name.clone()));
        }
        // Shop tile underfoot or adjacent
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let x = cx as i32 + dx;
                let y = cy as i32 + dy;
                if x < 0 || y < 0 {
                    continue;
                }
                let ux = x as usize;
                let uy = y as usize;
                if ux >= MAP_COLS || uy >= MAP_ROWS {
                    continue;
                }
                if matches!(self.map.get(ux, uy), crate::map::Terrain::Shop) {
                    return Some((ShopKey { x: ux, y: uy }, "Shop".into()));
                }
            }
        }
        None
    }

    fn try_quest_talk(&mut self) {
        let Some(p) = self.player.as_ref() else { return };
        let (cx, cy) = p.foot_cell();
        let Some(gi) = self.quests.nearest_giver(cx, cy, 2) else {
            self.push_log("No quest NPC nearby. Stand next to &Q and press E.");
            return;
        };
        // Turn-in if this is the active giver and ready
        if let Some(a) = self.quests.active.clone() {
            if self.quests.givers.get(gi).map(|g| g.id) == Some(a.giver_id) {
                if a.ready {
                    match self.quests.try_turn_in(gi, self.map.zone_level) {
                        Ok((msg, xp)) => {
                            self.push_log(msg);
                            let mut leveled = None;
                            if let Some(pl) = self.player.as_mut() {
                                pl.xp += xp;
                                let g = pl.apply_level_ups();
                                if g > 0 {
                                    audio::sfx_level();
                                    leveled = Some(pl.level);
                                }
                            }
                            if let Some(lvl) = leveled {
                                self.push_log(format!("Level up! Now {lvl}. Press U."));
                            }
                        }
                        Err(e) => self.push_log(e),
                    }
                    return;
                }
                // Same giver, not ready: offer abandon
                if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
                    let msg = self.quests.abandon();
                    self.push_log(msg);
                    return;
                }
                self.push_log(format!(
                    "{}: Keep going — {} ({}/{}). Shift+E abandons.",
                    self.quests.givers[gi].name,
                    a.kind.title(a.resource),
                    a.progress,
                    a.target
                ));
                return;
            }
        }
        // Accept new offer
        match self.quests.accept(gi, &self.map, self.map_x, self.map_y) {
            Ok(msg) => self.push_log(msg),
            Err(e) => self.push_log(e),
        }
    }

    fn alive_monster_count(&self) -> usize {
        self.monsters.iter().filter(|m| m.alive).count()
    }


    fn travel_exit(&mut self) {
        let Some(p) = self.player.as_ref() else { return };
        let (cx, cy) = p.foot_cell();
        let (dx, dy) = match self.map.get(cx, cy) {
            crate::map::Terrain::ExitN => (0, -1),
            crate::map::Terrain::ExitS => (0, 1),
            crate::map::Terrain::ExitE => (1, 0),
            crate::map::Terrain::ExitW => (-1, 0),
            _ => return,
        };
        let nx = self.map_x + dx;
        let ny = self.map_y + dy;
        self.enter_world_map(nx, ny, dx, dy);
        audio::next_playlist_track();
        self.music_rotate_timer = audio::MUSIC_ROTATE_SECS;
        let next = self.map.zone_level;
        let bracket = spells_in_bracket(next);
        let note = if bracket.is_empty() {
            " (spell bracket empty here)".to_string()
        } else {
            format!(" ({} spells findable/buyable)", bracket.len())
        };
        self.push_log(format!(
            "You travel to {} (L{}, seed {:016x}).{}",
            self.map.name, next, self.map.gen_seed, note
        ));
    }


    fn seed_wild_monsters(&mut self, count: usize) {
        for _ in 0..count {
            if self.alive_monster_count() >= 10 {
                break;
            }
            self.try_spawn_monster();
        }
    }

    fn try_spawn_monster(&mut self) {
        const MAX_MONSTERS: usize = 10;
        if self.alive_monster_count() >= MAX_MONSTERS {
            return;
        }
        let Some((x, y)) = self.map.random_wild_spawn() else {
            return;
        };
        let names = [
            "Glade Raider",
            "Wild Warg",
            "Bog Imp",
            "Ash Bandit",
            "Thornling",
            "Dust Gnoll",
        ];
        let name = names[fastrand::usize(0..names.len())];
        let mut m = Actor::new_monster(name, self.map.zone_level, x, y);
        m.x = x;
        m.y = y;
        // pick an initial wander heading
        let ang = fastrand::f32() * std::f32::consts::TAU;
        m.wander_dx = ang.cos();
        m.wander_dy = ang.sin();
        m.wander_timer = 1.5 + fastrand::f32() * 2.5;
        self.monsters.push(m);
        self.push_log(format!("A {name} stalks the wilds..."));
    }

    fn monster_ai(&mut self, dt: f32) {
        let Some(player_snap) = self.player.clone() else { return };
        if !player_snap.alive {
            return;
        }
        let (px, py) = player_snap.foot_cell();
        let ppos = (player_snap.x, player_snap.y);

        for i in 0..self.monsters.len() {
            if !self.monsters[i].alive {
                continue;
            }
            // Pass 14: never remain inside hut/village/town tiles.
            let (ex, ey) = self
                .map
                .eject_monster_from_settlement(self.monsters[i].x, self.monsters[i].y);
            self.monsters[i].x = ex;
            self.monsters[i].y = ey;
            if !self.monsters[i].can_act() {
                continue;
            }
            let (mx, my) = self.monsters[i].foot_cell();
            let vision = if self.magic.has_nightfall() {
                0.0
            } else {
                self.monsters[i].vision_range()
            };
            let sees = vision > 0.0
                && cell_dist(mx, my, px, py) <= vision
                && has_los(&self.map, mx, my, px, py);

            if sees {
                if !self.saw_aggro {
                    audio::sfx_aggro();
                    self.saw_aggro = true;
                    self.push_log("A monster spots you!");
                }
                // Chase / attack — pathing refuses settlement tiles.
                if !can_auto_attack(&self.monsters[i], &player_snap, &self.map) {
                    let spd = move_speed_px(self.monsters[i].effective_speed());
                    let dx = ppos.0 - self.monsters[i].x;
                    let dy = ppos.1 - self.monsters[i].y;
                    let len = (dx * dx + dy * dy).sqrt().max(0.001);
                    let (nx, ny) = self.map.try_move_monster(
                        self.monsters[i].x,
                        self.monsters[i].y,
                        dx / len * spd * dt,
                        dy / len * spd * dt,
                    );
                    self.monsters[i].x = nx;
                    self.monsters[i].y = ny;
                }
                if ready_to_attack(&self.monsters[i])
                    && can_auto_attack(&self.monsters[i], &player_snap, &self.map)
                {
                    let darm = player_snap.equipped_armour.as_ref();
                    let dtype = self.monsters[i]
                        .equipped_right
                        .as_ref()
                        .and_then(|id| find_weapon(id))
                        .map(|d| d.damage_type)
                        .unwrap_or(DamageType::A);
                    let result = try_attack(
                        &self.monsters[i],
                        &player_snap,
                        &self.map,
                        self.map.zone_level,
                        None,
                        darm,
                        dtype,
                    );
                    reset_cooldown(&mut self.monsters[i]);
                    if result.hit {
                        apply_damage(self.player.as_mut().unwrap(), result.damage);
                        audio::sfx_hit();
                        self.push_log(result.log);
                    } else {
                        self.push_log(result.log);
                    }
                }
            } else {
                // Wander randomly while no target
                self.monsters[i].wander_timer -= dt;
                if self.monsters[i].wander_timer <= 0.0 {
                    let ang = fastrand::f32() * std::f32::consts::TAU;
                    self.monsters[i].wander_dx = ang.cos();
                    self.monsters[i].wander_dy = ang.sin();
                    self.monsters[i].wander_timer = 1.2 + fastrand::f32() * 2.8;
                }
                let spd = move_speed_px(self.monsters[i].effective_speed()) * 0.55;
                let (nx, ny) = self.map.try_move_monster(
                    self.monsters[i].x,
                    self.monsters[i].y,
                    self.monsters[i].wander_dx * spd * dt,
                    self.monsters[i].wander_dy * spd * dt,
                );
                // If blocked, pick a new heading next tick sooner
                if (nx - self.monsters[i].x).abs() < 0.01 && (ny - self.monsters[i].y).abs() < 0.01 {
                    self.monsters[i].wander_timer = 0.0;
                }
                self.monsters[i].x = nx;
                self.monsters[i].y = ny;
            }
        }
        if !self.monsters.iter().any(|m| {
            if !m.alive {
                return false;
            }
            let (mx, my) = m.foot_cell();
            let vision = m.vision_range();
            cell_dist(mx, my, px, py) <= vision && has_los(&self.map, mx, my, px, py)
        }) {
            self.saw_aggro = false;
        }
    }

    fn cast_selected(&mut self) {
        let Some(p) = self.player.as_ref() else { return };
        if !p.can_act() {
            self.push_log("You cannot cast while frozen or spinning.");
            return;
        }
        if p.known_spells.is_empty() {
            self.push_log("No spells known.");
            return;
        }
        let sid = p.known_spells[p.selected_spell % p.known_spells.len()];
        let Some(spell) = spell_by_id(sid) else {
            self.push_log("Unknown spell.");
            return;
        };

        // Mana check + spend before skill check
        let mana_msg;
        {
            let Some(pl) = self.player.as_mut() else { return };
            match magic::try_spend_mana(pl, spell) {
                Ok(spent) => {
                    mana_msg = if spent > 0 {
                        format!(" (-{} mana)", spent)
                    } else {
                        String::new()
                    };
                }
                Err(e) => {
                    self.push_log(e);
                    return;
                }
            }
        }

        audio::sfx_spell();
        let ok = {
            let pl = self.player.as_ref().unwrap();
            crate::skills::skill_check(pl.attrs.magic, 0)
        };
        if !ok {
            self.push_log(format!("{} fizzles.{}", spell.name, mana_msg));
            audio::sfx_miss();
            return;
        }

        let result = {
            let player = self.player.as_mut().unwrap();
            let mut ctx = CastContext {
                map: &self.map,
                magic: &mut self.magic,
                player,
                monsters: &mut self.monsters,
                spell,
            };
            magic::resolve_cast(&mut ctx)
        };

        for line in result.log {
            self.push_log(line);
        }
        if !mana_msg.is_empty() {
            // already in fizzle; on success append once
        }
        if let Some((t, (r, g, b))) = result.flash {
            self.flash_timer = t;
            self.flash_color = Color::from_rgba(r, g, b, 180);
        }
        audio::sfx_hit();

        // Resolve kills from lightning/scattershot
        let mut leveled_to = None;
        for &ti in &result.kills {
            if ti >= self.monsters.len() || self.monsters[ti].alive {
                continue;
            }
            let xp = kill_xp(self.monsters[ti].level);
            let name = self.monsters[ti].name.clone();
            self.push_log(format!("{name} slain! +{xp} XP"));
            self.quests.on_monster_killed();
            let drops = loot::roll_monster_drops(&name, self.map.zone_level);
            // gold
            if drops.gold > 0 {
                if let Some(pl) = self.player.as_mut() {
                    pl.gold += drops.gold;
                }
            }
            for line in &drops.log {
                self.push_log(line.clone());
            }
            for item in drops.items {
                let _ = self.backpack.add(item);
            }
            // spell scroll chance (bracket-gated)
            self.maybe_drop_spell_scroll();
            if let Some(pl) = self.player.as_mut() {
                pl.xp += xp;
                let g = pl.apply_level_ups();
                if g > 0 {
                    audio::sfx_level();
                    leveled_to = Some(pl.level);
                }
            }
        }
        if let Some(lvl) = leveled_to {
            self.push_log(format!("Level up! Now {lvl}. Press U."));
        }
    }

    fn tick_magic(&mut self, dt: f32) {
        self.magic.tick(dt);

        // Player status
        if let Some(p) = self.player.as_mut() {
            let burn = p.tick_status(dt);
            if burn > 0 {
                apply_damage(p, burn);
            }
        }

        // Monster status + firestorm extra
        let fs = self.magic.firestorm_dps();
        let ice = self.magic.ice_age_active();
        let night = self.magic.has_nightfall();
        let mut death_logs = Vec::new();
        let player_pos = self.player.as_ref().map(|p| (p.x, p.y));

        for i in 0..self.monsters.len() {
            if !self.monsters[i].alive {
                continue;
            }
            if ice && self.monsters[i].frozen_timer < 0.05 {
                self.monsters[i].apply_freeze(0.2);
            }
            let burn = self.monsters[i].tick_status(dt);
            let mut total = burn;
            if fs > 0.0 {
                self.monsters[i].burn_acc += fs * dt;
                while self.monsters[i].burn_acc >= 1.0 {
                    self.monsters[i].burn_acc -= 1.0;
                    total += 1;
                }
            }
            if total > 0 {
                apply_damage(&mut self.monsters[i], total);
                if !self.monsters[i].alive {
                    death_logs.push((i, self.monsters[i].name.clone(), self.monsters[i].level));
                }
            }

            // Push motion
            let others: Vec<(f32, f32)> = self
                .monsters
                .iter()
                .enumerate()
                .filter(|(j, m)| *j != i && m.alive)
                .map(|(_, m)| (m.x, m.y))
                .chain(player_pos.into_iter())
                .collect();
            magic::tick_push(&self.map, &mut self.monsters[i], &others, dt, true);
            let (ex, ey) = self.map.eject_monster_from_settlement(self.monsters[i].x, self.monsters[i].y);
            self.monsters[i].x = ex;
            self.monsters[i].y = ey;
        }

        // Player push (rare)
        if let Some(p) = self.player.as_mut() {
            let others: Vec<(f32, f32)> = self
                .monsters
                .iter()
                .filter(|m| m.alive)
                .map(|m| (m.x, m.y))
                .collect();
            magic::tick_push(&self.map, p, &others, dt, false);
        }

        let _ = night; // vision handled in draw / AI

        for (i, name, level) in death_logs {
            let xp = kill_xp(level);
            self.push_log(format!("{name} burned out! +{xp} XP"));
            self.quests.on_monster_killed();
            let mut leveled = None;
            if let Some(pl) = self.player.as_mut() {
                pl.xp += xp;
                let g = pl.apply_level_ups();
                if g > 0 {
                    audio::sfx_level();
                    leveled = Some(pl.level);
                }
            }
            if let Some(lvl) = leveled {
                self.push_log(format!("Level up! Now {lvl}. Press U."));
            }
            let drops = loot::roll_monster_drops(&name, self.map.zone_level);
            if drops.gold > 0 {
                if let Some(pl) = self.player.as_mut() {
                    pl.gold += drops.gold;
                }
            }
            for line in drops.log {
                self.push_log(line);
            }
            for item in drops.items {
                let _ = self.backpack.add(item);
            }
            let _ = i;
            self.maybe_drop_spell_scroll();
        }
    }

    fn maybe_drop_spell_scroll(&mut self) {
        // 8% chance to find a bracket-appropriate scroll on kill
        if fastrand::u8(1..=100) > 8 {
            return;
        }
        let zl = self.map.zone_level;
        let pool = spells_in_bracket(zl);
        if pool.is_empty() {
            return;
        }
        let spell = pool[fastrand::usize(0..pool.len())];
        if !can_acquire(spell, zl) {
            return;
        }
        let Some(p) = self.player.as_mut() else { return };
        if p.known_spells.contains(&spell.id) {
            self.push_log(format!("Scroll of {} — already known.", spell.name));
            return;
        }
        p.known_spells.push(spell.id);
        self.push_log(format!("Learned spell: {}!", spell.name));
        audio::sfx_level();
    }

    /// Offer shop learn for bracket spells when standing on Shop tile (press L).
    fn try_buy_spell(&mut self) {
        let Some(p) = self.player.as_ref() else { return };
        let (cx, cy) = p.foot_cell();
        if !matches!(self.map.get(cx, cy), crate::map::Terrain::Shop) {
            self.push_log("Spell vendors are in shops ($).");
            return;
        }
        let zl = self.map.zone_level;
        let pool: Vec<_> = spells_in_bracket(zl)
            .into_iter()
            .filter(|s| can_acquire(s, zl))
            .collect();
        if pool.is_empty() {
            self.push_log("No spells for sale in this bracket (41–60 empty).");
            return;
        }
        let known = self.player.as_ref().unwrap().known_spells.clone();
        let available: Vec<_> = pool.into_iter().filter(|s| !known.contains(&s.id)).collect();
        if available.is_empty() {
            self.push_log("You already know every spell sold here.");
            return;
        }
        let spell = available[0];
        let price = 20 + spell.bracket_lo * 2;
        let Some(p) = self.player.as_mut() else { return };
        if p.gold < price {
            self.push_log(format!("Need {price} gold for {}.", spell.name));
            return;
        }
        p.gold -= price;
        p.known_spells.push(spell.id);
        self.push_log(format!("Bought {} for {price}g.", spell.name));
    }

    fn quick_save(&mut self, slot: usize) {
        let Some(player) = self.player.clone() else { return };
        self.stash_current_map();
        let monster = self.monsters.first().cloned();
        let sg = SaveGame {
            version: VERSION.to_string(),
            slot,
            player,
            backpack: self.backpack.clone(),
            map_name: self.map.name.clone(),
            zone_level: self.map.zone_level,
            monster_alive: monster.as_ref().map(|m| m.alive).unwrap_or(false),
            monster,
            log_tail: self.log.clone(),
            explored: self.map.explored.clone(),
            gold: self.player.as_ref().map(|p| p.gold).unwrap_or(0),
            world_seed: self.world_seed,
            map_x: self.map_x,
            map_y: self.map_y,
        };
        match save::save_to_slot(slot, &sg) {
            Ok(()) => self.push_log(format!("Saved to slot {} ({:?}).", slot + 1, save::slot_path(slot))),
            Err(e) => self.push_log(format!("Save failed: {}", e)),
        }
    }



    fn toggle_left_light(&mut self) {
        let holding = self.player.as_ref().map(|p| p.left_holds_light()).unwrap_or(false);
        if holding {
            if let Some(p) = self.player.as_mut() {
                p.equipped_left = None;
            }
            self.push_log("Left hand empty (light stowed).");
            return;
        }
        let has_torch = self.backpack.slots.iter().flatten().any(|s| s.kind == ItemKind::Light && s.id == "torch");
        let has_lamp = self.backpack.slots.iter().flatten().any(|s| s.kind == ItemKind::Light && s.id == "lamp");
        if has_torch {
            if let Some(p) = self.player.as_mut() {
                p.equipped_left = Some("torch".into());
            }
            self.push_log("Left hand: Torch.");
        } else if has_lamp {
            if let Some(p) = self.player.as_mut() {
                p.equipped_left = Some("lamp".into());
            }
            self.push_log("Left hand: Lamp.");
        } else {
            self.push_log("No torch/lamp in backpack.");
        }
    }

    fn try_rest(&mut self) {
        let Some(p) = self.player.as_ref() else { return };
        let (cx, cy) = p.foot_cell();
        if !self.map.get(cx, cy).is_safe() {
            self.push_log("Rest only inside a safe hut/settlement.");
            return;
        }
        if let Some(p) = self.player.as_mut() {
            p.hp = p.max_hp;
            p.recompute_mana_cap();
            p.mana = p.max_mana;
            p.shield = 0;
            p.shield_timer = 0.0;
        }
        self.push_log("You rest safely. HP restored. (Logout stub: Esc menu to title.)");
    }

    /// Pass 11: Backspace — sleep until morning (daylight) in hut/village/town.
    fn try_sleep_until_morning(&mut self) {
        let Some(p) = self.player.as_ref() else { return };
        let (cx, cy) = p.foot_cell();
        if !self.map.get(cx, cy).is_safe() {
            self.push_log("You can only sleep in a safe hut, village, or town.");
            return;
        }
        let wake = timeofday::sleep_until_morning();
        self.shop_day = timeofday::game_day_id();
        self.flash_timer = 0.45;
        self.flash_color = Color::from_rgba(255, 240, 180, 160);
        self.push_log(format!(
            "You sleep until morning. Daylight begins (wake ~{:02}:00).",
            wake
        ));
    }

    fn draw_play(&mut self) {
        let Some(p) = &self.player else { return };
        let (cx, cy) = p.foot_cell();
        let armour_vm = p.equipped_armour.as_ref().map(|a| a.vision_mult()).unwrap_or(1.0);
        let near_fire = self.map.near_light(cx, cy, 2);
        let has_light = p.left_holds_light() || near_fire;
        let vrange = if self.demo_reveal_all {
            999.0
        } else {
            timeofday::vision_range_cells(p.attrs.perception, p.race, has_light, armour_vm)
        };
        let vis = if self.demo_reveal_all {
            vec![true; MAP_COLS * MAP_ROWS]
        } else {
            compute_visibility(&self.map, cx, cy, vrange)
        };
        // Memory fog: mark explored (need mutable map - handled below via cast)
        draw_map(&self.map, &vis, MAP_ORIGIN_X, MAP_ORIGIN_Y);
        self.map.mark_explored(&vis);

        // Nightfall: dark veil (caster still sees via own vision); Sense magic blinks locks
        if self.magic.has_nightfall() {
            draw_rectangle(
                MAP_ORIGIN_X,
                MAP_ORIGIN_Y,
                MAP_COLS as f32 * CELL_W,
                MAP_ROWS as f32 * CELL_H,
                Color::from_rgba(0, 0, 0, 110),
            );
        }
        if self.magic.has_sense_magic() {
            let blink = ((get_time() * 2.0) as i32) % 2 == 0;
            if blink {
                for &(lx, ly) in self.magic.locked_cells.iter().chain(self.magic.enchanted_cells.iter()) {
                    let sx = MAP_ORIGIN_X + lx as f32 * CELL_W;
                    let sy = MAP_ORIGIN_Y + ly as f32 * CELL_H;
                    draw_rectangle(sx, sy, CELL_W, CELL_H, Color::from_rgba(255, 255, 255, 90));
                }
            }
        }

        // Draw monsters
        for (i, m) in self.monsters.iter().enumerate() {
            if !m.alive {
                continue;
            }
            let (mx, my) = m.foot_cell();
            // Hide monsters on explored-but-not-visible tiles
            if mx >= MAP_COLS || my >= MAP_ROWS || !vis.get(GameMap::idx(mx, my)).copied().unwrap_or(false) {
                continue;
            }
            let px = MAP_ORIGIN_X + (m.x / CELL_W).floor() * CELL_W;
            let py = MAP_ORIGIN_Y + (m.y / CELL_H).floor() * CELL_H - CELL_H;
            let (cr, cg, cb) = if m.frozen_timer > 0.0 {
                if m.anim_alt_on { (140, 210, 255) } else { (255, 90, 90) }
            } else if m.burning_timer > 0.0 {
                if m.anim_alt_on { (255, 80, 40) } else { (255, 90, 90) }
            } else if m.spin_timer > 0.0 {
                (255, 180, 90)
            } else if m.attr_mod < 0 && m.anim_alt_on {
                (80, 220, 100)
            } else {
                (255, 90, 90)
            };
            // Blink (anim C / sense): skip draw when alt off and flashing conceal
            if m.anim_flash_timer > 0.0 && (m.anim_flash_timer * 10.0) as i32 % 2 == 0 {
                // flash visible
            }
            draw_rectangle(px, py, CELL_W, CELL_H * 2.0, Color::from_rgba(60, 10, 10, 200));
            let head = if m.spin_timer > 0.0 {
                if ((m.spin_angle as i32) / 90) % 2 == 0 { "@" } else { "*" }
            } else {
                "@"
            };
            draw_text(head, px, py + CELL_H - 3.0, 16.0, Color::from_rgba(cr, cg, cb, 255));
            draw_text("O", px, py + CELL_H * 2.0 - 3.0, 16.0, Color::from_rgba(cr, cg, cb, 255));
            // Red hostility foot line
            draw_line(
                px,
                py + CELL_H * 2.0 + 2.0,
                px + CELL_W,
                py + CELL_H * 2.0 + 2.0,
                3.0,
                RED,
            );
            if p.target == Some(i) {
                draw_rectangle_lines(px - 1.0, py - 1.0, CELL_W + 2.0, CELL_H * 2.0 + 2.0, 2.0, YELLOW);
            }
        }

        // Quest NPCs / collectibles / escort (before player so player draws on top)
        quests::draw_quest_entities(&self.quests, MAP_ORIGIN_X, MAP_ORIGIN_Y, &vis);

        // Draw player (1 | 2)
        let ppx = MAP_ORIGIN_X + (p.x / CELL_W).floor() * CELL_W;
        let ppy = MAP_ORIGIN_Y + (p.y / CELL_H).floor() * CELL_H - CELL_H;
        draw_rectangle(ppx, ppy, CELL_W, CELL_H * 2.0, Color::from_rgba(10, 40, 70, 200));
        draw_text("@", ppx, ppy + CELL_H - 3.0, 16.0, Color::from_rgba(120, 220, 255, 255));
        draw_text("Y", ppx, ppy + CELL_H * 2.0 - 3.0, 16.0, Color::from_rgba(120, 220, 255, 255));

        // Pass 15 left sheet: smaller portrait (no map overlap) + stats under it
        let left_x = 12.0;
        let por_y = MAP_ORIGIN_Y;
        let por = PLAY_PORTRAIT;
        // Fill left gutter behind sheet
        draw_rectangle(0.0, 0.0, MAP_ORIGIN_X - 2.0, MAP_ORIGIN_Y + MAP_PX_H, Color::from_rgba(14, 14, 20, 255));
        crate::portraits::draw_portrait_sized(
            left_x,
            por_y,
            por,
            por,
            p.race,
            p.sex,
            p.face_index,
            None,
            false,
        );
        let mut ly = por_y + por + 18.0;
        let line_h = 15.0;
        let fs = 14.0;
        let sheet = Color::from_rgba(210, 210, 220, 255);
        let dim = Color::from_rgba(150, 155, 170, 255);
        draw_text(&p.name, left_x, ly, fs + 2.0, GOLD);
        ly += line_h + 2.0;
        draw_text(p.race.label(), left_x, ly, fs, sheet);
        ly += line_h;
        draw_text(&format!("Level {}", p.level), left_x, ly, fs, sheet);
        ly += line_h + 4.0;
        draw_text("Attributes", left_x, ly, fs, dim);
        ly += line_h;
        for a in ATTRS.iter() {
            draw_text(
                &format!("{} {}", a.label(), p.attrs.get(*a)),
                left_x,
                ly,
                fs,
                sheet,
            );
            ly += line_h;
        }
        ly += 4.0;
        draw_text("Skills", left_x, ly, fs, dim);
        ly += line_h;
        for sk in ALL_SKILLS.iter() {
            draw_text(
                &format!("{} {}", sk.label(), p.skills.level(*sk)),
                left_x,
                ly,
                fs,
                sheet,
            );
            ly += line_h;
        }
        ly += 4.0;
        draw_text("Gear", left_x, ly, fs, dim);
        ly += line_h;
        let wpn = p
            .equipped_right
            .as_ref()
            .and_then(|id| find_weapon(id))
            .map(|w| w.name)
            .unwrap_or("Unarmed");
        let left_hand = p.equipped_left.as_deref().unwrap_or("(empty)");
        let armour = p
            .equipped_armour
            .as_ref()
            .map(|a| a.name_a.as_str())
            .unwrap_or("(none)");
        draw_text(&format!("RH: {wpn}"), left_x, ly, fs, sheet);
        ly += line_h;
        draw_text(&format!("LH: {left_hand}"), left_x, ly, fs, sheet);
        ly += line_h;
        draw_text(&format!("AR: {armour}"), left_x, ly, fs, sheet);
        ly += line_h + 4.0;
        draw_text(&format!("Gold {}", p.gold), left_x, ly, fs, Color::from_rgba(220, 200, 100, 255));
        ly += line_h;
        draw_text(timeofday::day_part_label(), left_x, ly, fs, dim);
        if let Some(qline) = self.quests.status_line() {
            ly += line_h + 4.0;
            // Wrap-ish: short status
            draw_text(&qline, left_x, ly, 12.0, Color::from_rgba(180, 255, 160, 255));
        }

        // Pass 15b: tall thin vertical meters (fill bottom→top), top-right outside map
        let gutter_x = MAP_ORIGIN_X + MAP_PX_W + 2.0;
        draw_rectangle(
            gutter_x,
            0.0,
            LOGICAL_W - gutter_x,
            MAP_ORIGIN_Y + MAP_PX_H,
            Color::from_rgba(14, 14, 20, 255),
        );
        let meter_w = 28.0;
        let meter_h = 160.0;
        let meter_gap = 10.0;
        let meters_total_w = meter_w * 3.0 + meter_gap * 2.0;
        let meter_left = gutter_x + ((LOGICAL_W - gutter_x) - meters_total_w) * 0.5;
        let meter_top = MAP_ORIGIN_Y;
        let hp_frac = if p.max_hp > 0 {
            (p.hp as f32 / p.max_hp as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mana_frac = if p.max_mana > 0 {
            (p.mana as f32 / p.max_mana as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let need = xp_to_next(p.level).max(1);
        let xp_frac = (p.xp as f32 / need as f32).clamp(0.0, 1.0);
        let meters = [
            (
                "HP",
                format!("{}/{}", p.hp, p.max_hp),
                hp_frac,
                Color::from_rgba(40, 10, 10, 220),
                Color::from_rgba(210, 40, 40, 255),
                Color::from_rgba(255, 180, 180, 200),
            ),
            (
                "MP",
                format!("{}/{}", p.mana, p.max_mana),
                mana_frac,
                Color::from_rgba(10, 20, 50, 220),
                Color::from_rgba(50, 120, 220, 255),
                Color::from_rgba(160, 200, 255, 200),
            ),
            (
                "XP",
                format!("{}/{}", p.xp, need),
                xp_frac,
                Color::from_rgba(30, 28, 10, 220),
                Color::from_rgba(220, 190, 50, 255),
                Color::from_rgba(255, 230, 140, 200),
            ),
        ];
        for (i, (label, values, frac, bg, fill, border)) in meters.iter().enumerate() {
            let mx = meter_left + i as f32 * (meter_w + meter_gap);
            let my = meter_top;
            draw_rectangle(mx, my, meter_w, meter_h, *bg);
            let fill_h = meter_h * *frac;
            draw_rectangle(mx, my + meter_h - fill_h, meter_w, fill_h, *fill);
            draw_rectangle_lines(mx, my, meter_w, meter_h, 1.5, *border);
            draw_text(label, mx + 4.0, my - 4.0, 14.0, WHITE);
            // Value under the meter
            draw_text(values, mx - 2.0, my + meter_h + 14.0, 12.0, LIGHTGRAY);
        }
        let below = meter_top + meter_h + 32.0;
        let spell = p
            .known_spells
            .get(p.selected_spell)
            .and_then(|id| spell_by_id(*id))
            .map(|s| s.name)
            .unwrap_or("-");
        draw_text(&format!("Spell: {spell}"), gutter_x + 6.0, below, 14.0, LIGHTGRAY);
        draw_text(
            audio::current_track_name().trim_end_matches(".wav"),
            gutter_x + 6.0,
            below + 18.0,
            12.0,
            GRAY,
        );

        // Map level stays on the map frame (pass 14)
        let map_lvl = format!("Map level: {}", self.map.zone_level);
        let map_lvl_w = measure_text(&map_lvl, None, 20, 1.0).width;
        draw_text(
            &map_lvl,
            MAP_ORIGIN_X + MAP_PX_W - map_lvl_w - 10.0,
            MAP_ORIGIN_Y + 20.0,
            20.0,
            Color::from_rgba(230, 220, 160, 255),
        );

        // Bottom black chrome: left messages, right shortcuts
        let chrome_y = MAP_ORIGIN_Y + MAP_PX_H;
        let chrome_h = LOGICAL_H - chrome_y;
        draw_rectangle(0.0, chrome_y, LOGICAL_W, chrome_h, Color::from_rgba(0, 0, 0, 255));
        let mid_x = LOGICAL_W * 0.5;
        draw_line(mid_x, chrome_y + 6.0, mid_x, LOGICAL_H - 6.0, 1.0, Color::from_rgba(60, 60, 70, 255));
        draw_text("Messages", 24.0, chrome_y + 22.0, 18.0, Color::from_rgba(160, 160, 180, 255));
        for (i, line) in self.log.iter().enumerate() {
            draw_text(line, 24.0, chrome_y + 46.0 + i as f32 * 18.0, 18.0, LIGHTGRAY);
        }
        draw_text("Controls", mid_x + 24.0, chrome_y + 22.0, 18.0, Color::from_rgba(160, 160, 180, 255));
        let keys = [
            "WASD — move   Space — attack   Tab — target",
            "[ ] spell  M cast  K buy at shop ($)",
            "E — quest talk/accept/turn-in (&Q)   J — journal",
            "B bag (near NPC/shop = trade)   T trade in trade UI",
            "Esc menu  D docs  U level-up  R rest  Backspace sleep",
            "Torch T (play)  Ctrl+S save  Ctrl+M music",
        ];
        for (i, line) in keys.iter().enumerate() {
            draw_text(line, mid_x + 24.0, chrome_y + 46.0 + i as f32 * 20.0, 18.0, GRAY);
        }
    }

    fn ui_backpack(&mut self) {
        let level = self.player.as_ref().map(|p| p.level).unwrap_or(1);
        self.backpack.resize_for_level(level);
        let cols = self.backpack.cols.max(1);
        let rows = self.backpack.rows.max(1);
        let slot_n = self.backpack.slots.len();
        let gold = self.player.as_ref().map(|p| p.gold).unwrap_or(0);

        let panel_x = 120.0;
        let panel_y = 60.0;
        let panel_w = 1680.0;
        let panel_h = 900.0;
        draw_rectangle(panel_x, panel_y, panel_w, panel_h, Color::from_rgba(18, 20, 32, 245));
        draw_rectangle_lines(panel_x, panel_y, panel_w, panel_h, 3.0, GOLD);

        let title = if self.trade_mode {
            let partner = self
                .shop_partner
                .as_ref()
                .map(|(_, n)| n.as_str())
                .unwrap_or("Merchant");
            format!("Trade with {partner}  |  Gold {gold}")
        } else {
            format!("Backpack  |  Gold {gold}")
        };
        draw_text(&title, panel_x + 24.0, panel_y + 40.0, 36.0, GOLD);

        let hint = if self.trade_mode {
            "Tab panes  |  Arrows move (edge switches pane)  |  T trade  |  Enter equip (bag)  |  B/Esc close"
        } else {
            "Arrows move  |  Enter equip/unequip  |  B/Esc close  |  Yellow = equipped  |  (stand by NPC/shop + B to trade)"
        };
        draw_text(hint, panel_x + 24.0, panel_y + 78.0, 20.0, GRAY);

        let cell = if self.trade_mode { 72.0 } else { 96.0 };
        let gap = 8.0;
        let bag_left = panel_x + 40.0;
        let bag_top = panel_y + 120.0;
        let bag_focus = !self.trade_mode || self.trade_pane == TradePane::Bag;

        draw_text(
            if bag_focus { "> Your bag" } else { "  Your bag" },
            bag_left,
            bag_top - 8.0,
            24.0,
            if bag_focus { YELLOW } else { WHITE },
        );

        let right_id = self.player.as_ref().and_then(|p| p.equipped_right.clone());
        let left_id = self.player.as_ref().and_then(|p| p.equipped_left.clone());
        let arm_name = self
            .player
            .as_ref()
            .and_then(|p| p.equipped_armour.as_ref())
            .map(|a| a.display_name());

        for i in 0..slot_n {
            let cx = i % cols;
            let cy = i / cols;
            if cy >= rows {
                break;
            }
            let x = bag_left + cx as f32 * (cell + gap);
            let y = bag_top + cy as f32 * (cell + gap);
            let selected = bag_focus && i == self.bp_cursor;
            let equipped = self.backpack.slot_is_equipped(
                i,
                right_id.as_deref(),
                left_id.as_deref(),
                arm_name.as_deref(),
            );
            self.draw_inv_cell(x, y, cell, selected, equipped, self.backpack.slots.get(i).and_then(|s| s.as_ref()), true);
        }

        if self.trade_mode {
            if let Some((key, _)) = self.shop_partner.clone() {
                let zl = self.map.zone_level;
                let name = self
                    .shop_partner
                    .as_ref()
                    .map(|(_, n)| n.clone())
                    .unwrap_or_else(|| "Shop".into());
                let shop_slots = {
                    let stock = self.shops.ensure(key, zl, &name);
                    stock.slots.clone()
                };
                let scols = 4usize;
                let srows = 3usize;
                let shop_left = panel_x + 900.0;
                let shop_focus = self.trade_pane == TradePane::Shop;
                draw_text(
                    if shop_focus { "> Shop stock" } else { "  Shop stock" },
                    shop_left,
                    bag_top - 8.0,
                    24.0,
                    if shop_focus { YELLOW } else { WHITE },
                );
                let sn = shop_slots.len().min(scols * srows);
                if self.shop_cursor >= sn && sn > 0 {
                    self.shop_cursor = sn - 1;
                }
                for i in 0..sn {
                    let cx = i % scols;
                    let cy = i / scols;
                    let x = shop_left + cx as f32 * (cell + gap);
                    let y = bag_top + cy as f32 * (cell + gap);
                    let selected = shop_focus && i == self.shop_cursor;
                    self.draw_inv_cell(
                        x,
                        y,
                        cell,
                        selected,
                        false,
                        shop_slots.get(i).and_then(|s| s.as_ref()),
                        false,
                    );
                }
            }
        }

        // Input (ignore Tab during demo capture — focus can synthesize Tab)
        let demo_cap = self.demo_screenshot_path.is_some();
        if self.trade_mode && !demo_cap && is_key_pressed(KeyCode::Tab) {
            self.trade_pane = match self.trade_pane {
                TradePane::Bag => TradePane::Shop,
                TradePane::Shop => TradePane::Bag,
            };
            audio::sfx_ui();
        }

        let focus_shop = self.trade_mode && self.trade_pane == TradePane::Shop;
        if focus_shop {
            let scols = 4usize;
            let sn = 12usize;
            if is_key_pressed(KeyCode::Up) && self.shop_cursor >= scols {
                self.shop_cursor -= scols;
            }
            if is_key_pressed(KeyCode::Down) && self.shop_cursor + scols < sn {
                self.shop_cursor += scols;
            }
            if is_key_pressed(KeyCode::Left) {
                if self.shop_cursor % scols == 0 {
                    // Left edge → bag pane
                    self.trade_pane = TradePane::Bag;
                    audio::sfx_ui();
                } else if self.shop_cursor > 0 {
                    self.shop_cursor -= 1;
                }
            }
            if is_key_pressed(KeyCode::Right) && self.shop_cursor + 1 < sn {
                self.shop_cursor += 1;
            }
        } else {
            if is_key_pressed(KeyCode::Up) && self.bp_cursor >= cols {
                self.bp_cursor -= cols;
            }
            if is_key_pressed(KeyCode::Down) && self.bp_cursor + cols < slot_n {
                self.bp_cursor += cols;
            }
            if is_key_pressed(KeyCode::Left) && self.bp_cursor > 0 {
                self.bp_cursor -= 1;
            }
            if is_key_pressed(KeyCode::Right) {
                let at_right_edge = self.bp_cursor % cols == cols - 1 || self.bp_cursor + 1 >= slot_n;
                if self.trade_mode && at_right_edge {
                    self.trade_pane = TradePane::Shop;
                    audio::sfx_ui();
                } else if self.bp_cursor + 1 < slot_n {
                    self.bp_cursor += 1;
                }
            }
            if is_key_pressed(KeyCode::Enter) && !demo_cap {
                self.equip_backpack_slot(self.bp_cursor);
            }
        }

        if self.trade_mode && !demo_cap && is_key_pressed(KeyCode::T) {
            self.try_trade();
        }

        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::B) {
            self.trade_mode = false;
            self.shop_partner = None;
            self.screen = Screen::Play;
        }
    }

    fn draw_inv_cell(
        &self,
        x: f32,
        y: f32,
        cell: f32,
        selected: bool,
        equipped: bool,
        item: Option<&crate::inventory::ItemStack>,
        show_sell: bool,
    ) {
        let bg = if selected {
            Color::from_rgba(50, 55, 80, 255)
        } else {
            Color::from_rgba(28, 30, 42, 255)
        };
        draw_rectangle(x, y, cell, cell, bg);
        let border = if equipped {
            Color::from_rgba(255, 220, 40, 255)
        } else if selected {
            WHITE
        } else {
            Color::from_rgba(90, 95, 120, 255)
        };
        draw_rectangle_lines(x, y, cell, cell, if equipped { 3.0 } else { 2.0 }, border);
        if let Some(item) = item {
            draw_text(item.kind.short_glyph(), x + 6.0, y + 22.0, 22.0, GOLD);
            let name = if item.name.len() > 9 {
                format!("{}…", &item.name.chars().take(8).collect::<String>())
            } else {
                item.name.clone()
            };
            draw_text(&name, x + 4.0, y + 44.0, 14.0, WHITE);
            if item.qty > 1 {
                draw_text(&format!("x{}", item.qty), x + 4.0, y + 60.0, 14.0, LIGHTGRAY);
            }
            let price = if show_sell {
                shop::item_sell_price(item)
            } else {
                shop::item_buy_price(item)
            };
            draw_text(&format!("{price}g"), x + 4.0, y + cell - 6.0, 13.0, Color::from_rgba(220, 200, 100, 255));
        } else {
            draw_text("·", x + cell * 0.4, y + cell * 0.55, 22.0, Color::from_rgba(70, 70, 90, 255));
        }
    }

    fn try_trade(&mut self) {
        let Some((key, _name)) = self.shop_partner.clone() else {
            self.push_log("No trade partner.");
            return;
        };
        match self.trade_pane {
            TradePane::Bag => {
                // Sell bag → shop
                let Some(item) = self.backpack.take(self.bp_cursor) else {
                    self.push_log("Empty bag slot.");
                    return;
                };
                // Unequip if selling equipped
                if let Some(p) = self.player.as_mut() {
                    if p.equipped_right.as_deref() == Some(item.id.as_str()) {
                        p.equipped_right = None;
                    }
                    if p.equipped_left.as_deref() == Some(item.id.as_str()) {
                        p.equipped_left = None;
                    }
                    if p.equipped_armour.as_ref().map(|a| a.display_name()) == Some(item.name.clone()) {
                        p.equipped_armour = None;
                    }
                }
                let price = shop::item_sell_price(&item);
                let zl = self.map.zone_level;
                let pname = self
                    .shop_partner
                    .as_ref()
                    .map(|(_, n)| n.clone())
                    .unwrap_or_else(|| "Shop".into());
                let stock = self.shops.ensure(key, zl, &pname);
                if !stock.add(item.clone()) {
                    // shop full — give item back
                    let _ = self.backpack.add(item);
                    self.push_log("Shop inventory is full.");
                    return;
                }
                if let Some(p) = self.player.as_mut() {
                    p.gold += price;
                }
                self.push_log(format!("Sold for {price}g."));
                audio::sfx_ui();
            }
            TradePane::Shop => {
                let zl = self.map.zone_level;
                let pname = self
                    .shop_partner
                    .as_ref()
                    .map(|(_, n)| n.clone())
                    .unwrap_or_else(|| "Shop".into());
                let idx = self.shop_cursor;
                let item = {
                    let stock = self.shops.ensure(key.clone(), zl, &pname);
                    stock.take(idx)
                };
                let Some(item) = item else {
                    self.push_log("Empty shop slot.");
                    return;
                };
                let price = shop::item_buy_price(&item);
                let gold = self.player.as_ref().map(|p| p.gold).unwrap_or(0);
                if gold < price {
                    let stock = self.shops.ensure(key, zl, &pname);
                    let _ = stock.add(item);
                    self.push_log(format!("Need {price}g (have {gold})."));
                    return;
                }
                if !self.backpack.add(item.clone()) {
                    let stock = self.shops.ensure(key, zl, &pname);
                    let _ = stock.add(item);
                    self.push_log("Backpack is full.");
                    return;
                }
                if let Some(p) = self.player.as_mut() {
                    p.gold -= price;
                }
                self.push_log(format!("Bought for {price}g."));
                audio::sfx_ui();
            }
        }
    }

    fn ui_journal(&mut self) {
        draw_rectangle(420.0, 120.0, 1080.0, 780.0, Color::from_rgba(18, 20, 32, 250));
        draw_rectangle_lines(420.0, 120.0, 1080.0, 780.0, 3.0, GOLD);
        draw_text("Journal - Open Quests", 480.0, 180.0, 40.0, GOLD);
        draw_text(
            "Up/Down select  |  Delete/Backspace abandon  |  Esc/J close",
            480.0,
            230.0,
            22.0,
            GRAY,
        );

        let quests: Vec<_> = self.quests.open_quests().into_iter().cloned().collect();
        if quests.is_empty() {
            draw_text("No open quests.", 500.0, 320.0, 28.0, LIGHTGRAY);
        } else {
            if self.journal_cursor >= quests.len() {
                self.journal_cursor = quests.len() - 1;
            }
            for (i, q) in quests.iter().enumerate() {
                let y = 300.0 + i as f32 * 70.0;
                let sel = i == self.journal_cursor;
                let col = if sel { YELLOW } else { WHITE };
                let mark = if sel { ">" } else { " " };
                draw_text(
                    &format!(
                        "{mark} {}  |  Map L{}  |  {}/{}{}",
                        q.kind.title(q.resource),
                        q.zone_level,
                        q.progress,
                        q.target,
                        if q.ready { "  READY" } else { "" }
                    ),
                    480.0,
                    y,
                    26.0,
                    col,
                );
                draw_text(
                    &format!("   Giver id {} at ({},{}) on map ({},{})", q.giver_id, q.giver_x, q.giver_y, q.map_x, q.map_y),
                    480.0,
                    y + 28.0,
                    18.0,
                    GRAY,
                );
            }
        }

        if is_key_pressed(KeyCode::Up) && self.journal_cursor > 0 {
            self.journal_cursor -= 1;
        }
        if is_key_pressed(KeyCode::Down) && self.journal_cursor + 1 < quests.len().max(1) {
            self.journal_cursor += 1;
        }
        if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace) {
            if !quests.is_empty() {
                let msg = self.quests.abandon_from_journal();
                self.push_log(msg);
                audio::sfx_ui();
            }
        }
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::J) {
            self.screen = Screen::Play;
        }
    }

    fn equip_backpack_slot(&mut self, idx: usize) {
        audio::sfx_equip();
        let Some(item) = self.backpack.slots.get(idx).and_then(|s| s.clone()) else {
            self.push_log("Empty slot.");
            return;
        };
        match item.kind {
            ItemKind::Weapon => {
                if let Some(p) = self.player.as_mut() {
                    if p.equipped_right.as_deref() == Some(item.id.as_str()) {
                        p.equipped_right = None;
                        self.push_log(format!("Unequipped {} from right hand.", item.name));
                    } else {
                        p.equipped_right = Some(item.id.clone());
                        self.push_log(format!("Right hand: {}.", item.name));
                    }
                }
            }
            ItemKind::Light => {
                if let Some(p) = self.player.as_mut() {
                    if p.equipped_left.as_deref() == Some(item.id.as_str()) {
                        p.equipped_left = None;
                        self.push_log(format!("Unequipped {} from left hand.", item.name));
                    } else {
                        p.equipped_left = Some(item.id.clone());
                        self.push_log(format!("Left hand: {}.", item.name));
                    }
                }
            }
            ItemKind::Armour => {
                if let Some(arm) = item.armour.clone() {
                    let n = item.name.clone();
                    if let Some(p) = self.player.as_mut() {
                        if p.equipped_armour.as_ref().map(|a| a.display_name()) == Some(n.clone()) {
                            p.equipped_armour = None;
                            self.push_log(format!("Unequipped armour {}.", n));
                        } else {
                            p.equipped_armour = Some(arm);
                            self.push_log(format!("Equipped armour {}.", n));
                        }
                    }
                }
            }
            _ => self.push_log(format!("{} — not equippable to hands.", item.name)),
        }
    }


    fn open_docs(&mut self, from: Screen) {
        if self.docs_pages.is_empty() {
            self.docs_pages = helpdocs::load_all_pages();
        }
        self.docs_return = from;
        self.docs_topic = 0;
        self.docs_scroll = 0;
        self.docs_reading = None;
        self.screen = Screen::Docs;
        audio::sfx_ui();
    }

    fn ui_docs(&mut self) {
        draw_rectangle(0.0, 0.0, LOGICAL_W, LOGICAL_H, Color::from_rgba(12, 14, 22, 255));
        draw_text("Documentation", 60.0, 48.0, 40.0, GOLD);
        draw_text(
            &format!("Folder: {}", helpdocs::dir_label()),
            60.0,
            78.0,
            16.0,
            GRAY,
        );

        if let Some(ri) = self.docs_reading {
            let page = &self.docs_pages[ri.min(self.docs_pages.len().saturating_sub(1))];
            draw_text(&page.title, 60.0, 120.0, 28.0, WHITE);
            draw_text("[Esc] topics   [Up/Down] scroll", 60.0, 150.0, 20.0, LIGHTGRAY);
            let visible = 28usize;
            let start = self.docs_scroll.min(page.lines.len().saturating_sub(1));
            for (i, line) in page.lines.iter().skip(start).take(visible).enumerate() {
                draw_text(line, 60.0, 190.0 + i as f32 * 26.0, 22.0, Color::from_rgba(210, 215, 230, 255));
            }
            if is_key_pressed(KeyCode::Up) {
                self.docs_scroll = self.docs_scroll.saturating_sub(1);
            }
            if is_key_pressed(KeyCode::Down) {
                let max_s = page.lines.len().saturating_sub(1);
                if self.docs_scroll < max_s {
                    self.docs_scroll += 1;
                }
            }
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Backspace) {
                self.docs_reading = None;
                self.docs_scroll = 0;
                audio::sfx_ui();
            }
            return;
        }

        draw_text("Choose a topic  [Enter] open  [Esc] back  [Up/Down] move", 60.0, 120.0, 22.0, LIGHTGRAY);
        let visible = 16usize;
        let n = self.docs_pages.len().max(1);
        if self.docs_topic >= n {
            self.docs_topic = 0;
        }
        let start = self.docs_topic.saturating_sub(visible / 2);
        for (row, idx) in (start..n).take(visible).enumerate() {
            let title = &self.docs_pages[idx].title;
            let mark = if idx == self.docs_topic { ">" } else { " " };
            let col = if idx == self.docs_topic { YELLOW } else { WHITE };
            draw_text(
                &format!("{mark} {}", title),
                80.0,
                170.0 + row as f32 * 36.0,
                26.0,
                col,
            );
        }

        if is_key_pressed(KeyCode::Up) {
            self.docs_topic = (self.docs_topic + n - 1) % n;
            audio::sfx_ui();
        }
        if is_key_pressed(KeyCode::Down) {
            self.docs_topic = (self.docs_topic + 1) % n;
            audio::sfx_ui();
        }
        if is_key_pressed(KeyCode::Enter) {
            self.docs_reading = Some(self.docs_topic);
            self.docs_scroll = 0;
            audio::sfx_ui();
        }
        if is_key_pressed(KeyCode::Escape) {
            let back = self.docs_return;
            self.screen = back;
            if matches!(back, Screen::Title) {
                audio::ensure_music("menu");
            } else if matches!(back, Screen::Menu) {
                audio::ensure_music("menu");
            }
            audio::sfx_ui();
        }
    }

    fn ui_menu(&mut self) {
        draw_rectangle(560.0, 180.0, 800.0, 620.0, Color::from_rgba(20, 20, 30, 250));
        draw_rectangle_lines(560.0, 180.0, 800.0, 620.0, 2.0, WHITE);
        draw_text("Game Menu", 860.0, 230.0, 40.0, GOLD);
        draw_text("[Esc] resume play", 780.0, 275.0, 22.0, LIGHTGRAY);

        let s = audio::settings();
        let focus = self.menu_audio_focus;
        let rows = [
            format!(
                "{} Music: {}   [Enter/M] toggle   (Ctrl+M in play)",
                if focus == 0 { ">" } else { " " },
                if s.music_enabled { "ON" } else { "OFF" }
            ),
            format!(
                "{} Music volume: {:>3.0}%   [Left/Right]",
                if focus == 1 { ">" } else { " " },
                s.music_volume * 100.0
            ),
            format!(
                "{} SFX volume:   {:>3.0}%   [Left/Right]",
                if focus == 2 { ">" } else { " " },
                s.sfx_volume * 100.0
            ),
            format!(
                "{} Save slot: {}   [Left/Right]  [S/Enter] save",
                if focus == 3 { ">" } else { " " },
                self.save_slot_focus + 1
            ),
        ];
        for (i, row) in rows.iter().enumerate() {
            let col = if i == focus { YELLOW } else { WHITE };
            draw_text(row, 620.0, 340.0 + i as f32 * 48.0, 26.0, col);
        }
        draw_text("[D] Documentation", 780.0, 530.0, 24.0, WHITE);
        draw_text("[Q] quit to title", 780.0, 570.0, 24.0, LIGHTGRAY);
        draw_text(&self.menu_msg, 620.0, 620.0, 22.0, GREEN);
        draw_text(
            "Audio settings saved to settings.json next to the game.",
            620.0,
            740.0,
            18.0,
            GRAY,
        );

        if is_key_pressed(KeyCode::Up) {
            self.menu_audio_focus = (self.menu_audio_focus + 3) % 4;
            audio::sfx_ui();
        }
        if is_key_pressed(KeyCode::Down) {
            self.menu_audio_focus = (self.menu_audio_focus + 1) % 4;
            audio::sfx_ui();
        }
        let left = is_key_pressed(KeyCode::Left);
        let right = is_key_pressed(KeyCode::Right);
        match focus {
            0 => {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::M) {
                    audio::toggle_music();
                    audio::sfx_ui();
                    let s = audio::settings();
                    self.menu_msg = if s.music_enabled {
                        "Music enabled".into()
                    } else {
                        "Music muted".into()
                    };
                }
            }
            1 => {
                if left {
                    audio::nudge_music_volume(-0.05);
                    audio::sfx_ui();
                }
                if right {
                    audio::nudge_music_volume(0.05);
                    audio::sfx_ui();
                }
            }
            2 => {
                if left {
                    audio::nudge_sfx_volume(-0.05);
                    audio::sfx_ui();
                }
                if right {
                    audio::nudge_sfx_volume(0.05);
                    audio::sfx_ui();
                }
            }
            3 => {
                if left && self.save_slot_focus > 0 {
                    self.save_slot_focus -= 1;
                    audio::sfx_ui();
                }
                if right && self.save_slot_focus + 1 < SAVE_SLOTS {
                    self.save_slot_focus += 1;
                    audio::sfx_ui();
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::S) {
                    self.quick_save(self.save_slot_focus);
                    self.menu_msg = format!("Saved slot {}", self.save_slot_focus + 1);
                    audio::sfx_ui();
                }
            }
            _ => {}
        }
        if is_key_pressed(KeyCode::Escape) {
            audio::ensure_music("overworld");
            self.screen = Screen::Play;
        }
        if is_key_pressed(KeyCode::D) {
            self.open_docs(Screen::Menu);
        }
        if is_key_pressed(KeyCode::Q) {
            audio::ensure_music("menu");
            self.screen = Screen::Title;
            self.player = None;
        }
    }

    fn ui_level_up(&mut self) {
        let Some(p) = self.player.as_mut() else {
            self.screen = Screen::Play;
            return;
        };
        draw_rectangle(500.0, 200.0, 900.0, 650.0, Color::from_rgba(22, 22, 34, 250));
        draw_rectangle_lines(500.0, 200.0, 900.0, 650.0, 2.0, GOLD);
        draw_text("Level-up spending", 720.0, 250.0, 36.0, GOLD);
        draw_text(
            &format!("Unspent attr {}  |  skill {}", p.unspent_attr, p.unspent_skill),
            640.0,
            295.0,
            26.0,
            WHITE,
        );
        let on_skills = self.level_up_skills;
        draw_text(
            if on_skills {
                "[Attributes]    > Skills <"
            } else {
                "> Attributes <    [Skills]"
            },
            640.0,
            330.0,
            24.0,
            YELLOW,
        );

        if on_skills {
            // Skills panel (pass 14 — Tab must show this, not silently buy)
            let n = ALL_SKILLS.len();
            if self.skill_cursor >= n {
                self.skill_cursor = 0;
            }
            for (i, sk) in ALL_SKILLS.iter().enumerate() {
                let y = 370.0 + i as f32 * 28.0;
                let lvl = p.skills.level(*sk);
                let next_cost = cost_to_buy_level(lvl + 1);
                let mark = if self.skill_cursor == i { ">" } else { " " };
                let col = if self.skill_cursor == i { YELLOW } else { WHITE };
                draw_text(
                    &format!("{} {} L{}  next {}p", mark, sk.label(), lvl, next_cost),
                    560.0,
                    y,
                    22.0,
                    col,
                );
            }
            draw_text(
                "Tab — attributes  |  Up/Down select  |  + spend skill  |  Esc done",
                520.0,
                800.0,
                20.0,
                GRAY,
            );
        } else {
            for (i, a) in ATTRS.iter().enumerate() {
                let y = 370.0 + i as f32 * 34.0;
                let mark = if self.attr_cursor == i { ">" } else { " " };
                let col = if self.attr_cursor == i { YELLOW } else { WHITE };
                draw_text(
                    &format!("{} {}: {}", mark, a.label(), p.attrs.get(*a)),
                    560.0,
                    y,
                    26.0,
                    col,
                );
            }
            draw_text(
                "Tab — skills  |  Up/Down select  |  + spend attr  |  Esc done",
                560.0,
                620.0,
                20.0,
                GRAY,
            );
        }

        // Ignore Tab during demo capture (window focus can synthesize a Tab press).
        if is_key_pressed(KeyCode::Tab) && self.demo_screenshot_path.is_none() {
            self.level_up_skills = !self.level_up_skills;
            audio::sfx_ui();
        }
        if on_skills {
            let n = ALL_SKILLS.len().max(1);
            if is_key_pressed(KeyCode::Up) {
                self.skill_cursor = (self.skill_cursor + n - 1) % n;
            }
            if is_key_pressed(KeyCode::Down) {
                self.skill_cursor = (self.skill_cursor + 1) % n;
            }
            if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
                let sk = ALL_SKILLS[self.skill_cursor % ALL_SKILLS.len()];
                if p.skills.buy_next(sk, &mut p.unspent_skill) {
                    audio::sfx_ui();
                }
            }
        } else {
            if is_key_pressed(KeyCode::Up) {
                self.attr_cursor = (self.attr_cursor + 5) % 6;
            }
            if is_key_pressed(KeyCode::Down) {
                self.attr_cursor = (self.attr_cursor + 1) % 6;
            }
            if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
                if p.unspent_attr > 0 {
                    let a = ATTRS[self.attr_cursor];
                    p.attrs.add(a, 1);
                    p.unspent_attr -= 1;
                    p.recompute_hp_cap();
                    p.recompute_mana_cap();
                    audio::sfx_ui();
                }
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            self.level_up_skills = false;
            self.screen = Screen::Play;
        }
    }

    fn ui_dead(&mut self) {
        draw_text("You have fallen...", 760.0, 400.0, 48.0, RED);
        draw_text("[Enter] title", 860.0, 480.0, 28.0, WHITE);
        if is_key_pressed(KeyCode::Enter) {
            self.screen = Screen::Title;
            self.player = None;
        }
    }
}
