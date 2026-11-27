# Build notes — Pass 12 documentation (QTE-18)

**When:** 2026-11-26 (Australia/Sydney)  
**Tree:** `C:\xampp\htdocs\QuestThroughEldermere`  
**Branch:** `cursor/pass12-docs-70de`  
**Design:** `docs/design-pass12-documentation.md`

## Documentation files written

Primary folder: `C:\xampp\htdocs\QuestThroughEldermere\documentation\`

- `00-index.md` — Quest Through Eldermere — Documentation
- `01-getting-started.md` — Getting started
- `02-install-setup.md` — Install and setup
- `03-character-creation.md` — Character creation
- `04-combat.md` — Combat
- `05-equipment-hud.md` — Equipment and HUD
- `06-day-night-rest-sleep.md` — Day, night, rest, and sleep
- `07-magic.md` — Magic
- `08-exploration-shops.md` — Exploration and shops
- `09-saving.md` — Saving and quitting
- `10-controls.md` — Controls

## In-game menu

- **Title screen:** press **D** → Documentation topic list.
- **Game menu (Esc):** press **D** → same Documentation screen (returns to menu on Esc).
- **Up/Down** select topic, **Enter** read, **Esc** back / leave.
- Loader: `src/helpdocs.rs` reads `documentation/*.md` next to the executable (with dev-path fallbacks).

## Also

- `design-lock.md` updated (store + project).
- Inno Setup copies `documentation\*` into the install folder.
- Portable refresh includes `documentation\`.
- Demo: `--demo-mode docs --demo-screenshot ...`

## Soft gaps

- Docs are plain-text markdown rendered simply (tables flattened; no rich formatting).
- Title has no separate “menu item row” UI — **D** is the Documentation entry (same for pause menu).
