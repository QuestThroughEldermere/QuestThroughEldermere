//! Pass 10 magic runtime: shapes, zone effects, cast resolution helpers.

use crate::character::Actor;
use crate::combat::apply_damage;
use crate::constants::{CELL_H, CELL_W, MAP_COLS, MAP_ROWS};
use crate::map::{cell_dist, has_los, GameMap};
use crate::spells::{
    damage_per_sec, duration_secs, mana_cost_amount, range_cells, AnimColour, AnimMode, OriginMode,
    RangeMode, ShapeMode, SpellDef, SpellEffectKind, ManaCost,
};

#[derive(Clone, Debug)]
pub enum ZoneEffectKind {
    SenseMagic,
    Nightfall,
    DawnSilence, // blocks new darkness/conceal while active
    Firestorm { dps: f32 },
    IceAge,
}

#[derive(Clone, Debug)]
pub struct ZoneEffect {
    pub kind: ZoneEffectKind,
    pub timer: f32,
    pub caster_is_player: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MagicWorld {
    pub zone_effects: Vec<ZoneEffect>,
    /// Magically locked walkable cells (doors/chests stub).
    pub locked_cells: Vec<(usize, usize)>,
    /// Enchanted props blink under Sense magic.
    pub enchanted_cells: Vec<(usize, usize)>,
}

impl MagicWorld {
    pub fn clear_zone_transient(&mut self) {
        self.zone_effects.clear();
        // locks persist until duration ends — handled in tick
    }

    pub fn tick(&mut self, dt: f32) {
        for z in self.zone_effects.iter_mut() {
            z.timer -= dt;
        }
        self.zone_effects.retain(|z| z.timer > 0.0);
    }

    pub fn has_nightfall(&self) -> bool {
        self.zone_effects
            .iter()
            .any(|z| matches!(z.kind, ZoneEffectKind::Nightfall))
    }

    pub fn has_sense_magic(&self) -> bool {
        self.zone_effects
            .iter()
            .any(|z| matches!(z.kind, ZoneEffectKind::SenseMagic))
    }

    pub fn has_dawn_silence(&self) -> bool {
        self.zone_effects
            .iter()
            .any(|z| matches!(z.kind, ZoneEffectKind::DawnSilence))
    }

    pub fn firestorm_dps(&self) -> f32 {
        self.zone_effects
            .iter()
            .filter_map(|z| match z.kind {
                ZoneEffectKind::Firestorm { dps } => Some(dps),
                _ => None,
            })
            .fold(0.0_f32, f32::max)
    }

    pub fn ice_age_active(&self) -> bool {
        self.zone_effects
            .iter()
            .any(|z| matches!(z.kind, ZoneEffectKind::IceAge))
    }

    pub fn dispel_darkness(&mut self) {
        self.zone_effects
            .retain(|z| !matches!(z.kind, ZoneEffectKind::Nightfall));
    }
}

pub fn anim_colour_rgb(c: AnimColour) -> (u8, u8, u8) {
    match c {
        AnimColour::White => (255, 255, 255),
        AnimColour::Red => (255, 80, 40),
        AnimColour::LightBlue => (140, 210, 255),
        AnimColour::Black => (10, 10, 14),
        AnimColour::Green => (80, 220, 100),
        AnimColour::Yellow => (255, 230, 80),
        AnimColour::None => (200, 200, 200),
    }
}

/// Line cells from (ax,ay) toward (tx,ty) for up to `max_len` steps.
pub fn line_cells(ax: usize, ay: usize, tx: usize, ty: usize, max_len: i32) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let dx = tx as i32 - ax as i32;
    let dy = ty as i32 - ay as i32;
    let steps = dx.abs().max(dy.abs()).max(1).min(max_len.max(1));
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let x = (ax as f32 + dx as f32 * t).round() as i32;
        let y = (ay as f32 + dy as f32 * t).round() as i32;
        if x >= 0 && y >= 0 && (x as usize) < MAP_COLS && (y as usize) < MAP_ROWS {
            out.push((x as usize, y as usize));
        }
    }
    out
}

/// Cone: layer n is (2n-1) wide perpendicular to direction, for Magic layers.
pub fn cone_cells(ax: usize, ay: usize, tx: usize, ty: usize, layers: i32) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let dx = (tx as i32 - ax as i32).signum();
    let dy = (ty as i32 - ay as i32).signum();
    if dx == 0 && dy == 0 {
        return out;
    }
    // perpendicular
    let px = -dy;
    let py = dx;
    for layer in 1..=layers.max(1) {
        let cx = ax as i32 + dx * layer;
        let cy = ay as i32 + dy * layer;
        let half = layer - 1; // width 1,3,5...
        for w in -half..=half {
            let x = cx + px * w;
            let y = cy + py * w;
            if x >= 0 && y >= 0 && (x as usize) < MAP_COLS && (y as usize) < MAP_ROWS {
                out.push((x as usize, y as usize));
            }
        }
    }
    out
}

pub fn circle_cells(cx: usize, cy: usize, radius: f32) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let r = radius.ceil() as i32;
    for dy in -r..=r {
        for dx in -r..=r {
            if (dx * dx + dy * dy) as f32 <= radius * radius {
                let x = cx as i32 + dx;
                let y = cy as i32 + dy;
                if x >= 0 && y >= 0 && (x as usize) < MAP_COLS && (y as usize) < MAP_ROWS {
                    out.push((x as usize, y as usize));
                }
            }
        }
    }
    out
}

pub fn monsters_in_cells(monsters: &[Actor], cells: &[(usize, usize)]) -> Vec<usize> {
    let set: std::collections::HashSet<_> = cells.iter().copied().collect();
    monsters
        .iter()
        .enumerate()
        .filter(|(_, m)| m.alive)
        .filter(|(_, m)| {
            let (x, y) = m.foot_cell();
            set.contains(&(x, y))
        })
        .map(|(i, _)| i)
        .collect()
}

pub fn try_spend_mana(player: &mut Actor, spell: &SpellDef) -> Result<i32, &'static str> {
    match spell.mana {
        ManaCost::C => {
            // Channel: require at least 1 mana to start; drain handled in tick.
            if player.mana < player.level.max(1) {
                return Err("Not enough mana to channel.");
            }
            Ok(0)
        }
        _ => {
            let Some(cost) = mana_cost_amount(spell, player.level, player.attrs.magic, player.mana)
            else {
                return Err("Invalid mana cost.");
            };
            if cost <= 0 && !matches!(spell.mana, ManaCost::D) {
                return Err("Mana cost invalid.");
            }
            if player.mana < cost {
                return Err("Not enough mana.");
            }
            player.mana -= cost;
            Ok(cost)
        }
    }
}

pub fn apply_anim(target: &mut Actor, spell: &SpellDef, dur: f32) {
    match spell.anim {
        AnimMode::A | AnimMode::E => {
            target.anim_alt_timer = 0.0;
            target.anim_alt_on = true;
            // alternate / solid colour driven by burning/frozen/status paint in draw
        }
        AnimMode::B => {
            target.apply_spin(dur);
        }
        AnimMode::C => {
            target.anim_alt_timer = 0.0;
            target.anim_alt_on = true;
        }
        AnimMode::D => {}
        AnimMode::F => {
            target.anim_flash_timer = 1.0;
        }
    }
}

pub struct CastContext<'a> {
    pub map: &'a GameMap,
    pub magic: &'a mut MagicWorld,
    pub player: &'a mut Actor,
    pub monsters: &'a mut [Actor],
    pub spell: &'a SpellDef,
}

pub struct CastResult {
    pub log: Vec<String>,
    pub flash: Option<(f32, (u8, u8, u8))>,
    pub kills: Vec<usize>,
}

pub fn resolve_cast(ctx: &mut CastContext<'_>) -> CastResult {
    let mut log = Vec::new();
    let mut flash = None;
    let mut kills = Vec::new();
    let magic_attr = ctx.player.attrs.magic.max(1);
    let dur = duration_secs(ctx.spell.duration, magic_attr);
    let dps = damage_per_sec(ctx.spell.damage, magic_attr, ctx.map.zone_level) as f32;
    let range = range_cells(ctx.spell.range, magic_attr);
    let (px, py) = ctx.player.foot_cell();
    let (pr, pg, pb) = anim_colour_rgb(ctx.spell.colour);

    let target_idx = ctx
        .player
        .target
        .filter(|i| *i < ctx.monsters.len() && ctx.monsters[*i].alive);

    let need_actor = matches!(
        ctx.spell.origin,
        OriginMode::C
    ) || matches!(
        ctx.spell.effect,
        SpellEffectKind::Fire
            | SpellEffectKind::Frost
            | SpellEffectKind::Spin
            | SpellEffectKind::Push
            | SpellEffectKind::Accelerate
            | SpellEffectKind::Slow
            | SpellEffectKind::Shield
            | SpellEffectKind::MagicLock
    );

    if need_actor && target_idx.is_none() && !matches!(ctx.spell.effect, SpellEffectKind::Shield | SpellEffectKind::Accelerate | SpellEffectKind::MagicLock) {
        // Shield/Accelerate can self-target if no target
        if !matches!(
            ctx.spell.effect,
            SpellEffectKind::Shield | SpellEffectKind::Accelerate
        ) {
            log.push("Select a target (Tab) to cast.".into());
            return CastResult { log, flash, kills };
        }
    }

    // Range check for actor-targeted
    if let Some(ti) = target_idx {
        let (tx, ty) = ctx.monsters[ti].foot_cell();
        if matches!(ctx.spell.range, RangeMode::A | RangeMode::B) {
            if cell_dist(px, py, tx, ty) > range || !has_los(ctx.map, px, py, tx, ty) {
                log.push("Target out of spell range / LOS.".into());
                return CastResult { log, flash, kills };
            }
        }
    }

    match ctx.spell.effect {
        SpellEffectKind::SenseMagic => {
            ctx.magic.zone_effects.push(ZoneEffect {
                kind: ZoneEffectKind::SenseMagic,
                timer: dur,
                caster_is_player: true,
            });
            // mark any locked / enchanted cells as blinkable
            log.push(format!(
                "{} senses magic for {:.0}s — enchanted things blink.",
                ctx.player.name, dur
            ));
            flash = Some((0.35, (pr, pg, pb)));
        }
        SpellEffectKind::MagicLock => {
            // Lock nearest hut door / shop cell near target or caster
            let (tx, ty) = if let Some(ti) = target_idx {
                ctx.monsters[ti].foot_cell()
            } else {
                (px, py)
            };
            let mut locked = None;
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let x = tx as i32 + dx;
                    let y = ty as i32 + dy;
                    if x < 0 || y < 0 {
                        continue;
                    }
                    let (ux, uy) = (x as usize, y as usize);
                    if ux >= MAP_COLS || uy >= MAP_ROWS {
                        continue;
                    }
                    let t = ctx.map.get(ux, uy);
                    if matches!(
                        t,
                        crate::map::Terrain::HutFloor
                            | crate::map::Terrain::Shop
                            | crate::map::Terrain::HutWall
                    ) {
                        locked = Some((ux, uy));
                        break;
                    }
                }
                if locked.is_some() {
                    break;
                }
            }
            if let Some(cell) = locked {
                if !ctx.magic.locked_cells.contains(&cell) {
                    ctx.magic.locked_cells.push(cell);
                }
                ctx.magic.enchanted_cells.push(cell);
                log.push(format!(
                    "Magic lock seals ({},{}) for {:.0}s (soft door stub).",
                    cell.0, cell.1, dur
                ));
            } else {
                log.push("No lockable door/chest nearby.".into());
            }
            flash = Some((0.25, (pr, pg, pb)));
        }
        SpellEffectKind::Fire => {
            let Some(ti) = target_idx else {
                log.push("Select a target (Tab) to cast.".into());
                return CastResult { log, flash, kills };
            };
            ctx.monsters[ti].apply_burn(dur, dps);
            apply_anim(&mut ctx.monsters[ti], ctx.spell, dur);
            log.push(format!(
                "{} ignites {} ({:.0} dps, {:.0}s).",
                ctx.player.name, ctx.monsters[ti].name, dps, dur
            ));
            flash = Some((0.3, (pr, pg, pb)));
        }
        SpellEffectKind::Frost => {
            let Some(ti) = target_idx else {
                log.push("Select a target (Tab) to cast.".into());
                return CastResult { log, flash, kills };
            };
            ctx.monsters[ti].apply_freeze(dur);
            apply_anim(&mut ctx.monsters[ti], ctx.spell, dur);
            log.push(format!(
                "{} freezes {} for {:.0}s.",
                ctx.player.name, ctx.monsters[ti].name, dur
            ));
            flash = Some((0.3, (pr, pg, pb)));
        }
        SpellEffectKind::Spin => {
            let Some(ti) = target_idx else {
                log.push("Select a target (Tab) to cast.".into());
                return CastResult { log, flash, kills };
            };
            ctx.monsters[ti].apply_spin(dur);
            log.push(format!(
                "{} spins {} for {:.0}s.",
                ctx.player.name, ctx.monsters[ti].name, dur
            ));
            flash = Some((0.25, (200, 200, 200)));
        }
        SpellEffectKind::Push => {
            let Some(ti) = target_idx else {
                log.push("Select a target (Tab) to cast.".into());
                return CastResult { log, flash, kills };
            };
            let dx = ctx.monsters[ti].x - ctx.player.x;
            let dy = ctx.monsters[ti].y - ctx.player.y;
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let cells_per_sec = magic_attr as f32;
            let spd = cells_per_sec * CELL_W; // px/s along primary axis approx
            ctx.monsters[ti].push_vx = dx / len * spd;
            ctx.monsters[ti].push_vy = dy / len * spd;
            log.push(format!(
                "{} pushes {} away.",
                ctx.player.name, ctx.monsters[ti].name
            ));
            flash = Some((0.2, (220, 220, 255)));
        }
        SpellEffectKind::Accelerate => {
            let magic = magic_attr;
            if let Some(ti) = target_idx {
                ctx.monsters[ti].apply_speed_mod(magic, dur);
                apply_anim(&mut ctx.monsters[ti], ctx.spell, dur);
                log.push(format!(
                    "{} accelerates {} (+{} Speed, {:.0}s).",
                    ctx.player.name, ctx.monsters[ti].name, magic, dur
                ));
            } else {
                ctx.player.apply_speed_mod(magic, dur);
                apply_anim(ctx.player, ctx.spell, dur);
                log.push(format!(
                    "{} accelerates (+{} Speed, {:.0}s).",
                    ctx.player.name, magic, dur
                ));
            }
            flash = Some((0.25, (pr, pg, pb)));
        }
        SpellEffectKind::Slow => {
            let Some(ti) = target_idx else {
                log.push("Select a target (Tab) to cast.".into());
                return CastResult { log, flash, kills };
            };
            ctx.monsters[ti].apply_speed_mod(-magic_attr, dur);
            log.push(format!(
                "{} slows {} (-{} Speed, {:.0}s).",
                ctx.player.name, ctx.monsters[ti].name, magic_attr, dur
            ));
            flash = Some((0.25, (160, 160, 200)));
        }
        SpellEffectKind::Firebomb => {
            let (tx, ty) = if let Some(ti) = target_idx {
                ctx.monsters[ti].foot_cell()
            } else {
                // aim forward a few cells
                ((px + range as usize).min(MAP_COLS - 1), py)
            };
            let cells = line_cells(px, py, tx, ty, range as i32);
            let hit = monsters_in_cells(ctx.monsters, &cells);
            for ti in hit {
                ctx.monsters[ti].apply_burn(dur, dps);
                apply_anim(&mut ctx.monsters[ti], ctx.spell, dur);
                log.push(format!("Firebomb scorches {}.", ctx.monsters[ti].name));
            }
            if log.is_empty() {
                log.push("Firebomb races along the line — nobody hit.".into());
            }
            flash = Some((0.4, (pr, pg, pb)));
        }
        SpellEffectKind::IceBlast => {
            let (tx, ty) = if let Some(ti) = target_idx {
                ctx.monsters[ti].foot_cell()
            } else {
                (px.saturating_add(3).min(MAP_COLS - 1), py)
            };
            let cells = cone_cells(px, py, tx, ty, magic_attr.min(20));
            let hit = monsters_in_cells(ctx.monsters, &cells);
            for ti in hit {
                ctx.monsters[ti].apply_freeze(dur);
                apply_anim(&mut ctx.monsters[ti], ctx.spell, dur);
                log.push(format!("Ice blast freezes {}.", ctx.monsters[ti].name));
            }
            if log.iter().all(|l| !l.contains("freezes")) {
                log.push("Ice blast cone finds no foes.".into());
            }
            flash = Some((0.4, (pr, pg, pb)));
        }
        SpellEffectKind::Lightning => {
            let Some(ti) = target_idx else {
                log.push("Select a target (Tab) to cast.".into());
                return CastResult { log, flash, kills };
            };
            let (tx, ty) = ctx.monsters[ti].foot_cell();
            let cells = line_cells(px, py, tx, ty, range as i32);
            let hit = monsters_in_cells(ctx.monsters, &cells);
            let burst = (dps * dur).round().max(1.0) as i32;
            for hi in hit {
                apply_damage(&mut ctx.monsters[hi], burst);
                apply_anim(&mut ctx.monsters[hi], ctx.spell, dur);
                log.push(format!(
                    "Lightning strikes {} for {}.",
                    ctx.monsters[hi].name, burst
                ));
                if !ctx.monsters[hi].alive {
                    kills.push(hi);
                }
            }
            flash = Some((0.35, (pr, pg, pb)));
        }
        SpellEffectKind::Shield => {
            let sh = magic_attr;
            if let Some(ti) = target_idx {
                ctx.monsters[ti].shield = sh;
                ctx.monsters[ti].shield_timer = dur;
                apply_anim(&mut ctx.monsters[ti], ctx.spell, dur);
                log.push(format!(
                    "Shield on {} ({}, {:.0}s).",
                    ctx.monsters[ti].name, sh, dur
                ));
            } else {
                ctx.player.shield = sh;
                ctx.player.shield_timer = dur;
                apply_anim(ctx.player, ctx.spell, dur);
                log.push(format!("Shield up ({}, {:.0}s).", sh, dur));
            }
            flash = Some((0.3, (180, 220, 255)));
        }
        SpellEffectKind::Scattershot => {
            let cells = circle_cells(px, py, range);
            let hit = monsters_in_cells(ctx.monsters, &cells);
            if hit.is_empty() {
                log.push("Scattershot finds no enemies in range.".into());
            }
            for ti in hit {
                ctx.monsters[ti].apply_burn(dur, dps);
                apply_anim(&mut ctx.monsters[ti], ctx.spell, dur);
                // also instant poke
                let poke = dps.round().max(1.0) as i32;
                apply_damage(&mut ctx.monsters[ti], poke);
                log.push(format!(
                    "Dart hits {} ({} + burn).",
                    ctx.monsters[ti].name, poke
                ));
                if !ctx.monsters[ti].alive {
                    kills.push(ti);
                }
            }
            flash = Some((0.5, (pr, pg, pb)));
        }
        SpellEffectKind::IceAge => {
            ctx.magic.zone_effects.push(ZoneEffect {
                kind: ZoneEffectKind::IceAge,
                timer: dur,
                caster_is_player: true,
            });
            for m in ctx.monsters.iter_mut() {
                if m.alive {
                    m.apply_freeze(dur);
                    apply_anim(m, ctx.spell, dur);
                }
            }
            log.push(format!(
                "Ice age freezes the zone ({:.0}s) — caster exempt.",
                dur
            ));
            flash = Some((0.8, (pr, pg, pb)));
        }
        SpellEffectKind::Nightfall => {
            if ctx.magic.has_dawn_silence() {
                log.push("Dawn still holds — Nightfall fails.".into());
            } else {
                ctx.magic.zone_effects.push(ZoneEffect {
                    kind: ZoneEffectKind::Nightfall,
                    timer: dur,
                    caster_is_player: true,
                });
                log.push(format!(
                    "Nightfall blacks out the zone ({:.0}s) — only you see.",
                    dur
                ));
                flash = Some((0.6, (pr, pg, pb)));
            }
        }
        SpellEffectKind::Dawn => {
            ctx.magic.dispel_darkness();
            // clear blink/conceal anims on monsters
            for m in ctx.monsters.iter_mut() {
                m.anim_alt_on = false;
                m.anim_alt_timer = 0.0;
                m.anim_flash_timer = 1.0;
            }
            ctx.player.anim_flash_timer = 1.0;
            ctx.magic.zone_effects.push(ZoneEffect {
                kind: ZoneEffectKind::DawnSilence,
                timer: dur,
                caster_is_player: true,
            });
            log.push(format!(
                "Dawn dispels darkness ({:.0}s silence vs new night).",
                dur
            ));
            flash = Some((1.0, (pr, pg, pb)));
        }
        SpellEffectKind::Firestorm => {
            ctx.magic.zone_effects.push(ZoneEffect {
                kind: ZoneEffectKind::Firestorm { dps },
                timer: dur,
                caster_is_player: true,
            });
            for m in ctx.monsters.iter_mut() {
                if m.alive {
                    m.apply_burn(dur, dps);
                    apply_anim(m, ctx.spell, dur);
                }
            }
            log.push(format!(
                "Firestorm rains ({:.0} dps, {:.0}s) — caster safe.",
                dps, dur
            ));
            flash = Some((0.7, (pr, pg, pb)));
        }
        SpellEffectKind::Curse => {
            // Soft gap: party stub — all monsters cursed; caster exempt
            for m in ctx.monsters.iter_mut() {
                if m.alive {
                    m.apply_attr_mod(-magic_attr, dur);
                    apply_anim(m, ctx.spell, dur);
                    if dps > 0.0 {
                        m.apply_burn(dur, dps);
                    }
                }
            }
            log.push(format!(
                "Curse grips the zone (-{} attrs, {:.0}s). Party stub: foes only.",
                magic_attr, dur
            ));
            flash = Some((0.6, (pr, pg, pb)));
        }
        SpellEffectKind::Benediction => {
            // Soft gap: no party system — buff caster only
            ctx.player.apply_attr_mod(magic_attr, dur);
            apply_anim(ctx.player, ctx.spell, dur);
            log.push(format!(
                "Benediction (+{} attrs, {:.0}s). Soft gap: caster only (no party yet).",
                magic_attr, dur
            ));
            flash = Some((0.6, (pr, pg, pb)));
        }
    }

    let _ = (ShapeMode::A, CELL_H); // keep imports meaningful for shapes already used
    CastResult { log, flash, kills }
}

/// Apply push motion one frame; stops on blocked terrain / actors.
/// When `monster` is true, settlement/safe tiles also block (pass 14).
pub fn tick_push(map: &GameMap, actor: &mut Actor, others: &[(f32, f32)], dt: f32, monster: bool) {
    if actor.push_vx.abs() < 0.01 && actor.push_vy.abs() < 0.01 {
        actor.push_vx = 0.0;
        actor.push_vy = 0.0;
        return;
    }
    let (nx, ny) = if monster {
        map.try_move_monster(actor.x, actor.y, actor.push_vx * dt, actor.push_vy * dt)
    } else {
        map.try_move_actor(actor.x, actor.y, actor.push_vx * dt, actor.push_vy * dt)
    };
    let moved = (nx - actor.x).abs() > 0.01 || (ny - actor.y).abs() > 0.01;
    // collide with other actors
    let mut blocked_actor = false;
    for (ox, oy) in others {
        let ddx = nx - ox;
        let ddy = ny - oy;
        if (ddx * ddx + ddy * ddy).sqrt() < CELL_W * 0.9 {
            blocked_actor = true;
            break;
        }
    }
    if !moved || blocked_actor {
        actor.push_vx = 0.0;
        actor.push_vy = 0.0;
    } else {
        actor.x = nx;
        actor.y = ny;
    }
}
