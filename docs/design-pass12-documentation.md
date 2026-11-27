# Pass 12 — Gameplay documentation (English only)

Locked from user prompt 2026-11-26 + project documentation rules.

## Deliverables
1. Create a **`documentation/`** folder in the game tree: `C:\xampp\htdocs\QuestThroughEldermere\documentation\`
2. Populate with **plain English** gameplay documentation (English only — no language packs).
3. Include **installation / setup** instructions.
4. In-game navigation: a **Documentation** menu item that opens/reads these docs (title screen and/or pause/menu as fits existing UI).

## Content to cover (plain English)
- What the game is / how to start
- Installation and setup (portable + Setup v1.0 installer)
- Character creation (attrs, race Human +1, skills, HP/mana)
- Movement, targeting, combat
- Equipment (RH weapon / LH light), backpack, HUD (HP/MP/XP)
- Day/night, safe zones, Rest (R), Sleep until morning (Backspace)
- Magic: casting keys, mana costs A–D summary, spell list by bracket (high level), regen
- Exploration: fog/FOV, settlements, shops (K buy spell), monsters/spawns
- Saving / quitting if present
- Controls reference

## Tone
Plain English, short sentences, player-facing. No jargon walls. Not developer design-lock dumps.

## Also
- Mirror a short index into the agent store under `docs/` only if useful as a report pointer; primary docs live in project `documentation/`.
- Write `docs/build-notes-pass12-documentation.md` in the agent store.
- Update design-lock.md; rebuild release if menu wiring needs a binary update.
- Branch `cursor/pass12-docs-<shortid>`.
