# Build notes — Pass 18 GitHub upload (QTE-24)

**When:** 2026-11-27 (Australia/Sydney)
**Local tree:** `C:\xampp\htdocs\QuestThroughEldermere`
**Remote URL (origin):** https://github.com/QuestThroughEldermere/QuestThroughEldermere.git
**Repo page:** https://github.com/QuestThroughEldermere/QuestThroughEldermere

## Outcome: SUCCESS — code is on remote `main`

| Field | Value |
|-------|--------|
| Branch | `main` (tracks `origin/main`) |
| SHA | `ece405211a2165b33e82ca0b0ebf0414866b374c` |
| Commit URL | https://github.com/QuestThroughEldermere/QuestThroughEldermere/commit/0d2b7edb0289cbc621cb8cefb5f0614ecd26f96d |
| Release | https://github.com/QuestThroughEldermere/QuestThroughEldermere/releases/tag/v1.0 |

### Auth used for successful push
- Active `gh` account: **QuestThroughEldermere**
- Permissions confirmed: `admin/maintain/push/triage/pull: true`
- Earlier blocker (`horde-ai-project`, push false / 403) resolved after user re-auth

## Secret scan result: CLEAN

No API keys, tokens, passwords, `.env`, private keys, Cursor credentials, or AgentStores secrets in the pushed tree. Strengthened `.gitignore` excludes `target/`, `saves/`, `.env*`, keys, `/dist/`, archives/exes.

## What was pushed

- `src/`, `Cargo.toml`, `Cargo.lock`
- `assets/audio/`, `documentation/`, `docs/`
- `installer/` (Inno + `FREE_TO_PLAY.txt`), `scripts/`
- `media/` demos, root `README.md`, `FREE_TO_PLAY.txt`, `.gitignore`

## What was excluded from git (Release assets instead)

| Asset | Release |
|-------|---------|
| `QuestThroughEldermere-Setup-v1.0.exe` | attached to `v1.0` |
| `QuestThroughEldermere-portable-v1.0.zip` | attached to `v1.0` |
| `QuestThroughEldermere-linux-portable-v1.0.tar.gz` | attached to `v1.0` |
| `quest-through-eldermere_1.0.0_amd64.deb` | attached to `v1.0` |

Also excluded locally: `/target/`, `/saves/`, `settings.json`, secret patterns.

## Commands that succeeded

```
gh auth status   # QuestThroughEldermere active
gh api repos/QuestThroughEldermere/QuestThroughEldermere --jq .permissions   # push:true
git push -u origin main
gh release create v1.0 --target main <dist installers>
```

## Follow-up (pass 19 / QTE-25)

PolyForm NonCommercial 1.0.0 added as root `LICENSE` on `main` — see `docs/build-notes-pass19-license.md`.
