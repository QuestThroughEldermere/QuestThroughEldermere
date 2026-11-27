# Quest Through Eldermere (v1.0)

ASCII fantasy RPG in a 1920×1080 pixel window (Rust + macroquad).

**Free to play** — no license key. See `FREE_TO_PLAY.txt`.

## Build (Windows)

```bat
cargo build --release
```

Run `target\release\quest_through_eldermere.exe` with the working directory set to the project root (so `assets\`, `documentation\`, and `saves\` resolve).

## Build (Linux)

```bash
# deps example (Debian/Ubuntu): build-essential pkg-config libasound2-dev libgl1-mesa-dev libx11-dev libxi-dev libxcursor-dev libxrandr2
cargo build --release
./target/release/quest_through_eldermere
```

## Installer packages

Packaging scripts (do not commit built binaries — they ship as **GitHub Release v1.0** assets):

- Windows: `scripts\build-windows-packages.bat` (needs [Inno Setup 6](https://jrsoftware.org/isinfo.php))
- Linux: `scripts/build-linux-packages.sh` (native or WSL)
- Inno script: `installer\QuestThroughEldermere.iss`

## Controls (short)

- WASD (+ diagonals) · Space attack · Tab target · B backpack · J journal · E quests
- Near NPC/shop: B opens trade; T trades · Esc menu · U level-up · Ctrl+S save

Player docs: `documentation/` (also in-game via **D**).

## License / play

Licensed under the [PolyForm NonCommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0) (see `LICENSE`). Free to install and play for permitted noncommercial purposes — no license key or activation.