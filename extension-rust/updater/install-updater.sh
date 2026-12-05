#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOST_PATH="$SCRIPT_DIR/caelum_updater.py"
chmod +x "$HOST_PATH"

EXT_ID="${1:-}"
if [ -z "$EXT_ID" ]; then
  read -r -p "Enter Caelum Extension ID (32-char ID from chrome://extensions): " EXT_ID
fi

EXT_ID="$(echo "$EXT_ID" | tr -d '[:space:]')"
if [ -z "$EXT_ID" ]; then
  echo "Error: Extension ID is required." >&2
  exit 1
fi

HOST_NAME="com.caelum.updater"
MANIFEST_JSON=$(cat <<EOF
{
  "name": "$HOST_NAME",
  "description": "Caelum Prompt Studio Auto-Updater",
  "path": "$HOST_PATH",
  "type": "stdio",
  "allowed_origins": [
    "chrome-extension://$EXT_ID/"
  ]
}
EOF
)

OS_NAME="$(uname -s)"
TARGETS=()

if [ "$OS_NAME" = "Darwin" ]; then
  TARGETS=(
    "$HOME/Library/Application Support/Google/Chrome/NativeMessagingHosts"
    "$HOME/Library/Application Support/Chromium/NativeMessagingHosts"
    "$HOME/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts"
  )
else
  TARGETS=(
    "$HOME/.config/google-chrome/NativeMessagingHosts"
    "$HOME/.config/chromium/NativeMessagingHosts"
    "$HOME/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts"
  )
fi

for dir in "${TARGETS[@]}"; do
  mkdir -p "$dir"
  printf '%s\n' "$MANIFEST_JSON" > "$dir/$HOST_NAME.json"
  echo "Registered: $dir/$HOST_NAME.json"
done

echo "Caelum Native Updater installed for extension: $EXT_ID"
