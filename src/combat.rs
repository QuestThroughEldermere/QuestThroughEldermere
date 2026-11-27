use crate::armour::ArmourItem;
use crate::attrs::attack_interval_secs;
use crate::character::Actor;
use crate::constants::bracket_bonus;
use crate::map::{cell_dist, has_los, GameMap};
use crate::skills::{skill_check, SkillId};
use crate::weapons::{find_weapon, weapon_range_cells, DamageType, WeaponSkill, WeaponSpecial};

pub struct AttackResult {
    pub hit: bool,
    pub damage: i32,
    pub log: String,
    pub proc_fire: bool,
    pub proc_frost: bool,
    pub lifesteal: i32,
}

pub fn try_attack(
    attacker: &Actor,
    defender: &Actor,
    map: &GameMap,
    weapon_map_level: i32,
    weapon_special: Option<&WeaponSpecial>,
    defender_armour: Option<&ArmourItem>,
    damage_type: DamageType,
) -> AttackResult {
    let (ax, ay) = attacker.foot_cell();
    let (dx, dy) = defender.foot_cell();
    if !has_los(map, ax, ay, dx, dy) {
        return AttackResult {
            hit: false,
            damage: 0,
            log: "No line of sight.".into(),
            proc_fire: false,
            proc_frost: false,
            lifesteal: 0,
        };
    }

    let (skill, range, score) = if let Some(wid) = &attacker.equipped_right {
        if let Some(def) = find_weapon(wid) {
            let r = weapon_range_cells(def, attacker.attrs.strength);
            let sk = match def.skill {
                WeaponSkill::Melee => SkillId::Melee,
                WeaponSkill::Ranged => SkillId::Ranged,
            };
            (sk, r, weapon_map_level)
        } else {
            (SkillId::Melee, 1.6, 0)
        }
    } else {
        (SkillId::Melee, 1.6, 0)
    };

    let dist = cell_dist(ax, ay, dx, dy);
    if dist > range {
        return AttackResult {
            hit: false,
            damage: 0,
            log: "Out of range.".into(),
            proc_fire: false,
            proc_frost: false,
            lifesteal: 0,
        };
    }

    let attr = match skill {
        SkillId::Ranged => attacker.attrs.dexterity,
        _ => attacker.attrs.strength,
    };
    let hit = skill_check(attr, attacker.skills.level(skill));
    if !hit {
        return AttackResult {
            hit: false,
            damage: 0,
            log: format!("{} misses {}.", attacker.name, defender.name),
            proc_fire: false,
            proc_frost: false,
            lifesteal: 0,
        };
    }

    let mut damage = attacker.attrs.strength + score;
    let mut proc_fire = false;
    let mut proc_frost = false;
    let mut lifesteal = 0;
    let bb = bracket_bonus(weapon_map_level.max(1));

    if let Some(spec) = weapon_special {
        match spec {
            WeaponSpecial::ExtraDamage => damage += bb,
            WeaponSpecial::ExtraVsType { monster_tag } => {
                if !defender.is_player
                    && defender
                        .name
                        .to_lowercase()
                        .contains(&monster_tag.to_lowercase())
                {
                    damage += bb;
                } else if monster_tag == "humanoid" && !defender.is_player {
                    damage += bb;
                }
            }
            WeaponSpecial::ProcFire => {
                if fastrand::u8(1..=100) <= 20 {
                    proc_fire = true;
                    damage += 3 + bb;
                }
            }
            WeaponSpecial::ProcFrost => {
                if fastrand::u8(1..=100) <= 20 {
                    proc_frost = true;
                    damage += 2 + bb;
                }
            }
            WeaponSpecial::Lifesteal => {
                lifesteal = (damage / 4).max(1);
            }
            WeaponSpecial::StunChance => {
                // Flavor in log; no stun state yet beyond message
            }
            WeaponSpecial::CritBoost => {
                if fastrand::u8(1..=100) <= 15 {
                    damage *= 2;
                }
            }
            WeaponSpecial::ChainLightning => {
                if fastrand::u8(1..=100) <= 10 {
                    damage += bb * 2;
                }
            }
        }
    }

    // Armour reduction
    let mut ar = 0;
    let mut resist = 0;
    if let Some(arm) = defender_armour {
        ar = arm.armour_rating();
        resist = arm.resist_vs(damage_type);
    }
    let mitigated = (damage - ar - resist).max(1);

    let mut log = format!(
        "{} hits {} for {} (Str+score {}, AR {}, resist {}).",
        attacker.name, defender.name, mitigated, damage, ar, resist
    );
    if proc_fire {
        log.push_str(" [Fire!]");
    }
    if proc_frost {
        log.push_str(" [Frost!]");
    }

    AttackResult {
        hit: true,
        damage: mitigated,
        log,
        proc_fire,
        proc_frost,
        lifesteal,
    }
}

pub fn in_weapon_range(attacker: &Actor, defender: &Actor) -> bool {
    let (ax, ay) = attacker.foot_cell();
    let (dx, dy) = defender.foot_cell();
    let range = if let Some(wid) = &attacker.equipped_right {
        find_weapon(wid)
            .map(|d| weapon_range_cells(d, attacker.attrs.strength))
            .unwrap_or(1.6)
    } else {
        1.6
    };
    cell_dist(ax, ay, dx, dy) <= range
}

pub fn can_auto_attack(attacker: &Actor, defender: &Actor, map: &GameMap) -> bool {
    if !attacker.alive || !defender.alive {
        return false;
    }
    // No combat in safe settlement tiles
    let (dx, dy) = defender.foot_cell();
    if map.get(dx, dy).is_safe() {
        return false;
    }
    let (ax, ay) = attacker.foot_cell();
    if map.get(ax, ay).is_safe() {
        return false;
    }
    if !has_los(map, ax, ay, dx, dy) {
        return false;
    }
    in_weapon_range(attacker, defender)
}

pub fn tick_cooldown(actor: &mut Actor, dt: f32) {
    if actor.attack_cooldown > 0.0 {
        actor.attack_cooldown = (actor.attack_cooldown - dt).max(0.0);
    }
}

pub fn ready_to_attack(actor: &Actor) -> bool {
    actor.attack_cooldown <= 0.0
}

pub fn reset_cooldown(actor: &mut Actor) {
    actor.attack_cooldown = attack_interval_secs(actor.attrs.speed);
}

pub fn apply_damage(defender: &mut Actor, damage: i32) {
    let mut dmg = damage;
    if defender.shield > 0 {
        let absorb = defender.shield.min(dmg);
        defender.shield -= absorb;
        dmg -= absorb;
        if defender.shield <= 0 {
            defender.shield = 0;
            defender.shield_timer = 0.0;
        }
    }
    defender.hp -= dmg;
    if defender.hp <= 0 {
        defender.hp = 0;
        defender.alive = false;
    }
}

pub fn kill_xp(monster_level: i32) -> i32 {
    let ml = monster_level.max(1);
    ml + fastrand::i32(0..=ml)
}