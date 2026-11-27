# Build notes — vertical slice 1 (v1.0)

**Date:** 2026-11-24 (Australia/Sydney)  
**Path:** `C:\xampp\htdocs\QuestThroughEldermere`  
**Stack:** Rust 1.93 + macroquad 0.4, Inno Setup 6

## Screenshot correction

The first `media/slice1-demo.png` was a **hand-made mock PNG**, not a live capture — that is why it looked like abstract bars/lines instead of Eldermere.

**Fixes:**
1. Brightened ASCII cell glyphs (open floor `.` was nearly invisible on near-black).
2. Added `--demo-screenshot <path>` which boots into play, freezes combat for the shot, optionally reveals the full 201x51 field, dumps `get_screen_data().export_png`, then exits.
3. Recaptured live PNG showing HUD, ASCII terrain, cyan player `@Y`, red Glade Raider `@O`.

## Launch / verify

```bat
cd C:\xampp\htdocs\QuestThroughEldermere
cargo run --release
```

Auto into world (fog on): `cargo run --release -- --demo-play`  
Proof shot: `cargo run --release -- --demo-screenshot media\slice1-demo.png`

Installer: `dist\QuestThroughEldermere-Setup-v1.0.exe`  
Portable: `dist\QuestThroughEldermere-portable\`

## Slice contents

Create 40/6 + Human+1; WASD diags; combat/XP/spells; backpack; Warhammer/Spear/Javelin; Ctrl+S saves; Inno single-folder.

## Gaps

Exit stubs; party/shops/crafting/armor/bestiary/spells 41-100 deferred; audio feature warn (procedural beeps still attempt load).