# AGENTS.md — Live State

- **Status:** M5 Final Verified & Legacy Cleaned (Siap Load Unpacked)
- **Current Stack (v2.0.0):** Rust (`Leptos 0.7` CSR -> WASM via `Trunk` + `wasm_init.js`) + Thin MV3 JS Bridge (`background.js`, `chrome_bridge.js`), self-contained di `extension-rust/`
- **Design Direction:** macOS Rounded Glass Monochrome Dark (`#09090B` canvas, `rgba(24,24,27,0.72)` blur glass, hairline borders, zero emoji, zero `#6366f1`, responsive 320px+)
- **Next Action:** Load unpacked `extension-rust/dist/` di `chrome://extensions`
