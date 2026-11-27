# Build Notes — Pass 4 (Wild Spawns + Wander AI)

## Summary
Wild monsters now spawn over time on the open map, wander when idle, and attack when they spot the player. Cap is 10 living monsters per map.

## Spawning
- Every **2 real minutes** (`spawn_timer` accumulates `get_frame_time()`), try to spawn one monster.
- Skip if the current map already has **10 or more** living monsters.
- Pick a **random walkable** tile that is **not** inside a hut, village, or town (`Map::random_wild_spawn` rejects settlement/safe tiles).
- Level and stats come from existing monster templates scaled to the map level (`spawn_monster_at` / `Actor::new_monster` with zone level).

## AI
- With **no attack target**, monsters **wander**: random heading on a timer (`wander_timer` / `wander_dx` / `wander_dy` on `Character`).
- When vision / hostility rules find a valid target (player on sight + LOS), existing chase + melee attack behaviour runs unchanged.

## Demo
```
quest_through_eldermere.exe --demo-screenshot media\pass4-spawns.png --demo-mode spawns
```
Pre-places several wild monsters for a quick visual check (does not wait the full 2-minute timer).

## Build
- `cargo build --release` — OK
- Installer: same Inno packaging path as prior passes when packaging for download (v1.0).