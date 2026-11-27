#!/usr/bin/env bash
# Build Linux portable tar.gz (+ optional .deb) inside WSL/native Linux.
# Usage: bash scripts/build-linux-packages.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export HOME="${HOME:-/root}"
export PATH="${HOME}/.cargo/bin:/usr/local/bin:/usr/bin:/bin:${PATH:-}"
STAGE="${HOME}/QuestThroughEldermere-linux-portable-v1.0"
TARGET="${CARGO_TARGET_DIR:-${HOME}/qte-linux-target}"
export CARGO_TARGET_DIR="$TARGET"

mkdir -p "$ROOT/dist"
cd "$ROOT"
cargo build --release

rm -rf "$STAGE"
mkdir -p "$STAGE/assets" "$STAGE/docs" "$STAGE/documentation" "$STAGE/saves"
cp "$TARGET/release/quest_through_eldermere" "$STAGE/"
chmod +x "$STAGE/quest_through_eldermere"
cp -a "$ROOT/assets/." "$STAGE/assets/"
cp -a "$ROOT/docs/." "$STAGE/docs/"
cp -a "$ROOT/documentation/." "$STAGE/documentation/"
cp "$ROOT/README.md" "$STAGE/"
cp "$ROOT/installer/FREE_TO_PLAY.txt" "$STAGE/" 2>/dev/null || cp "$ROOT/FREE_TO_PLAY.txt" "$STAGE/"
cp "$ROOT/dist/QuestThroughEldermere-linux-portable-v1.0/INSTALL-LINUX.txt" "$STAGE/" 2>/dev/null || true
if [[ ! -f "$STAGE/INSTALL-LINUX.txt" ]]; then
  cat > "$STAGE/INSTALL-LINUX.txt" <<'EOF'
Quest Through Eldermere v1.0 — Linux portable
Extract, keep folder together, run ./quest_through_eldermere
Free — no license key. Needs OpenGL + ALSA (libasound2, libgl1, libx11-6, …).
EOF
fi

tar -C "$(dirname "$STAGE")" -czf "$ROOT/dist/QuestThroughEldermere-linux-portable-v1.0.tar.gz" "$(basename "$STAGE")"
rm -rf "$ROOT/dist/QuestThroughEldermere-linux-portable-v1.0"
cp -a "$STAGE" "$ROOT/dist/"
echo "Wrote $ROOT/dist/QuestThroughEldermere-linux-portable-v1.0.tar.gz"