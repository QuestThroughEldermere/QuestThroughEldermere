# Build Notes — Pass 6 (Music rotation + HUD)

## Music (10 tracks)
Playlist under `assets/audio/` (plus menu):

| File | Role |
|------|------|
| `music_01_glade.wav` | Overworld playlist |
| `music_02_ruins.wav` | Overworld playlist |
| `music_03_marsh.wav` | Overworld playlist |
| `music_04_peaks.wav` | Overworld playlist |
| `music_05_nightwatch.wav` | Overworld playlist |
| `music_06_road.wav` | Overworld playlist |
| `music_07_cavern.wav` | Overworld playlist |
| `music_08_storm.wav` | Overworld playlist |
| `music_09_dawn.wav` | Overworld playlist |
| `music_10_embers.wav` | Overworld playlist |
| `music_menu.wav` | Title / Esc menu |

- Auto-rotate every **150s** (`MUSIC_ROTATE_SECS`) via `audio::next_playlist_track()`
- Also changes track on **zone exit** travel (`travel_exit`)
- Respects mute + music volume from settings / Esc menu / Ctrl+M

## HUD
- Bottom black chrome: **left** Messages, **right** Controls
- Portrait: **name above**, **species below** (`Race · Sex`)
- Top-middle of map: **red HP bar** (shrinks left), **blue MP bar** stub (full / `--/--`, no mana spend yet)
- Top strip still shows compact stats + current track name

## Demo
```
quest_through_eldermere.exe --demo-screenshot media\pass6-hud.png --demo-mode play
```

## Build
`cargo build --release` — OK