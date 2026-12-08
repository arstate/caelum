#!/usr/bin/env bash
set -euo pipefail

INSTALL_DIR="${CAELUM_DIR:-$HOME/Caelum-Extension}"
EXT_ID="${1:-}"
REPO="arstate/caelum"

echo "==> Fetching latest Caelum release from GitHub..."
API_JSON="$(curl -fsSL -H "Accept: application/vnd.github+json" "https://api.github.com/repos/$REPO/releases/latest")"
TAG="$(printf '%s' "$API_JSON" | python3 -c 'import sys,json; print(json.load(sys.stdin)["tag_name"])')"
ZIP_URL="$(printf '%s' "$API_JSON" | python3 -c 'import sys,json; d=json.load(sys.stdin); assets=[a for a in d.get("assets",[]) if a["name"].endswith("-macos.zip")]; print(assets[0]["browser_download_url"] if assets else d["zipball_url"])')"

echo "==> Downloading $TAG ($ZIP_URL)..."
TMP_ZIP="$(mktemp /tmp/caelum-mac-XXXXXX.zip)"
trap 'rm -f "$TMP_ZIP"' EXIT
curl -fsSL -o "$TMP_ZIP" "$ZIP_URL"

mkdir -p "$INSTALL_DIR"
unzip -oq "$TMP_ZIP" -d "$INSTALL_DIR"
chmod +x "$INSTALL_DIR/updater/caelum_updater.py" "$INSTALL_DIR/updater/install-updater.sh" 2>/dev/null || true

echo "==> Installed Caelum $TAG to: $INSTALL_DIR"

if [ -n "$EXT_ID" ]; then
  bash "$INSTALL_DIR/updater/install-updater.sh" "$EXT_ID"
else
  echo ""
  echo "Next:"
  echo "1. Open chrome://extensions -> Enable Developer mode -> Load unpacked -> select:"
  echo "   $INSTALL_DIR"
  echo "2. Copy the 32-char Extension ID, then enable 1-click auto-update with:"
  echo "   bash \"$INSTALL_DIR/updater/install-updater.sh\" <EXTENSION_ID>"
fi
