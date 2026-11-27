# Build notes — Pass 18 GitHub upload (QTE-24)

**When:** 2026-11-27 (Australia/Sydney)
**Local tree:** `C:\xampp\htdocs\QuestThroughEldermere`
**Remote URL (origin):** https://github.com/QuestThroughEldermere/QuestThroughEldermere.git
**Repo page:** https://github.com/QuestThroughEldermere/QuestThroughEldermere

## Outcome: AUTH BLOCKER — code not on remote yet

Local **orphan `main`** is prepared and committed, but **push was denied**.

### Exact push error
```
remote: Permission to QuestThroughEldermere/QuestThroughEldermere.git denied to horde-ai-project.
fatal: unable to access 'https://github.com/QuestThroughEldermere/QuestThroughEldermere.git/': The requested URL returned error: 403
```

### Auth context on Fluffyfun
- Active `gh` account: **horde-ai-project** (HTTPS via keyring; scopes include `repo`)
- API permissions on this repo: `pull: true`, **`push: false`** (admin/maintain false)
- Org membership API for QuestThroughEldermere: not visible to this token (404 / needs admin:org)
- SSH: host key verification failed / not configured for this push path
- No alternate `gh` account switched in; **no tokens invented or pasted**

**Unblock:** sign in (or `gh auth login` / `gh auth switch`) as an account with **write** access to `QuestThroughEldermere/QuestThroughEldermere`, then:
```
cd C:\xampp\htdocs\QuestThroughEldermere
git push -u origin main
```
Optionally: `gh release create v1.0` and upload dist installers as Release assets.

## Local commit ready to push

| Field | Value |
|-------|--------|
| Branch | `main` (orphan, single root commit — no prior feature-branch history) |
| SHA | `721c5f08dfcede25dc789999a29b99611678a1b4` (includes build-notes; parent root `f6123af`) |
| Message | Pass 18: public main — source, docs, assets; no dist binaries |
| Files | 108 (source, assets/audio, documentation, docs, installer, scripts, media demos) |

Feature branches (pass13–17, etc.) remain local and were **not** pushed.

## Secret scan result: CLEAN

- Working tree + prior history scan (prep): no API keys, tokens (`gho_`/`ghp_`/`sk-`/`AKIA`), passwords, `.env` files, private keys, Cursor credentials, or AgentStores secret files.
- Staged orphan `main`: no credential material (only documentation mentions of `.env` / AgentStores inside `.gitignore` and the design-pass18 checklist text).
- Scrubbed coordinator `/cursor/stores/...` path prefixes from design-pass13–17 docs for a cleaner public tree.

## What was included (to push)

- `src/`, `Cargo.toml`, `Cargo.lock`
- `assets/audio/`
- `documentation/`, `docs/` (design + build notes through pass18 design)
- `installer/` (Inno `.iss` + `FREE_TO_PLAY.txt`)
- `scripts/build-windows-packages.bat`, `scripts/build-linux-packages.sh`
- `media/` demo PNGs
- Root `README.md`, `FREE_TO_PLAY.txt`, strengthened `.gitignore`

## What was excluded

- Entire `/dist/` (Setup `.exe`, portable zip/folder, linux `.tar.gz`, `.deb`, packaged trees) — keep on disk; prefer **GitHub Release v1.0** assets once push works
- `/target/`, `/saves/`, `settings.json`
- Secrets patterns: `.env*`, `*.pem`, keys, AgentStores, `.cursor/`
- Large binaries ignored via `.gitignore` (`*.exe`, `*.deb`, `*.zip`, `*.tar.gz`, `/dist/`)

## Origin

```
git remote add origin https://github.com/QuestThroughEldermere/QuestThroughEldermere.git
```
(already configured locally)

## Do not mark remote complete until push succeeds

After write access is available, push `main` @ `721c5f0`, then optionally attach Release `v1.0` assets from local `dist\`.

## Release create attempt (also blocked)

```
gh release create v1.0 --repo QuestThroughEldermere/QuestThroughEldermere ...
! Failed to create release, "workflow" scope may be required.
```

(Underlying issue remains lack of push/write on the repo for `horde-ai-project`.)
