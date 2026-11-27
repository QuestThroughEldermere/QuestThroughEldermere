# Build Notes — Windows Installer v1.0

## Setup exe
`C:\xampp\htdocs\QuestThroughEldermere\dist\QuestThroughEldermere-Setup-v1.0.exe`

## Licensing
**Free to install and play.** No license key, serial, or product activation. The Inno script has **no** `LicenseFile`. A short `FREE_TO_PLAY.txt` is copied into the install folder.

## How a user installs
1. Run `QuestThroughEldermere-Setup-v1.0.exe`
2. Next → choose folder (or keep default) → optional desktop shortcut → Install → Finish
3. No key prompt at any step
4. Launch from Start Menu **Quest Through Eldermere** (or desktop shortcut if chosen)

### Default install path
- Script: `{autopf}\QuestThroughEldermere`
- With `PrivilegesRequired=lowest` (this package): typically  
  `%LOCALAPPDATA%\Programs\QuestThroughEldermere`  
  (e.g. `C:\Users\<you>\AppData\Local\Programs\QuestThroughEldermere`)
- If the user elevates / installs for all users, `{autopf}` may resolve under Program Files instead

## Package contents
- `quest_through_eldermere.exe` (latest release: portraits, audio, spawns, etc.)
- `assets\` (including `assets\audio\` WAV bank)
- `docs\`
- `saves\` (empty, writable)
- `README.md`, `FREE_TO_PLAY.txt`
- Start Menu shortcut; optional desktop shortcut task

## Build steps used
1. `cargo build --release`
2. Inno: `C:\Users\adamc\AppData\Local\Programs\Inno Setup 6\ISCC.exe installer\QuestThroughEldermere.iss`
3. Output → `dist\QuestThroughEldermere-Setup-v1.0.exe` (~2.8 MB)

## Smoke check
Silent install to a temp folder verified: exe, audio assets, `saves\`, README, FREE_TO_PLAY present; uninstaller OK.

## Portable
Refreshed: `dist\QuestThroughEldermere-portable\` (same exe + assets + docs + saves folder; no key).