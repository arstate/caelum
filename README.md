# Caelum — Prompt Studio

Cross-platform Chrome MV3 Side Panel extension built with **Rust + Leptos (WASM)** to scrape images, discover realtime stock trends (Adobe Stock & Shutterstock), and generate forensic English AI prompts & negative prompts.

---

## Features

- **Studio:** Scrape images from active tab or upload local images, then generate 8-layer forensic `Prompt:` & `Negative Prompt:` via OpenRouter, Gemini, or Groq.
- **Magic:** Batch-generate 1–10 creative prompt variations from any idea.
- **Flow:** Generate images directly via Google Flow integration (`bg_flow.js`) with batch/grid controls.
- **Trends:** Open visible Adobe Stock / Shutterstock trends in auto-named Chrome Tab Groups (`Global`, `Asia`, `Europe`, `Middle East`, `Americas`) with direct keyword-to-Magic transfer.
- **History:** Persistent local prompt archive with `Prompt` / `Metadata` switcher and Adobe Stock metadata-only copy (`TITLE`, `STYLE`, `MODE`, `KEYWORDS`).
- **Desktop Fullscreen (`>= 960px`):** Dedicated **Fullscreen** toggle in `TopNavbar` (to the left of Settings) expanding Side Panel into a 2-pane `.desktop-split` workspace and 2-column `.desktop-settings-shell`.
- **Monochrome Nodes Mode:** Infinite `#141414` 24px dot-grid node canvas (`ActiveTab::Nodes`) with 16 `NodeKind`s, reactive SVG Bezier/Palma wires, Kahn DAG runner, `Auto-Frame` scraping grouping, `SavedFlowsDrawer`, `PipelineHistoryDrawer`, `ShareExportModal`, and 6-tab `NodesSettingsModal`.
- **Auto-Updater:** OS-aware GitHub Releases checker (`macOS`, `Linux`, `Windows`) with 1-click auto-replace + `chrome.runtime.reload()` while keeping all `chrome.storage.local` data intact.

---

## Quick Install (Prebuilt Release — Recommended)

Download the release ZIP for your OS from [GitHub Releases](https://github.com/arstate/caelum/releases/latest):
- **macOS:** `caelum-prompt-studio-vX.Y.Z-macos.zip`
- **Linux:** `caelum-prompt-studio-vX.Y.Z-linux.zip`
- **Windows:** `caelum-prompt-studio-vX.Y.Z-windows.zip`

### 1. Load Extension in Chrome / Brave / Edge
1. Extract the downloaded ZIP to a permanent folder (example: `~/caelum-extension` on Mac/Linux or `C:\caelum-extension` on Windows).
2. Open `chrome://extensions` in your browser.
3. Enable **Developer mode** (top-right toggle).
4. Click **Load unpacked** and select the extracted folder (the folder containing `manifest.json`).
5. Copy the **32-character Extension ID** shown on the Caelum card (needed only if you want 1-click auto-updates).

### 2. Enable 1-Click Auto-Update & Auto-Restart (Optional, Once Per Machine)

> **Data Safety:** All API keys, settings, and scraped prompt history are stored in `chrome.storage.local` inside your browser profile. Updating overwrites the extension files in-place and runs `chrome.runtime.reload()`, so your Extension ID and saved data stay 100% intact.

#### macOS
Requires `python3` (installed with macOS Xcode Command Line Tools or Homebrew).
```bash
cd /path/to/extracted/caelum
bash updater/install-updater.sh <YOUR_32_CHAR_EXTENSION_ID>
```
Registers `com.caelum.updater.json` in:
- `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/`
- `~/Library/Application Support/Chromium/NativeMessagingHosts/`
- `~/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts/`

#### Linux
Requires `python3`.
```bash
cd /path/to/extracted/caelum
bash updater/install-updater.sh <YOUR_32_CHAR_EXTENSION_ID>
```
Registers `com.caelum.updater.json` in:
- `~/.config/google-chrome/NativeMessagingHosts/`
- `~/.config/chromium/NativeMessagingHosts/`
- `~/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts/`

#### Windows (PowerShell)
Requires Python 3 (`python` or `py -3` from python.org / Microsoft Store).
```powershell
cd C:\path\to\extracted\caelum
powershell -ExecutionPolicy Bypass -File updater\install-updater.ps1 -ExtensionId <YOUR_32_CHAR_EXTENSION_ID>
```
Registers `HKCU:\Software\...\NativeMessagingHosts\com.caelum.updater` for Chrome, Edge, and Brave.

---

## Build From Source (Developers)

Prerequisites:
- Rust toolchain + `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- Trunk (`cargo install --locked trunk`)
- Python 3 (on macOS/Linux)

### macOS & Linux
```bash
cd extension-rust
cargo test
bash build.sh
```
Output bundle is generated in `extension-rust/dist/`.

### Windows (PowerShell)
```powershell
cd extension-rust
cargo test
powershell -ExecutionPolicy Bypass -File build.ps1
```
Output bundle is generated in `extension-rust\dist\`.

---

## API Key Setup

No API keys are bundled in this repository. After loading the extension:
1. Open **Settings** (gear icon, top-right).
2. Default provider is **OpenRouter** (`nvidia/nemotron-3.5-super-vl:free`), or switch to **Google Gemini** / **Groq Vision**.
3. Paste your API key and click **Add**.
