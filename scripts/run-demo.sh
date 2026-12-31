#!/usr/bin/env bash
# Opens a development build with a fictional vault in a temporary folder. Never touches the real ones.
# Usage: run-demo.sh [FOLDER]
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VAULT_DATA_DIR="${1:-$(mktemp -d)}"
export VAULT_DATA_DIR VAULT_DEMO=1
if ! command -v cargo >/dev/null && [[ -f "$HOME/.cargo/env" ]]; then
  source "$HOME/.cargo/env"
fi
cd "$ROOT_DIR"
npm run tauri dev -- --config src-tauri/tauri.dev.conf.json
