# Install and setup

Version **v1.0**. Free to install and play — no license key.

## Windows — Setup installer

1. Run `QuestThroughEldermere-Setup-v1.0.exe`.
2. Choose an install folder (or accept the default).
3. Finish the wizard.
4. Launch **Quest Through Eldermere** from the Start menu or desktop shortcut.

The install folder holds the game, assets, docs, documentation, and a `saves` folder.

## Windows — Portable

1. Open `QuestThroughEldermere-portable` or unzip `QuestThroughEldermere-portable-v1.0.zip`.
2. Keep the folder together: the `.exe`, `assets`, `docs`, and `documentation`.
3. Double-click `quest_through_eldermere.exe`.

## Linux — Portable (.tar.gz)

1. Extract `QuestThroughEldermere-linux-portable-v1.0.tar.gz`.
2. Install OpenGL/ALSA libraries if needed (Debian/Ubuntu example: `libasound2`, `libgl1`, `libx11-6`, `libxi6`, `libxcursor1`, `libxrandr2`).
3. From a terminal in the extracted folder run `./quest_through_eldermere`.
4. Read `INSTALL-LINUX.txt` in the package for short notes (including WSL).

## Linux — .deb (optional)

1. `sudo dpkg -i quest-through-eldermere_1.0.0_amd64.deb`
2. Fix deps if prompted: `sudo apt-get install -f`
3. Run `quest-through-eldermere` from the menu or terminal (files live under `/opt/QuestThroughEldermere`).

Do not move the binary away from `assets` and `documentation`, or music and help pages may not load.

## First run

- A `saves` folder is created next to the game when you save (Windows portable / Linux portable) or under the install folder.
- Audio settings save to `settings.json` next to the game.
- You can resize or maximise the window. The view letterboxes to stay sharp.