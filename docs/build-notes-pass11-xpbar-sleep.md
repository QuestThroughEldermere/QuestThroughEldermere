# Build notes — Pass 11 XP bar + safe-zone sleep (QTE-17)

**When:** 2026-11-26 (Australia/Sydney)  
**Tree:** `C:\xampp\htdocs\QuestThroughEldermere`  
**Branch:** `cursor/pass11-xpbar-sleep-70de`  
**Design:** `docs/design-pass11-xpbar-sleep.md`

## Shipped

1. **XP bar** under the mana bar (HP → MP → XP), gold fill, `XP current/need` label — same size/chrome as HP/MP (`src/game.rs` draw_play).
2. **Backspace sleep** in safe zones (`Terrain::is_safe`: hut/village/town/shop/well/farm/firepit). Advances to next daylight phase via `timeofday::sleep_until_morning()` Day override until the next even local hour. Outside safe zones: "You can only sleep in a safe hut, village, or town."
3. **R rest** unchanged (heal, no time advance).
4. Demo: `--demo-mode xpbar` (or `sleep`) + `--demo-screenshot`.
5. Release + portable refreshed; installer if ISCC available.

## Controls

| Key | Action |
|-----|--------|
| (HUD) | HP / MP / XP bars top-centre |
| `Backspace` | Sleep until morning (safe only) |
| `R` | Rest HP/MP (safe only) |

## Soft gaps

- Day/night still keyed to **wall-clock local hour**; sleep forces Day visually/game-logic until the wake hour — it does not change the OS clock.
- Sleep does **not** auto-heal (use **R**); design only asked for time advance.
- Safe check uses existing `is_safe` (includes shop/well/farm/firepit), not only hut floor interiors.

## Verify

```
cargo build --release
.\target\release\quest_through_eldermere.exe --demo-mode xpbar --demo-screenshot media\pass11-xpbar-sleep-demo.png
```
