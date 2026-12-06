#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PY_HOST="$SCRIPT_DIR/caelum_updater.py"
WRAPPER_PATH="$SCRIPT_DIR/caelum_updater.sh"
chmod +x "$PY_HOST"

PYTHON_BIN="$(command -v python3 || true)"
if [ -z "$PYTHON_BIN" ]; then
  for cand in /opt/homebrew/bin/python3 /usr/local/bin/python3 /usr/bin/python3; do
    if [ -x "$cand" ]; then
      PYTHON_BIN="$cand"
      break
    fi
  done
fi

if [ -z "$PYTHON_BIN" ]; then
  echo "Error: Python 3 is required. Install Python 3 first." >&2
  exit 1
fi

cat > "$WRAPPER_PATH" <<EOF
#!/usr/bin/env bash
exec "$PYTHON_BIN" -u "$PY_HOST" "\$@"
EOF
chmod +x "$WRAPPER_PATH"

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
  "path": "$WRAPPER_PATH",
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
    "$HOME/Library/Application Support/Microsoft Edge/NativeMessagingHosts"
  )
else
  TARGETS=(
    "$HOME/.config/google-chrome/NativeMessagingHosts"
    "$HOME/.config/chromium/NativeMessagingHosts"
    "$HOME/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts"
    "$HOME/.config/microsoft-edge/NativeMessagingHosts"
  )
fi

for dir in "${TARGETS[@]}"; do
  mkdir -p "$dir"
  printf '%s\n' "$MANIFEST_JSON" > "$dir/$HOST_NAME.json"
  echo "Registered: $dir/$HOST_NAME.json"
done

echo "Caelum Native Updater installed for extension: $EXT_ID"
