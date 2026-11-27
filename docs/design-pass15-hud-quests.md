# Pass 15 — HUD layout + settlement quests

Locked from user prompt 2026-11-27.

## HUD

1. **Smaller portrait** — reduce so it does **not overlap the map**.
2. **Under the portrait** (left column), list one item per line:
   - Player character name
   - Race
   - Level
   - Attributes (each attribute on its own line, or clearly listed — prefer one attr per line if space allows; at minimum attributes as a clear block with one line each)
   - Skills (one skill per line)
   - Equipped gear (one item per line)
3. **Remove the text from the top of the screen** (the old top status strip: Lv/XP/attrs/RH/LH/location etc.). Stats now live under the portrait / bars only.
4. **HP, mana, XP bars** → **top right, outside the map**, stacked with **vertical alignment** (one under another).

Keep `Map level: N` on the map (top-right of map) from pass 14 unless it conflicts; if top-right outside-map is bars, place map level so both remain readable (e.g. map-corner label stays on the map frame).

## Quests

- In **each hut**: an NPC who gives quests.
- **Each NPC in villages and towns** can also give quests.
- Quest randomly selected from:

| Type | Description |
|------|-------------|
| Slay 5 | Slay 5 monsters |
| Slay 10 | Slay 10 monsters |
| Collect 5 | Collect 5 of a random resource type (herb, flower, wood, metal, etc.); place that many around the map when accepted |
| Collect 10 | Collect 10 of a random resource type; place when accepted |
| Find item | Find a lost personal item; place randomly on map when accepted |
| Escort | Find lost NPC (untargetable by monsters); escort back to quest giver; when in sight, lost person follows player |
| Explore | Explore entire map (all tiles explored/visible once) |

### Rewards (extra XP)
XP equivalent to killing N monsters **at that map level** (use existing kill XP formula for that map level):

| Quest | Reward XP ≈ |
|-------|-------------|
| Slay 5 | 5 monster kills at map level |
| Slay 10 | 10 monster kills at map level |
| Collect 5 | 5 monster kills at map level |
| Collect 10 | 10 monster kills at map level |
| Find item | 5 monster kills at map level |
| Escort | 5 monster kills at map level |
| Explore map | 5 monster kills at map level |

### Interaction
- Talk/accept/turn-in via existing NPC interact key if present; otherwise pick a clear key (document it).
- Track active quest progress; complete near quest giver for reward.
- Soft: one active quest at a time is OK unless easy to support more.

## Deliverables
- `C:\xampp\htdocs\QuestThroughEldermere`
- Update design-lock.md + player documentation briefly
- `docs/docs/build-notes-pass15-hud-quests.md`
- Demo `media/pass15-hud-quests-demo.png`
- Rebuild portable; branch `cursor/pass15-hud-quests-<shortid>`
