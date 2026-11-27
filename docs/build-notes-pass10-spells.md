# Build notes — Pass 10 spells (QTE-16)

**When:** 2026-11-26 (Australia/Sydney)  
**Tree:** `C:\xampp\htdocs\QuestThroughEldermere`  
**Branch:** `cursor/pass10-spells-70de`  
**Design:** `docs/design-pass10-spells.md` (mirrored in agent store)

## Shipped

1. **Data-driven catalog** in `src/spells.rs` — ManaCost/Damage/Anim/Origin/Range/Shape/Duration/Speed enums + 19 spells across brackets 1–20, 21–40, 61–80, 81–100. Bracket **41–60 left empty**.
2. **Runtime** in `src/magic.rs` — shapes (line/cone/circle), mana spend A/B/D, zone effects (Sense magic, Nightfall, Dawn silence, Ice age, Firestorm), push motion, cast resolution for every catalog effect.
3. **Actor status** — freeze / burn DoT / spin / speed mod / attr mod / push / anim flash+alt (`src/character.rs`). Regen intervals unchanged (pass 9).
4. **Casting** — `[` `]` cycle, **M** cast with mana check+spend then skill check; wired into combat kill XP/loot. **K** buys next unknown bracket spell on Shop `$` tiles. ~8% scroll learn on kill (bracket-gated).
5. **Starter known:** Sense magic, Fire, Frost, Push.
6. **Release** rebuilt; portable refreshed. Installer optional refresh if ISCC available.
7. **Demo:** `--demo-mode spells --demo-screenshot <path>` freezes a Fire/Frost/Sense magic tableau.

## Controls (play)

| Key | Action |
|-----|--------|
| `[` `]` | Cycle known spells |
| `M` | Cast selected (mana + skill) |
| `K` | Buy spell at shop tile |
| `Tab` | Target cycle |

## Soft gaps

- **Party** still stub → Curse = all monsters; Benediction = caster only.
- **Magic lock** = nearest hut/shop cell stub (no door open/close sim).
- Mana **C** channel unused (no catalog spell uses it).
- Higher-bracket spells require travel/loot/shop (or demo mode) to learn.

## Verify

```
cargo build --release
.\target\release\quest_through_eldermere.exe --demo-mode spells --demo-screenshot media\pass10-spells-demo.png
```
