# Build Notes — Pass 5 (Portraits + Audio)

## Summary
ASCII portraits are race×sex specific with 8 cycleable variants. Esc menu adds music mute and music/SFX volume (persisted). Stub beeps are replaced by shipped WAV assets under `assets/audio/`, played through macroquad with the `audio` feature enabled.

## Portraits
- Module: `src/portraits.rs`
- Coverage: Human / Dwarf / Elf / Ork / Lizardfolk × Male / Female (Other alternates presentation by variant)
- ~200×200 panel on create screen and in-world HUD
- Cycle with `[` / `]` on Face focus (still 8 variants)

## Audio settings (Esc menu)
- Music ON/OFF (`Enter` / `M` on the Music row)
- Music volume Left/Right (±5%)
- SFX volume Left/Right (±5%)
- `Ctrl+M` in play toggles music and stays in sync with the menu
- Persisted to `settings.json` beside the game executable (same folder resolution style as `saves/`)

## Assets (`assets/audio/`)
| File | Role |
|------|------|
| `music_overworld.wav` | Looping overworld / play music |
| `music_menu.wav` | Looping menu / title music |
| `hit.wav` | Attack hit |
| `miss.wav` | Attack / spell miss |
| `death.wav` | Player death |
| `level.wav` | Level-up |
| `ui_click.wav` | Menu UI |
| `backpack.wav` | Open backpack |
| `equip.wav` | Equip / unequip |
| `spell.wav` | Spell cast |
| `aggro.wav` | Monster spots player |

Installer / portable builds must include the `assets/` tree (Inno already copies `assets\*`).

## How to verify audio
1. `cargo build --release` (Cargo.toml must include `features = ["audio"]` on macroquad).
2. Run from a folder that can resolve `assets/audio` (project root, or next to the exe after copying `assets`).
3. On boot you should hear menu music (unless muted / volume 0).
4. Esc → nudge Music / SFX volume; mute with Music toggle; confirm `settings.json` updates.
5. In play: attack (hit/miss), open backpack (`B`), equip an item, cast (`M`), draw aggro, die — each should play its SFX when SFX volume > 0.
6. `Ctrl+M` toggles music; Esc menu Music row should match.

## Demos
```
quest_through_eldermere.exe --demo-screenshot media\pass5-portraits.png --demo-mode portraits
quest_through_eldermere.exe --demo-screenshot media\pass5-menu-audio.png --demo-mode menu-audio
```

## Build
- `cargo build --release` — OK
- macroquad `audio` feature enabled (was silently stubbed before)