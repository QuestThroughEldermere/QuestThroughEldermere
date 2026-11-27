# Build notes — pass 2 (QTE-5 + QTE-6)

**Date:** 2026-11-25 (Australia/Sydney)  
**Path:** `C:\xampp\htdocs\QuestThroughEldermere`  
**Spec:** `docs/design-content-pass2.md` + updated `docs/design-lock.md`

## QTE-5

- **Memory fog:** explored tiles stay dimly visible; monsters/NPCs only drawn in current FOV.
- **Circular FOV:** cell size **10×10** (was 8×16) so Euclidean vision is round on screen.
- **Window:** `window_resizable: true` — native minimize/maximize/restore. Logical canvas 2100×780 letterboxed/scaled into the client area.

## QTE-6

- Mechanical **armour** (Light/Medium/Heavy + materials); AR reduces damage; rare 1% monster-skin specials.
- Weapons Name A/B; rare 1% specials (extra dmg, vs-type, Fire/Frost proc, lifesteal, stun, crit, chain).
- **Settlements:** hut every map; village every 5th level; town every 20th. Safe floors block combat.
- **Day/night:** wall-clock hours alternate; night vision 30% (Ork 60%); torch/fire doubles.
- Improved ASCII portraits; independent monster drop table (gold/weapon/armour/objects/rares/meat).

## Launch

```bat
cd C:\xampp\htdocs\QuestThroughEldermere
cargo run --release
```

Demos:
```bat
cargo run --release -- --demo-screenshot media\pass2-fog.png --demo-mode fog
cargo run --release -- --demo-screenshot media\pass2-settlement.png --demo-mode village
```

Installer: `dist\QuestThroughEldermere-Setup-v1.0.exe`  
Portable: `dist\QuestThroughEldermere-portable\`

## Screenshots

- `media/pass2-fog.png` — circular FOV + dim explored memory + hidden out-of-sight monster
- `media/pass2-settlement.png` — Village L5 hut/shops/farms
- `media/pass2-play.png` — letterboxed play view (maximize scales this canvas)

## Gaps

- Shop buy UI is stub (tiles exist; stock/rare 10% day refresh logged).
- Maximize demo is letterbox proof (resizable chrome enabled); not a separate OS-maximized capture.
- Town rare inventory generation is day-id gated message; full shop inventory UI later.
- Armor attr bonus from rares not yet applied to AttrBlock (vision/resist/AR are).