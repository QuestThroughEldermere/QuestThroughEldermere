use crate::attrs::{max_hp, max_mana, regen_interval_secs, Attr, AttrBlock};
use crate::constants::{ATTR_CREATE_MAX, ATTR_CREATE_POINTS, ATTR_FLOOR, HUMAN_BONUS, SKILL_CREATE_POINTS};
use crate::skills::{SkillId, SkillSet};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Race {
    Human,
    Dwarf,
    Elf,
    Ork,
    Lizardfolk,
}

impl Race {
    pub fn label(self) -> &'static str {
        match self {
            Race::Human => "Human",
            Race::Dwarf => "Dwarf",
            Race::Elf => "Elf",
            Race::Ork => "Ork",
            Race::Lizardfolk => "Lizardfolk",
        }
    }

    pub fn all() -> &'static [Race] {
        &[Race::Human, Race::Dwarf, Race::Elf, Race::Ork, Race::Lizardfolk]
    }

    pub fn starter_skills(self) -> &'static [SkillId] {
        match self {
            Race::Human => &[],
            Race::Dwarf => &[SkillId::MetalSmithing],
            Race::Elf => &[SkillId::Ranged, SkillId::Tracking],
            Race::Ork => &[SkillId::PhysicalConditioning],
            Race::Lizardfolk => &[SkillId::Swimming, SkillId::Tracking],
        }
    }

    pub fn attr_budget(self) -> i32 {
        if self == Race::Human {
            ATTR_CREATE_POINTS + HUMAN_BONUS
        } else {
            ATTR_CREATE_POINTS
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sex {
    Male,
    Female,
    Other,
}

impl Sex {
    pub fn label(self) -> &'static str {
        match self {
            Sex::Male => "Male",
            Sex::Female => "Female",
            Sex::Other => "Other",
        }
    }

    pub fn all() -> &'static [Sex] {
        &[Sex::Male, Sex::Female, Sex::Other]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Actor {
    pub name: String,
    pub race: Race,
    pub sex: Sex,
    pub face_index: usize,
    pub level: i32,
    pub xp: i32,
    pub attrs: AttrBlock,
    pub unspent_attr: i32,
    pub skills: SkillSet,
    pub unspent_skill: i32,
    pub hp: i32,
    pub max_hp: i32,
    #[serde(default)]
    pub mana: i32,
    #[serde(default)]
    pub max_mana: i32,
    #[serde(default)]
    pub hp_regen_acc: f32,
    #[serde(default)]
    pub mana_regen_acc: f32,
    pub shield: i32,
    pub shield_timer: f32,
    /// Right hand: weapon id
    #[serde(alias = "equipped_weapon")]
    pub equipped_right: Option<String>,
    /// Left hand: torch/lamp id
    #[serde(default)]
    pub equipped_left: Option<String>,
    #[serde(default)]
    pub equipped_armour: Option<crate::armour::ArmourItem>,
    #[serde(default)]
    pub gold: i32,
    pub known_spells: Vec<i32>,
    pub selected_spell: usize,
    pub x: f32,
    pub y: f32,
    pub attack_cooldown: f32,
    pub target: Option<usize>,
    pub is_player: bool,
    pub alive: bool,
    #[serde(default)]
    pub wander_dx: f32,
    #[serde(default)]
    pub wander_dy: f32,
    #[serde(default)]
    pub wander_timer: f32,
    // —— magic status (pass 10) ——
    #[serde(default)]
    pub frozen_timer: f32,
    #[serde(default)]
    pub burning_timer: f32,
    #[serde(default)]
    pub burn_dps: f32,
    #[serde(default)]
    pub burn_acc: f32,
    #[serde(default)]
    pub spin_timer: f32,
    #[serde(default)]
    pub spin_angle: f32,
    #[serde(default)]
    pub speed_mod: i32,
    #[serde(default)]
    pub speed_mod_timer: f32,
    #[serde(default)]
    pub attr_mod: i32,
    #[serde(default)]
    pub attr_mod_timer: f32,
    #[serde(default)]
    pub push_vx: f32,
    #[serde(default)]
    pub push_vy: f32,
    #[serde(default)]
    pub anim_flash_timer: f32,
    #[serde(default)]
    pub anim_alt_timer: f32,
    #[serde(default)]
    pub anim_alt_on: bool,
}

impl Actor {
    pub fn new_player(name: String, race: Race, sex: Sex, face_index: usize, attrs: AttrBlock, skills: SkillSet, unspent_skill: i32) -> Self {
        let level = 1;
        let mh = max_hp(level, attrs.strength);
        let mm = max_mana(level, attrs.magic);
        Self {
            name,
            race,
            sex,
            face_index,
            level,
            xp: 0,
            attrs,
            unspent_attr: 0,
            skills,
            unspent_skill,
            hp: mh,
            max_hp: mh,
            mana: mm,
            max_mana: mm,
            hp_regen_acc: 0.0,
            mana_regen_acc: 0.0,
            shield: 0,
            shield_timer: 0.0,
            equipped_right: Some("sword".into()),
            equipped_left: Some("torch".into()),
            equipped_armour: None,
            gold: 0,
            known_spells: vec![1, 3, 4, 6], // Sense magic, Fire, Frost, Push (1–20)
            selected_spell: 0,
            x: 0.0,
            y: 0.0,
            attack_cooldown: 0.0,
            target: None,
            is_player: true,
            alive: true,
            wander_dx: 0.0,
            wander_dy: 0.0,
            wander_timer: 0.0,
            frozen_timer: 0.0,
            burning_timer: 0.0,
            burn_dps: 0.0,
            burn_acc: 0.0,
            spin_timer: 0.0,
            spin_angle: 0.0,
            speed_mod: 0,
            speed_mod_timer: 0.0,
            attr_mod: 0,
            attr_mod_timer: 0.0,
            push_vx: 0.0,
            push_vy: 0.0,
            anim_flash_timer: 0.0,
            anim_alt_timer: 0.0,
            anim_alt_on: false,
        }
    }

    pub fn new_monster(name: &str, zone: i32, x: f32, y: f32) -> Self {
        let attr_points = crate::constants::MONSTER_BASE_ATTR_POINTS + (zone - 1).max(0);
        let attrs = AttrBlock::from_points_template(attr_points);
        let level = zone.max(1);
        let mh = max_hp(level, attrs.strength);
        let mm = max_mana(level, attrs.magic);
        let mut skills = SkillSet::default();
        skills.set_level(SkillId::Melee, 1);
        Self {
            name: name.into(),
            race: Race::Ork,
            sex: Sex::Other,
            face_index: 0,
            level,
            xp: 0,
            attrs,
            unspent_attr: 0,
            skills,
            unspent_skill: 10 + (zone - 1).max(0),
            hp: mh,
            max_hp: mh,
            mana: mm,
            max_mana: mm,
            hp_regen_acc: 0.0,
            mana_regen_acc: 0.0,
            shield: 0,
            shield_timer: 0.0,
            equipped_right: Some("club".into()),
            equipped_left: None,
            equipped_armour: None,
            gold: 0,
            known_spells: vec![],
            selected_spell: 0,
            x,
            y,
            attack_cooldown: 0.0,
            target: None,
            is_player: false,
            alive: true,
            wander_dx: 0.0,
            wander_dy: 0.0,
            wander_timer: 0.0,
            frozen_timer: 0.0,
            burning_timer: 0.0,
            burn_dps: 0.0,
            burn_acc: 0.0,
            spin_timer: 0.0,
            spin_angle: 0.0,
            speed_mod: 0,
            speed_mod_timer: 0.0,
            attr_mod: 0,
            attr_mod_timer: 0.0,
            push_vx: 0.0,
            push_vy: 0.0,
            anim_flash_timer: 0.0,
            anim_alt_timer: 0.0,
            anim_alt_on: false,
        }
    }

    pub fn recompute_hp_cap(&mut self) {
        self.max_hp = max_hp(self.level, self.attrs.strength);
        if self.hp > self.max_hp {
            self.hp = self.max_hp;
        }
    }

    pub fn recompute_mana_cap(&mut self) {
        self.max_mana = max_mana(self.level, self.attrs.magic);
        if self.mana > self.max_mana {
            self.mana = self.max_mana;
        }
    }

    /// Player (and optionally others): +1 HP / +1 mana on Strength/Magic-scaled intervals.
    pub fn can_act(&self) -> bool {
        self.alive && self.frozen_timer <= 0.0 && self.spin_timer <= 0.0
    }

    pub fn effective_speed(&self) -> i32 {
        (self.attrs.speed + self.speed_mod).clamp(1, 100)
    }

    pub fn effective_magic(&self) -> i32 {
        (self.attrs.magic + self.attr_mod).clamp(1, 100)
    }

    pub fn apply_burn(&mut self, duration: f32, dps: f32) {
        self.burning_timer = self.burning_timer.max(duration);
        self.burn_dps = self.burn_dps.max(dps);
    }

    pub fn apply_freeze(&mut self, duration: f32) {
        self.frozen_timer = self.frozen_timer.max(duration);
    }

    pub fn apply_spin(&mut self, duration: f32) {
        self.spin_timer = self.spin_timer.max(duration);
    }

    pub fn apply_speed_mod(&mut self, delta: i32, duration: f32) {
        self.speed_mod = delta;
        self.speed_mod_timer = duration;
    }

    pub fn apply_attr_mod(&mut self, delta: i32, duration: f32) {
        self.attr_mod = delta;
        self.attr_mod_timer = duration;
    }

    pub fn tick_status(&mut self, dt: f32) -> i32 {
        let mut burn_damage = 0;
        if self.frozen_timer > 0.0 {
            self.frozen_timer = (self.frozen_timer - dt).max(0.0);
        }
        if self.spin_timer > 0.0 {
            self.spin_timer = (self.spin_timer - dt).max(0.0);
            self.spin_angle = (self.spin_angle + dt * 360.0) % 360.0;
        }
        if self.burning_timer > 0.0 {
            self.burning_timer = (self.burning_timer - dt).max(0.0);
            self.burn_acc += self.burn_dps * dt;
            while self.burn_acc >= 1.0 {
                self.burn_acc -= 1.0;
                burn_damage += 1;
            }
            if self.burning_timer <= 0.0 {
                self.burn_dps = 0.0;
                self.burn_acc = 0.0;
            }
        }
        if self.speed_mod_timer > 0.0 {
            self.speed_mod_timer = (self.speed_mod_timer - dt).max(0.0);
            if self.speed_mod_timer <= 0.0 {
                self.speed_mod = 0;
            }
        }
        if self.attr_mod_timer > 0.0 {
            self.attr_mod_timer = (self.attr_mod_timer - dt).max(0.0);
            if self.attr_mod_timer <= 0.0 {
                self.attr_mod = 0;
            }
        }
        if self.anim_flash_timer > 0.0 {
            self.anim_flash_timer = (self.anim_flash_timer - dt).max(0.0);
        }
        if self.anim_alt_timer > 0.0 || self.burning_timer > 0.0 || self.frozen_timer > 0.0 {
            self.anim_alt_timer += dt;
            if self.anim_alt_timer >= 0.5 {
                self.anim_alt_timer = 0.0;
                self.anim_alt_on = !self.anim_alt_on;
            }
        }
        // decay push
        if self.push_vx.abs() > 0.01 || self.push_vy.abs() > 0.01 {
            // consumed by movement tick
        } else {
            self.push_vx = 0.0;
            self.push_vy = 0.0;
        }
        burn_damage
    }

    pub fn tick_regen(&mut self, dt: f32) {
        if !self.alive {
            return;
        }
        // Heal old saves that lack mana fields (serde default 0)
        if self.max_mana <= 0 {
            self.recompute_mana_cap();
            if self.mana <= 0 {
                self.mana = self.max_mana;
            }
        }
        if self.hp < self.max_hp {
            self.hp_regen_acc += dt;
            let iv = regen_interval_secs(self.attrs.strength);
            while self.hp < self.max_hp && self.hp_regen_acc >= iv {
                self.hp_regen_acc -= iv;
                self.hp += 1;
            }
        } else {
            self.hp_regen_acc = 0.0;
        }
        if self.mana < self.max_mana {
            self.mana_regen_acc += dt;
            let iv = regen_interval_secs(self.attrs.magic);
            while self.mana < self.max_mana && self.mana_regen_acc >= iv {
                self.mana_regen_acc -= iv;
                self.mana += 1;
            }
        } else {
            self.mana_regen_acc = 0.0;
        }
    }

    pub fn vision_range(&self) -> f32 {
        (2 * self.attrs.perception).max(1) as f32
    }

    pub fn left_holds_light(&self) -> bool {
        matches!(self.equipped_left.as_deref(), Some("torch") | Some("lamp"))
    }

    pub fn right_weapon_id(&self) -> Option<&str> {
        self.equipped_right.as_deref()
    }

    pub fn foot_cell(&self) -> (usize, usize) {
        use crate::constants::{CELL_H, CELL_W};
        let cx = (self.x / CELL_W).floor().max(0.0) as usize;
        let cy = (self.y / CELL_H).floor().max(0.0) as usize;
        (cx, cy)
    }

    pub fn apply_level_ups(&mut self) -> i32 {
        let mut gained = 0;
        loop {
            let need = crate::attrs::xp_to_next(self.level);
            if self.xp < need {
                break;
            }
            self.xp -= need;
            self.level += 1;
            self.unspent_attr += 1;
            self.unspent_skill += 1;
            self.recompute_hp_cap();
            self.recompute_mana_cap();
            self.hp = self.max_hp;
            self.mana = self.max_mana;
            gained += 1;
        }
        gained
    }
}

#[derive(Clone, Debug)]
pub struct CreationState {
    pub name: String,
    pub race_idx: usize,
    pub sex_idx: usize,
    pub face_index: usize,
    pub attrs: AttrBlock,
    pub spent_attrs: i32,
    pub skills: SkillSet,
    pub skill_bank: i32,
    pub focus: CreateFocus,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateFocus {
    Name,
    Race,
    Sex,
    Face,
    Attrs,
    Skills,
}

impl CreationState {
    pub fn new() -> Self {
        // Start all attrs at floor 1; spent_attrs counts those floors against the race budget.
        Self {
            name: String::new(),
            race_idx: 0,
            sex_idx: 0,
            face_index: 0,
            attrs: AttrBlock::default(),
            spent_attrs: 6, // floors
            skills: SkillSet::default(),
            skill_bank: SKILL_CREATE_POINTS,
            focus: CreateFocus::Name,
            message: "Distribute 40 attribute points across all six attributes (max 20 each). Humans get +1.".into(),
        }
    }

    pub fn race(&self) -> Race {
        Race::all()[self.race_idx]
    }

    pub fn sex(&self) -> Sex {
        Sex::all()[self.sex_idx]
    }

    pub fn attr_budget(&self) -> i32 {
        self.race().attr_budget()
    }

    pub fn attr_remaining(&self) -> i32 {
        self.attr_budget() - self.spent_attrs
    }

    pub fn apply_race_skills(&mut self) {
        // Reset free grants then re-apply for current race; bank stays independent.
        // Keep purchased levels; only ensure free starters at least 1.
        for s in self.race().starter_skills() {
            self.skills.grant_free(*s);
        }
    }

    pub fn bump_attr(&mut self, a: Attr, delta: i32) {
        let cur = self.attrs.get(a);
        let next = cur + delta;
        if next < ATTR_FLOOR || next > ATTR_CREATE_MAX {
            return;
        }
        if delta > 0 && self.attr_remaining() < delta {
            return;
        }
        self.attrs.set(a, next);
        self.spent_attrs += delta;
    }

    pub fn finish(&self) -> Option<Actor> {
        if self.name.trim().is_empty() {
            return None;
        }
        if self.attr_remaining() != 0 {
            return None;
        }
        let mut skills = self.skills.clone();
        for s in self.race().starter_skills() {
            skills.grant_free(*s);
        }
        Some(Actor::new_player(
            self.name.trim().to_string(),
            self.race(),
            self.sex(),
            self.face_index,
            self.attrs.clone(),
            skills,
            self.skill_bank,
        ))
    }
}
