# Pass 13 — Fresh maps + spawn timer fix

Locked from user report 2026-11-27.

## Problem
1. Maps feel identical — entering a new map appears to reuse/copy another map instead of generating a fresh one.
2. Monster spawning each minute appears broken (design: 5 on enter, +1/min, max 10).

## Requirements
1. **Fresh generation:** When the player enters a map that has not been generated yet, generate it fresh (unique layout for that map/zone identity). Do not copy tiles from another map.
2. **Preferred approach (if cleaner):** When the player starts/enters map N, generate (or ensure) adjacent maps around N so neighbors exist and are distinct. Still each map must be independently generated from its own seed/coords — never clone map N's grid into adjacent maps.
3. Persist visited/generated maps so returning to a map keeps that map's layout (unless current save design already regenerates every visit — prefer generate-once per world seed + map id).
4. **Fix spawn timer:** Diagnose why +1 monster per minute is not firing; restore: 5 on enter, +1 each minute while on map, cap 10. Confirm timer runs during play (not paused/menu) and resets appropriately on map change.

## Out of scope
- Redesigning settlement density / spell / HUD unless needed for map gen bugs.

## Deliverables
- Fix in `C:\xampp\htdocs\QuestThroughEldermere`
- Update design-lock.md
- Write `docs/docs/build-notes-pass13-maps-spawns.md` with root cause of both issues
- Demo evidence under store `media/pass13-maps-spawns-demo.png` if feasible
- Rebuild release; branch `cursor/pass13-maps-spawns-<shortid>`
