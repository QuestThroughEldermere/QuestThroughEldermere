# Build Notes — Pass 9 (HP / Mana regeneration)

## Behaviour (player)
- **HP regen:** +1 while below max and alive. Interval = `max(0.05, 1.0 − Strength/100)`.
- **Mana regen:** +1 while below max and alive. Interval = `max(0.05, 1.0 − Magic/100)`.
- Examples: Strength/Magic 20 → 0.80s/tick; 80 → 0.20s/tick; 100 → 0.05s floor.
- Dead actors do not regenerate.

## Caps
- **Max HP** = `level + Strength` (unchanged).
- **Max mana** = `level + Magic` (mirrors HP formula).
- Alternative considered: `Magic × 2` — not used; kept parallel to HP for clarity.
- HUD blue bar shows `MP current/max` and shrinks with spend/regen (spend not wired yet).

## Attr interpretation
Default treats attributes as **percent-like 1–100** for the `/100` term (as specified). If attrs were meant as raw seconds subtracted (`1 − Magic` with a different scale), that would need a different formula — current default is the `/100` form.

## Code
- `attrs::regen_interval_secs`, `attrs::max_mana`
- `Actor::tick_regen` called from `tick_play`
- Rest / level-up refill mana to cap

## Build
`cargo build --release` — OK