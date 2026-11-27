# Pass 11 — XP bar + safe-zone sleep

Locked from user prompt 2026-11-26.

## XP bar
- Display an experience bar with progress toward the next level.
- Place it **under the mana bar** (same HUD stack: HP, then MP, then XP).
- Show filled/current vs needed for next level (match existing HUD bar style).

## Safe-zone sleep
- When the player is in a **safe zone** (hut, village, or town), they may press **Backspace** to sleep until morning.
- Sleeping advances time to the start of the **daylight** phase (morning / day begins).
- Outside safe zones, Backspace does nothing for sleep (or show a brief message that you can only sleep in a safe place).
- Safe zones = hut, village, town tiles / settlement interiors as already modeled in the game.

## Out of scope
- No other HUD changes unless needed to fit the XP bar.
- Spell / combat changes not requested.
