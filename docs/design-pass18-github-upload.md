# Pass 18 — Upload to GitHub (no secrets)

Locked from user prompt 2026-11-27.

## Target
https://github.com/QuestThroughEldermere/QuestThroughEldermere

## Requirements
1. Push the Quest Through Eldermere project from `C:\xampp\htdocs\QuestThroughEldermere` to that remote.
2. **Ensure no secrets** in the upload:
   - Scan for API keys, tokens, passwords, `.env`, credentials, private keys, Cursor/agent secrets, local paths with credentials.
   - Strengthen `.gitignore` for `target/`, `saves/`, secrets, local agent stores, etc.
   - Do not commit secrets even if previously present; scrub history if needed before first push.
3. Set `origin` to the GitHub URL; push main (or default) branch with current game source + docs + installer scripts. Large binaries (`dist/*.exe`, huge artifacts) — prefer not bloating the repo unless user expects them; include source + packaging scripts; optionally attach release assets separately or include dist if reasonable. Prefer source + scripts + documentation; avoid uploading huge build artifacts unless already expected. Askless default: push source, `documentation/`, `assets/`, `installer/`, `scripts/`; exclude `target/` and local saves; include a README pointing to how to build; optionally tag v1.0 and upload release assets for the installers if gh works.
4. Write `/cursor/stores/bc-9a141b84-ae56-4e04-ab2c-0e1a4c0f7058/docs/build-notes-pass18-github-upload.md` with remote URL, branch, commit SHA, secret-scan result, what was excluded.
