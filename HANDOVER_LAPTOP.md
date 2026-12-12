# Caelum — Laptop Handover & Resume Guide

> **Repo:** `https://github.com/arstate/caelum.git` (branch `main`)
> **Last Updated:** 2026-12-12
> **Build Status:** Clean (`cargo test`, `cargo check --target wasm32-unknown-unknown`, `node --check *.js`, `bash build.sh` in `extension-rust/`).

---

## 1. Current State & Implemented Features

1. **Desktop Fullscreen (`>= 960px`) + Side Panel (`< 960px`) (`extension-rust/`):**
   - Restored **Fullscreen / Back to Side Panel** toggle button to the left of Settings in `TopNavbar` (`src/components/header_tabs.rs`).
   - 2-pane `.desktop-split` layout (`styles/07-desktop-fullscreen.css`) across `Studio`, `Magic`, `Flow`, `Trends`, `History`, and 2-column `.desktop-settings-shell` for `Settings` without breaking `< 960px` Side Panel.

2. **Monochrome Nodes Mode (`src/nodes/`, `styles/08-nodes-canvas.css`):**
   - Full `#141414` 24px dot-grid infinite canvas (0 `backdrop-filter: blur` on nodes/canvas/modals), pan/zoom (`25%`–`200%`, presets `50%`/`100%`/`150%`, `Zoom to fit`), 50-step Undo/Redo, multi-page workspace (`caelum_nodes_workspace_v1`), and MiniMap.
   - **16 `NodeKind`s** across `nodes_capture.rs`, `nodes_prompt.rs`, `nodes_utility.rs`, `nodes_flow.rs`, `nodes_export.rs`, plus `AddNodePopover`, `FullCatalogModal`, and `WireDropQuickAdd` (`add_catalog.rs`).
   - **Reactive SVG Wire Engine (`wire_svg.rs` + `graph_state.rs::active_edges_reactive`):** Bezier & Palma wires reactively subscribe to `pages` & `active_page_id` signals so wires render immediately when connecting ports or loading templates.
   - **Clean Scraping & Auto-Frame Grouping:**
     - `bg_trends.js` & `background.js` filter inline Adobe Stock / Firefly promo banners (`"Can't find it? Generate it..."`), `.svg`, `spacer`, `placeholder`, `favicon`, and small UI chrome.
     - `TabScrape` (`limit: 48`, `min_image_size` filter) & `TrendsRadar` (`query` input, `limit: 20`, 3-col scrollable grid) include **Auto-Frame** & **Group in Frame** (`GraphStore::spawn_images_in_frame`), automatically organizing scraped images into a `FrameGroup` of `ImageUpload` nodes.
     - `FrameGroup` drags enclosed child nodes together and supports `Tidy` (`tidy_frame_children`) + DAG-aware `Auto-layout`.
   - **Full Settings Parity (`NodesSettingsModal` in `overlays.rs`):** 6-tab modal (`General`, `Canvas`, `API & Models`, `Scraper & UI`, `Updates`, `Shortcuts`) with Google Flow Project URL (`Save`/`Open`), AI Provider & Model ID, API Key Rotation, Min Image Dimension, Animated Background toggle, Extension ID copy, and Native Updater.
   - **Drawers & Context Menus (`overlays.rs`, `context_menu.rs`):** `SavedFlowsDrawer` (starter templates + save/load), `PipelineHistoryDrawer`, `ShareExportModal` (`.json` export/import), and Canvas/Node right-click menus.

---

## 2. Quick Setup & Load Unpacked

```bash
git clone https://github.com/arstate/caelum.git
cd caelum/extension-rust
cargo test
bash build.sh
# Load extension-rust/dist/ in chrome://extensions (Developer mode -> Load unpacked)
```

---

## 3. Handover Notes for Next Agent
- `extension-rust/dist/` is gitignored; run `PATH="$HOME/.cargo/bin:$PATH" bash build.sh` in `extension-rust/` after pulling to generate `dist/`.
- `stitch_caelum.zip` and `docs/stitch_caelum/` contain the design spec & HTML prototypes used for Desktop Fullscreen & Nodes Mode.
- See `readme-ai-agent/AGENTS.md`, `readme-ai-agent/TASK.md`, and `readme-ai-agent/BUG-AND-FIX.md` for detailed milestone and bug-fix history.
