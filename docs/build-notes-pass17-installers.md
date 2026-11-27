# Build notes — Pass 17 installers v1.0 (QTE-23)

**When:** 2026-11-27 (Australia/Sydney)
**Tree:** `C:\xampp\htdocs\QuestThroughEldermere`
**Branch:** `cursor/pass17-installers-3546`
**Design:** `docs/design-pass17-installers.md`

Free to play — no license key. `installer/FREE_TO_PLAY.txt` ships in every package.

## Windows artifacts

| Artifact | Path |
|----------|------|
| Setup (Inno) | `C:\xampp\htdocs\QuestThroughEldermere\dist\QuestThroughEldermere-Setup-v1.0.exe` |
| Portable folder | `C:\xampp\htdocs\QuestThroughEldermere\dist\QuestThroughEldermere-portable\` |
| Portable zip | `C:\xampp\htdocs\QuestThroughEldermere\dist\QuestThroughEldermere-portable-v1.0.zip` |

### How to install (Windows Setup)
1. Run `QuestThroughEldermere-Setup-v1.0.exe`.
2. Next → choose folder → optional desktop shortcut → Install.
3. Launch from Start Menu **Quest Through Eldermere**.
4. Default with `PrivilegesRequired=lowest`: typically `%LOCALAPPDATA%\Programs\QuestThroughEldermere`.

### How to run (Windows portable)
Unzip/open the portable folder and run `quest_through_eldermere.exe` beside `assets\` and `documentation\`.

### Windows build steps used
1. `cargo build --release`
2. `"%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe" installer\QuestThroughEldermere.iss`
3. Copied release exe + assets + docs + documentation + FREE_TO_PLAY into portable; zipped to `QuestThroughEldermere-portable-v1.0.zip`
4. Helper script: `scripts\build-windows-packages.bat`

## Linux artifacts

| Artifact | Path |
|----------|------|
| Portable tar.gz | `C:\xampp\htdocs\QuestThroughEldermere\dist\QuestThroughEldermere-linux-portable-v1.0.tar.gz` |
| Portable folder (extracted copy) | `C:\xampp\htdocs\QuestThroughEldermere\dist\QuestThroughEldermere-linux-portable-v1.0\` |
| .deb (optional) | `C:\xampp\htdocs\QuestThroughEldermere\dist\quest-through-eldermere_1.0.0_amd64.deb` |

### How to install (Linux portable)
1. `tar -xzf QuestThroughEldermere-linux-portable-v1.0.tar.gz`
2. Ensure OpenGL + ALSA libs (Debian/Ubuntu: `libasound2`/`libasound2t64`, `libgl1`, `libx11-6`, `libxi6`, `libxcursor1`, `libxrandr2`).
3. `cd QuestThroughEldermere-linux-portable-v1.0 && ./quest_through_eldermere`
4. See `INSTALL-LINUX.txt` inside the archive.

### How to install (.deb)
1. `sudo dpkg -i quest-through-eldermere_1.0.0_amd64.deb`
2. `sudo apt-get install -f` if dependencies are missing
3. Run `quest-through-eldermere` (files under `/opt/QuestThroughEldermere`)

### Linux build steps used
1. WSL distro **Ubuntu** (Docker Desktop was stopped; WSL used instead).
2. Installed rustup stable + `build-essential` / `pkg-config` / `libasound2-dev` / GL+X11 `-dev` packages.
3. Built with `CARGO_TARGET_DIR=/root/qte-linux-target` (separate from Windows `target\`) from a copy under `/root/qte-linux-build`.
4. Packaged portable tar.gz + `dpkg-deb` `.deb`.
5. Helper script: `scripts/build-linux-packages.sh` (rerun inside WSL/native Linux).
6. **AppImage:** not produced (would need linuxdeploy tooling); tar.gz + .deb cover the design minimum/.deb option.
7. Note: Windows `$HOME` leaked into WSL shells; builds used `bash --noprofile --norc` with `HOME=/root`.

## Docs updated
- `docs/design-lock.md` — pass 17 install packages
- `documentation/02-install-setup.md` — Windows + Linux steps
- This file + store copy under coordinator `docs/`