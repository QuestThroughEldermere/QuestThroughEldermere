# Quest Through Eldermere — Magic spell system (pass 10)

Locked from user prompt. Spell mana costs + full spell catalog. Implement on `C:\xampp\htdocs\QuestThroughEldermere`.

## Framework enums

### Mana cost (always one of)
- **A**: Current level
- **B**: Current level minus Magic attribute, minimum 1
- **C**: Current level per second (drain while active)
- **D**: 100% of current total mana points

### Damage (always one of)
- **A**: Equal to caster's Magic attribute per second of duration
- **B**: Equal to the level of the map or zone per second
- **C**: No damage

### Animation (applies to target; always one of)
- **A**: Alternate every half second between normal colour and colour stated
- **B**: Spin clockwise, one revolution per second
- **C**: Blink between visible and invisible every half second
- **D**: No other animation
- **E**: Remains the animation colour for the duration
- **F**: One second flash of the stated colour

### Origin (always one of)
- **A**: Position of casting
- **B**: Targeted map tile
- **C**: Targeted object, character, NPC, monster
- **D**: Entire map or zone

### Range (always one of)
- **A**: Distance equal to caster's Magic attribute
- **B**: Radius equal to caster's Magic attribute
- **C**: Entire map or zone

### Shape (always one of)
- **A**: A single map tile
- **B**: A line starting at caster and pointing toward the target
- **C**: A circle
- **D**: A cone — first tile away from caster is 1 wide, next layer 3, next 5, and so on
- **E**: Entire map or zone

### Duration (always one of)
- **A**: Seconds equal to caster's Magic attribute
- **B**: Until dispelled by another magical effect
- **C**: Until magic effect reaches target

### Speed (always one of)
- **A**: Proceeding away from point of origin at caster's Magic attribute per second
- **B**: Map or zone level per second
- **C**: Entire map simultaneously

## Acquisition brackets
Spells found/learned/purchased by map/zone level ranges: 1–20, 21–40, 41–60, 61–80, 81–100.

**Note:** Bracket 41–60 has no spells listed yet — leave empty / placeholder ready for later fill.

## Spell catalog

### Map levels 1–20

| Name | Effect | Mana | Dmg | Anim | Origin | Range | Shape | Dur | Speed |
|------|--------|------|-----|------|--------|-------|-------|-----|-------|
| Sense magic | Any magic effect or magically enchanted object blinks on and off for the duration. | A | C | A, white | A | B | C | A | A |
| Magic lock | Targeted object which can open and close (door, chest) is locked by magic. | A | C | A, white | C | A | A | A | A |
| Fire | Target catches on fire. | A | A | A, red | C | A | A | A | A |
| Frost | Targeted monster or NPC cannot move or act for the duration. | A | C | A, light blue | C | A | A | A | A |
| Spin | Targeted monster or NPC spins clockwise for the duration. | A | C | B | C | A | A | A | A |
| Push | Targeted monster or NPC pushed away from caster at speed = Magic attr, until colliding with terrain (except water), object, or other NPC/monster. | A | C | D | C | A | A | A | A |

### Map levels 21–40

| Name | Effect | Mana | Dmg | Anim | Origin | Range | Shape | Dur | Speed |
|------|--------|------|-----|------|--------|-------|-------|-----|-------|
| Accelerate | Target's speed increased by caster's Magic attribute. | A | C | A, white | C | A | A | A | A |
| Slow | Targeted character/monster/NPC speed reduced by caster's Magic attribute. | A | C | D | C | A | A | A | A |
| Firebomb | Target location filled with fire; damages all characters/NPCs/monsters in area. | A | A | A, red | A | A | B | A | A |
| Ice blast | Everything in target area frozen, unable to move or act. | A | C | A, light blue | A | A | D | A | A |
| Lightning | Lightning strikes from caster to target. | A | A | A, white | A | A | B | A | A |
| Shield | Target gains barrier absorbing damage = Magic attr; each dmg point reduces barrier by 1; ends at 0 or duration expire. | A | C | B | C | A | A | A | A |

### Map levels 41–60
*(empty — awaiting user content)*

### Map levels 61–80

| Name | Effect | Mana | Dmg | Anim | Origin | Range | Shape | Dur | Speed |
|------|--------|------|-----|------|--------|-------|-------|-----|-------|
| Scattershot | Magic darts from caster toward all enemies/monsters, one to each target. | D | A | E, white | A | B | B | A | C |

### Map levels 81–100

| Name | Effect | Mana | Dmg | Anim | Origin | Range | Shape | Dur | Speed |
|------|--------|------|-----|------|--------|-------|-------|-----|-------|
| Ice age | Everything except caster frozen, unable to move or act. | D | C | E, light blue | D | C | E | A | C |
| Nightfall | Nobody except caster can see anything; everything black. | D | C | E, black | D | C | E | A | C |
| Dawn | Dispels all darkness, concealment, invisibility (magical and otherwise). New such spells after Dawn duration expires act normally. Magical darkness dispelled remains dispelled unless cast again. | D | C | F, white | D | C | E | A | C |
| Firestorm | Fire rains on everything in range except caster. | D | A | A, red | D | C | E | A | C |
| Curse | Every character/NPC/monster in zone except caster and caster's party: attributes reduced by Magic attr, min 1. | D | A | A, green | D | C | E | A | C |
| Benediction | Every party member including caster, throughout map zone: attributes increased by Magic attr, max 100. | D | A | A, yellow | D | C | E | A | C |

## Implementation requirements
1. Data-driven spell definitions matching the enums above (Rust structs/enums).
2. Wire casting UI / hotkeys so learned spells can be cast with mana check + spend per cost mode A–D.
3. Implement effects, damage ticks, animations, shapes (tile/line/circle/cone/zone), origin/range/speed/duration as specified.
4. Bracket gating: spells available to find/learn/buy only in matching zone level ranges (stub vendors/loot tables if needed).
5. Update design-lock.md with this spell system; write build-notes-pass10-spells.md.
6. Rebuild release binary; refresh installer only if packaging is cheap — otherwise leave note for next installer pass.
7. Demo evidence under store `media/` if feasible (screenshot or short recording of casting).
8. Git branch naming per prior pattern (`cursor/pass10-spells-…`).

## Related
- Regen already shipped (pass 9): mana/HP regen intervals; max mana = level + Magic.
- Mid-bracket (41–60) fill still deferred until user provides spells.
