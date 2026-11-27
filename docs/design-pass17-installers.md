# Pass 17 — Fresh Windows + Linux install packages (v1.0)

Locked from user prompt 2026-11-27. Packager pass.

## Deliverables
1. **Windows installation package** — fresh build of current tree (`C:\xampp\htdocs\QuestThroughEldermere`), version **v1.0**.
   - Prefer Inno Setup `QuestThroughEldermere-Setup-v1.0.exe` under `dist\`.
   - If ISCC missing, install or document; also refresh portable zip/folder.
   - Include `documentation\`, assets, exe.

2. **Linux installation package** — version **v1.0**.
   - Build Linux binary (WSL/Docker/cross if available on Fluffyfun).
   - Ship a usable install artifact: `.tar.gz` portable and/or `.deb` / AppImage if practical.
   - Include docs + assets; short install readme.
   - If Linux build is blocked on this machine, say exactly why and what was attempted.

## Notes
- Free installer, no license key (project lock).
- Rebuild release from latest pass16 tree before packaging.
- Write `docs/docs/build-notes-pass17-installers.md` with exact output paths and how to install each.
- Branch `cursor/pass17-installers-<shortid>` if code/scripts change.
