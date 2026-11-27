# Pass 14 — Monsters out of settlements + level-up Tab fix

Locked from user report 2026-11-27.

## Monsters and safe settlements
- Monsters **cannot enter** huts, villages, or towns.
- Block pathing/movement onto hut/village/town (and related settlement interior) tiles.
- Do not spawn monsters onto those tiles.
- If a monster somehow ends on a settlement tile, eject or refuse entry.

## Level-up screen Tab
- User report: **Tab** does not show the skills panel on the level-up screen.
- Diagnose and fix so Tab toggles/shows the skills panel as intended during level-up.
- Verify attribute vs skills panels both reachable with documented keys.

## Deliverables
- Fix on `C:\xampp\htdocs\QuestThroughEldermere`
- Update design-lock.md
- Write `docs/docs/build-notes-pass14-safezone-levelup.md` with root cause of Tab bug
- Demo under store `media/pass14-safezone-levelup-demo.png` if feasible
- Rebuild release/portable; branch `cursor/pass14-safezone-levelup-<shortid>`
