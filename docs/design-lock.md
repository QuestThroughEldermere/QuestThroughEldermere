# Quest Through Eldermere — Design Lock

**Living lock file** for builders. Settled rules only; adjustables marked.  
**Companion analysis:** [`design-gap-analysis-v3.md`](./design-gap-analysis-v3.md) (current).  
**Content pass 2:** [`design-content-pass2.md`](./design-content-pass2.md).  
**Updated:** 2026-11-27 (Australia/Sydney) — pass 19 (license).

Admin/CSS/AD/login/My Profile/DB rules are **out of scope**. Product = local Windows-installable **Rust** game; ASCII look in a **pixel window** (not a terminal). Dev folder: `C:\xampp\htdocs\QuestThroughEldermere` (not the install target).

---

## Character creation

- **40** attribute points across **all six** attributes; **max 20** per attr at creation; start floors as implementer needs if unset (prefer all spendable from a documented base).
- **Human +1** extra attribute point at creation.
- **10** skill points at creation (bankable); cost to buy skill level N = **N²**.
- **Race starter skills are FREE** on top of the 10 (do not spend from the bank):
  - Dwarf → Metal smithing (canonical name; not "blacksmithing")
  - Elf → Ranged + Tracking
  - Ork → Physical Conditioning
  - Lizardfolk → Swimming + Tracking
- **Doc debt:** delete any CHARACTER CREATION text that says distribute **10 points among five attrs** (Strength/Dexterity/Speed/Brains/Magic). That paragraph is wrong.

## Progression

- On level-up: **+1** attribute point, **+1** skill point (player and monsters).
- **Kill XP** = `monster_level + random[0 .. monster_level]` (inclusive).
- **XP to next level (draft, adjustable):** `round(12 × ln(level + 1) + 8)` — see v3 table for levels 1–20.
- Quest / map-clear XP: later.

## Combat

- **HP** = level + Strength.
- **Mana** = level + Magic; spell costs per Mana A–D (pass 10).
- **HP regen:** +1 per tick; interval max(0.05, 1.0 − Strength/100) seconds (Strength treated as 1–100%). No regen while dead.
- **Mana regen:** +1 per tick; interval max(0.05, 1.0 − Magic/100) seconds. No regen while dead.
- **Hit damage** = Strength + weapon **damage score**; damage score = **map level** (find/buy/craft). **Same stack for ranged** (still Strength, not Dex).
- **Attack interval** = `max(0.2, (100 − Speed) / 100)` seconds (floor **0.2 s**).
- **Auto-attack:** while engaged and attackable, attack at max rate (Space spam also capped by interval).
- Weapon types **A crushing / B cutting / C piercing** are **mechanical** with armour resists (pass 2).
- **Armour Rating (AR)** reduces hit damage (see Armour). Rare type resists subtract bracket bonus per hit for one damage type.
- Space with equipped weapon: melee → Melee skill; ranged → Ranged skill. Unarmed: Strength + Melee, damage score 0.

## Armour (pass 2 — mechanical)

- Found/bought at map level. Name A = Category + Material; Name B = fantasy rare name.
- Category base AR: Light = map level; Medium = map level + 5; Heavy = map level + 10.
- Material → category: Silk/Cloth Light; Leather Medium; Bronze/Iron/Steel Heavy.
- Rare 1% on kill: monster-skin armour with specials (vision +50%, +1 attr, or type resist by bracket bonus).
- Bracket bonus: `floor((mapLevel-1)/20)+1` (1..5 for brackets 1–20 … 81–100).

## Weapons (content)

Base list: Battleaxe, Dagger, Sword, Club, Quarterstaff, Bow, Sling, Crossbow.  
**Add:** Warhammer (A, melee), Spear (C pierce, **melee Range A**), Javelin (C pierce, Range B).  
Name A/B like armour. Rare 1% weapons with specials (extra dmg, vs-type, proc Fire/Frost, etc.).

## Monsters & drops

- Base **40** attribute points + 1 per map zone level beyond first.
- Independent drop rolls: 80% gold (bracket range); 20% normal weapon; 20% normal armour; 20% thematic object; 1% rare weapon; 1% rare armour; 80% monster meat.

## Settlements

- Every map: safe hut (rest/logout).
- Every 5th level: village (shops + safety).
- Every 20th level: town (larger stock; shop rares 10%, refresh each game day).

## Days & nights

- Wall-clock hours alternate day/night (even hour = day, odd = night).
- Night vision = 30% Perception range (Ork 60%). Torch/lamp/fire doubles vision.

## Map / pixels / FOV

- Map **160x90** cells (pass 3 — taller/narrower than 201x51 for landscape); humanoid **1x2**.
- Cell size **10x10 px** (square). Map draw **1600x900**; logical canvas **1920x1080** letterboxed/scaled.
- **Memory fog:** explored tiles stay visible (dim); monsters/NPCs hidden out of current sight.
- Base move **90 px/s**; Speed = percent increase.

## World maps (pass 13)

- Each run has a **world_seed**. Maps are identified by grid coords `(wx, wy)` starting at `(0,0)`.
- Layout is **generated once** from `hash(world_seed, wx, wy)` — never clone another map’s tile grid.
- Entering/starting a map also **pre-generates** the four adjacent neighbors (each with its own seed).
- Exit tiles travel by direction (N/S/E/W) to the adjacent coord; returning restores the cached layout + explored fog.
- Zone level = `1 + |wx| + |wy|` (clamped 1–100) for settlement/loot brackets.

## Wild monster spawns (pass 13 — locked)

- **5** wild monsters on map enter; **+1 per real minute** while on the Play screen; **max 10** alive.
- Spawn clock uses **wall time** during Play and pauses in menu / backpack / docs / level-up / dead.
- Does **not** use frame-delta capped at 50ms (that made “one minute” far longer on heavy ASCII frames).

## Hands and backpack (pass 3)

- **Right hand** = weapon; **Left hand** = torch/lamp. Both together; left light doubles night vision.
- One backpack; slots by level bracket: 1-20=12 (4x3); 21-40=20 (5x4); 41-60=30 (6x5); 61-80=42 (7x6); 81-100=60 (10x6). Stack 99; no weight.
- GUI inventory (B); **bright yellow border** on equipped slots.

## Window

- Native Windows chrome with minimize / maximize / restore. Resizable; ASCII view scales with letterboxing to fit.

## Controls

- **WASD** = movement; **numpad** = quickslots — **separate systems**.
- Diagonals: **W+D** / **S+D**; quickslot 6 = numpad **6**.
- Ctrl+S = save.

## Install / saves

- Windows installer; game + `saves\` in one folder. Inno Setup. Version **v1.0**.

## Magic (pass 10 — locked)

Full design: `design-pass10-spells.md`.

### Framework enums
- **Mana:** A = level; B = level−Magic (min 1); C = level/sec channel; D = 100% current mana.
- **Damage:** A = Magic/sec of duration; B = zone level/sec; C = none.
- **Animation:** A alt colour 0.5s; B spin 1 rev/s; C blink; D none; E solid colour; F 1s flash.
- **Origin:** A caster; B tile; C actor; D entire zone.
- **Range:** A distance=Magic; B radius=Magic; C entire zone.
- **Shape:** A tile; B line; C circle; D cone (1/3/5…); E zone.
- **Duration:** A Magic seconds; B until dispelled; C until reaches target.
- **Speed:** A Magic cells/s; B zone level/s; C zone simultaneous.

### Regen (pass 9 — still locked)
- Mana regen: +1 per max(0.05, 1 − Magic/100) s. Max mana = level + Magic.
- HP regen: +1 per max(0.05, 1 − Strength/100) s.

### Catalog brackets
- **1–20:** Sense magic, Magic lock, Fire, Frost, Spin, Push.
- **21–40:** Accelerate, Slow, Firebomb, Ice blast, Lightning, Shield.
- **41–60:** empty (ready for later fill).
- **61–80:** Scattershot.
- **81–100:** Ice age, Nightfall, Dawn, Firestorm, Curse, Benediction.
- Find/learn/buy gated to matching zone level (loot scrolls ~8%; shop **K** on `$`).

### Soft gaps
- Party system stub: **Curse** hits all non-caster foes; **Benediction** buffs caster only.
- Magic lock targets nearest hut/shop cell (no real door/chest interactables yet).
- Mana cost **C** (channel) unused by current catalog.

## Magic / content fences

- Spells 41–60 empty until user fills them.
- Dawn Animation F; Shield ends at 0 or duration.
- Party / full economy / crafting: later drafts.


## HUD (pass 15 — replaces pass 11 bar placement + pass 14 strip rules)

- **No top status strip** (old Lv/XP/attrs/RH/LH line removed).
- **Left gutter:** smaller portrait (**128×128**, no map overlap) then one line each: name, race, level, each attribute, each skill, each equipped gear piece (RH/LH/armour); gold + day part; active quest status when present.
- **Right gutter (outside map):** three **vertical** meters (tall/thin) for HP, MP, XP side by side; fill grows **bottom → top**.
- **On map frame:** `Map level: N` (top-right of map plane).
- No bottom-left title overlay during play.

## Settlement quests (pass 15)

- Each hut has a quest NPC (`&Q`); village/town shop NPCs also give quests.
- Random type: Slay 5/10, Collect 5/10 (resource placed on accept), Find item, Escort (untargetable follower in sight), Explore entire map.
- **E** talk/accept/turn-in (within 2 cells); **Shift+E** abandon at the same giver.
- One active quest; reward XP = N × `kill_xp(map_level)` (N=5 or 10 per type table).

## Settlements vs monsters (pass 14)

- Monsters **cannot enter** hut / village / town (any `Terrain::is_safe` tile).
- Monster pathing, push, and wild spawn all refuse those tiles; any monster found on one is ejected to the nearest wild cell.
- Combat already refuses attacks while attacker or defender is on a safe tile.

## Level-up screen (pass 14)

- **U** opens level-up. **Tab** toggles **Attributes ↔ Skills** panels (skills list must be visible when on Skills).
- Up/Down select; **+** spends on the active panel; Esc returns to play.

## Safe-zone sleep (pass 11)

- **Backspace** in a safe tile (hut / village / town / shop / well / farm / firepit — `Terrain::is_safe`) sleeps until the next **morning** (start of next even local hour / daylight phase).
- Outside safe zones: refuse with a short log message.
- Implementation: wall-clock day/night unchanged (even hour = Day, odd = Night); sleep sets a Day override until the wake hour arrives.
- **R** still rests (full HP/MP) without advancing time.


## Documentation (pass 12)

- Player docs live in project **`documentation/`** (plain English, English only).
- In-game **Documentation** screen: title **D**, game menu **D**. Topics load from markdown beside the executable.
- Installer and portable builds must ship the `documentation` folder with the exe.


## Journal (pass 16)

- **J** opens the journal of currently open quests.
- Each entry shows quest type/description, **map/zone level**, and **progress** (e.g. 3/5); READY when turn-in is available.
- **Delete** or **Backspace** abandons/deletes the selected quest from the journal (same cleanup as Shift+E at the giver).
- Esc or **J** closes. Soft limit remains one active quest for now (`open_quests` lists the active set).

## Adjacent shop / NPC trade (pass 16)

- Standing **adjacent** to a quest NPC (`&Q`) or shop tile (ASCII dollar) and pressing **B** opens a **split** backpack + shop inventory.
- Not adjacent: **B** is backpack-only (unchanged).
- **Tab** (or Left/Right at a pane edge) switches between bag and shop panes; arrows move the cursor inside the focused pane.
- Select a **bag** item + **T** to sell to the shop (gold += sell price). Select a **shop** item + **T** to buy into the bag (gold -= buy price).
- Pricing: buy uses a kind/map-level formula; sell = half buy (min 1g). Handles empty slots, full bag, full shop stock, and insufficient gold.
- Shop stock is generated per partner cell on first open and cleared when leaving the map / starting a new play.
- In play, **T** still toggles torch/lamp; trade **T** only applies inside the trade UI.


## Install packages (pass 17)

- Version **v1.0**. Free — no license key / activation (see `FREE_TO_PLAY.txt`).
- **Windows:** Inno Setup `dist\QuestThroughEldermere-Setup-v1.0.exe`; portable folder + `QuestThroughEldermere-portable-v1.0.zip`. Ships exe, `assets\`, `documentation\`, `docs\`, empty `saves\`.
- **Linux:** portable `dist\QuestThroughEldermere-linux-portable-v1.0.tar.gz` (binary + assets/docs + `INSTALL-LINUX.txt`); optional `quest-through-eldermere_1.0.0_amd64.deb`.
- Rebuild helpers: `scripts\build-windows-packages.bat`, `scripts\build-linux-packages.sh` (WSL/native).


## GitHub (pass 18)

- Public repo: `https://github.com/QuestThroughEldermere/QuestThroughEldermere`
- Source + docs + assets + installer scripts on `main`; `/dist` installers via Release assets (not in git).
- No secrets in tree; `.gitignore` covers `target/`, `saves/`, `.env*`, keys, `/dist/`.


## License (pass 19)

- Project license: **PolyForm NonCommercial 1.0.0** — https://polyformproject.org/licenses/noncommercial/1.0.0
- Full text in repo root `LICENSE`. Free to play; no product activation key. Commercial use is not a permitted purpose under this license.

## Out of scope

Admin stylesheets, AD, login, My Profile, DB admin connection UI.
