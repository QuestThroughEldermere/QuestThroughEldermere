# Build notes — Pass 15 HUD + settlement quests (QTE-21)

**When:** 2026-11-27 (Australia/Sydney)  
**Tree:** `C:\xampp\htdocs\QuestThroughEldermere`  
**Branch:** `cursor/pass15-hud-quests-3546`  
**Design:** `docs/design-pass15-hud-quests.md`

## HUD

- Portrait shrinks to **128×128** in the left gutter (`PLAY_PORTRAIT`) so it no longer overlaps the map (`MAP_ORIGIN_X` = 160).
- Under portrait: name, race, level, 6 attributes, 13 skills, RH/LH/armour, gold, day part, quest status.
- Removed the top-of-screen status strip.
- HP/MP/XP are **vertical meters** (tall/thin) in the right gutter outside the map, side by side; fill grows bottom → top (not horizontal bars stacked under each other).
- `Map level: N` stays on the map’s top-right corner.
- `MAP_ORIGIN_Y` lowered to 16 (no top strip).

## Quests (`src/quests.rs`)

- Hut: one quest NPC; village/town: NPCs at shop tiles (all can offer).
- Types: Slay 5/10, Collect 5/10, Find item, Escort, Explore.
- Accept places collectibles / lost item / escort NPC as needed.
- Escort is not in the monster list (monsters cannot target them); follows when in sight.
- **E** = talk / accept / turn-in; **Shift+E** = abandon at giver.
- Reward: sum of N rolls of `kill_xp(zone_level)`.

## Demo

```
quest_through_eldermere.exe --demo-mode quests --demo-screenshot media\pass15-hud-quests-demo.png
```

## Build

`cargo build --release` — OK; portable refreshed.
