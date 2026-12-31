#!/usr/bin/env bash
# Packages the version in package.json as a ZIP, with its checksum in SHA256SUMS.txt. Both stay in dist/.
set -euo pipefail

APP_BUNDLE_NAME="Vault vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
ARCHIVE="Vault-vlv-$VERSION-apple-silicon.zip"

if [[ "$(uname -m)" != arm64 ]]; then
  echo "Releases are for Apple silicon, and have to be built on one" >&2
  exit 1
fi

"$ROOT_DIR/scripts/package-app.sh"

cd "$DIST_DIR"
rm -f "$ARCHIVE" SHA256SUMS.txt
ditto -c -k --keepParent "$APP_BUNDLE_NAME.app" "$ARCHIVE"
shasum -a 256 "$ARCHIVE" > SHA256SUMS.txt

echo "Created $DIST_DIR/$ARCHIVE"
echo "Created $DIST_DIR/SHA256SUMS.txt"
