# Caelum — Laptop Handover & Resume Guide

> **Repo:** `https://github.com/arstate/caelum.git` (branch `main`)
> **Last Updated:** 2026-12-08
> **Build Status:** Clean (`cargo test`, `node --check`, `bash build.sh` in `extension-rust/` passed prior to push).

---

## 1. Current State & What Is Included in This Commit

1. **Google Flow & Trends Refactor (`extension-rust/`):**
   - Added **Flow** tab (`src/components/flow_tab.rs`, `bg_flow.js`) for Google Flow image generation (`generateFlowImage`).
   - Extracted Trends scraping (`bg_trends.js`) and effort slider (`effort_slider.js`) with `onStorageSync` & updated `background.js`, `bridge.rs`, `chrome_bridge.js`, `header_tabs.rs`, `morph_dropdown.rs`, `sidepanel.html`, `manifest.json`, `build.sh`, `build.ps1`.
   - Reverted the earlier Velaris-glass Canvas Fullscreen experiment (`canvas_view.rs`, `07-fullscreen-canvas.css`, `"tabs"` permission).

2. **Monochrome Nodes Mode Architecture & References:**
   - [CAELUM_NODES_WORKFLOW_PLAN.md](./CAELUM_NODES_WORKFLOW_PLAN.md) — Exact measured Magnific Spaces tokens (`#0F0F0F` canvas, `#1C1C1E` solid cards, `#2E2E32` borders, `#6F8BF7` Bezier/Palma wires, `#3B82F6` selection ring, **0 gradients, 0 transparency, 0 backdrop-blur**) and Caelum feature mapping.
   - [STITCH_NODES_UI_PROMPT.md](./STITCH_NODES_UI_PROMPT.md) — Ready-to-paste Google Stitch prompt (1440x900) for Caelum Monochrome Nodes Mode.
   - [ss/](./ss/) — **45 PNG screenshots** (full canvas + cropped menus, dropdowns, dropups, model picker, aspect ratio, resolution, settings drawer, node closeups, flows/history drawers) + **2 scraped logic docs**:
     - [ss/MAGNIFIC_SPACES_LOGIC_AND_NODES.md](./ss/MAGNIFIC_SPACES_LOGIC_AND_NODES.md) — Scraped `data-handleid` port contracts, edge format, LOD zoom behavior, and complete popover inventory.
     - [ss/CAELUM_FLOW_NODE_MAPPING.md](./ss/CAELUM_FLOW_NODE_MAPPING.md) — Mapping Magnific node logic directly to Caelum (`bg_flow.js`, `scrapeImages`, `scrapeTrends`, topological resolution).
   - [FLOW_IMAGE_GEN_PLAN.md](./FLOW_IMAGE_GEN_PLAN.md) & [STITCH_FLOW_UI_PROMPT.md](./STITCH_FLOW_UI_PROMPT.md) — Flow tab planning & UI prompt.

> **Note on `.github/`:** `.github/workflows/release.yml` is kept **untracked locally** (not pushed) because the local GitHub credential lacks the `workflow` OAuth scope. Add/push it manually on GitHub or with a token that has `workflow` scope.

---

## 2. Quick Setup on Laptop / Mac

### Option A — 1-Line Install / Update (macOS, no Rust needed)
```bash
curl -fsSL https://raw.githubusercontent.com/arstate/caelum/main/install-mac.sh | bash
```
Load `~/Caelum-Extension` in `chrome://extensions` (Developer mode -> Load unpacked), copy the 32-char Extension ID, then enable 1-click auto-updates:
```bash
bash ~/Caelum-Extension/updater/install-updater.sh <EXTENSION_ID>
```

### Option B — Build from Source (macOS / Linux)

```bash
git clone https://github.com/arstate/caelum.git
cd caelum/extension-rust
bash build.sh
# Load extension-rust/dist/ as unpacked extension in chrome://extensions
```

---

## 3. Next Steps on Laptop
1. Open **Google Stitch** and paste [STITCH_NODES_UI_PROMPT.md](./STITCH_NODES_UI_PROMPT.md) while attaching key reference screenshots from `ss/` (`10-zoom-to-fit-full.png`, `02-add-node-menu.png`, `crop-12-image-generator-node-closeup.png`, `crop-14-model-picker-popover.png`, `crop-15-aspect-ratio-popover.png`, `crop-19-generator-settings-popover.png`).
2. Implement **Caelum Nodes Mode** (`sidepanel.html?mode=nodes` or `nodes` view) following [CAELUM_NODES_WORKFLOW_PLAN.md](./CAELUM_NODES_WORKFLOW_PLAN.md) and [ss/CAELUM_FLOW_NODE_MAPPING.md](./ss/CAELUM_FLOW_NODE_MAPPING.md).
3. Keep existing Side Panel & Google Flow tab features intact and strictly enforce **0 blur / 0 gradient / 0 transparency** in Nodes Mode.
