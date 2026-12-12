# AGENTS.md — Live State

- **Status:** Desktop Fullscreen + Monochrome Nodes Mode Complete & Verified (Siap Load Unpacked)
- **Current Stack (v2.2.0):** Rust (`Leptos 0.7` CSR -> WASM via `Trunk 0.22.2` + `wasm_init.js`) + Thin MV3 JS Bridge (`background.js`, `bg_flow.js`, `bg_trends.js`, `chrome_bridge.js`), self-contained di `extension-rust/`
- **UI Modes:**
  - Side Panel (`< 960px`): macOS Rounded Glass Monochrome Dark (`#09090B`) + Fullscreen button
  - Desktop Fullscreen (`>= 960px`): 56px TopNavbar + 2-pane `.desktop-split` + 2-col `.desktop-settings-shell`
  - Monochrome Nodes Mode (`ActiveTab::Nodes`): `#141414` 24px dot-grid, 16 `NodeKind`s, reactive SVG wires (`active_edges_reactive`), Kahn DAG runner, Auto-Frame scraping, & 6-tab `NodesSettingsModal`
- **Next Action:** Run `PATH="$HOME/.cargo/bin:$PATH" bash build.sh` in `extension-rust/` & load unpacked `extension-rust/dist/` in `chrome://extensions`
