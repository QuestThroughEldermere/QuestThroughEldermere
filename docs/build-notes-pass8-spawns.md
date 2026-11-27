# Build Notes — Pass 8 (Spawn pacing)

## Rules
- On **entering a map** (`start_play`, zone `travel_exit`): spawn **5** wild monsters (walkable non-settlement tiles).
- Thereafter: spawn **+1 every 1 real minute** (`spawn_timer` = 60s).
- **Max 10** living monsters on the current map (skip when at cap).
- Log/demo copy updated from “+1 / 2 min” → “+1 / 1 min”.

## Build
`cargo build --release` — OK