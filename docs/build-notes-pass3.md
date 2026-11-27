# Build notes — pass 3 (hands, backpack GUI, map aspect)

**Date:** 2026-11-25 (Australia/Sydney)
**Path:** `C:\xampp\htdocs\QuestThroughEldermere`

## Dual hands
- Right hand = weapon; left hand = torch/lamp (both at once).
- Night vision doubling uses left-hand light (T toggles; equip via backpack).
- HUD shows RH: / LH:; backpack panel shows the same.

## Backpack GUI
- Graphical slot grid (B). Bracket by player level: 12/20/30/42/60 (4x3 … 10x6).
- Click or Enter equip/unequip; bright yellow border on equipped slots. Stacks 99.

## Map aspect
- **160 x 90** cells at **10 x 10 px** = **1600 x 900** map (was 201 x 51 / 2010 x 510).
- Logical canvas 1920 x 1080; maximize/letterbox unchanged. Square cells keep FOV round.

## Launch
`
cd C:\xampp\htdocs\QuestThroughEldermere
cargo run --release
`
Demos:
`
cargo run --release -- --demo-screenshot media\pass3-backpack.png --demo-mode backpack
cargo run --release -- --demo-screenshot media\pass3-map.png --demo-mode play
`
Installer: dist\QuestThroughEldermere-Setup-v1.0.exe

## Screenshots
- media/pass3-backpack.png — GUI 4x3 + yellow equip borders + RH/LH
- media/pass3-map.png — 160x90 landscape map