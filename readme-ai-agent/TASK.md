# Task Checklist (`TASK.md`)

## Milestone 1 — Ekstraksi & Audit (Selesai)
- [x] Ekstrak `Gemini Prompt Generator Extension.zip` tanpa sampah `__MACOSX`
- [x] Audit `manifest.json`, `background.js`, `sidepanel.js`, `firebase-auth.js`
- [x] Patch `v1.3.0`: Free Unlimited + OpenRouter (`nvidia/nemotron-3.5-super-vl:free`) + English-only `Prompt` & `Negative Prompt` + `max_tokens` auto

## Milestone 2 — Riset, Alur UI/UX, Design System & Blueprint (Selesai)
- [x] Riset Rust WASM untuk Chrome MV3 (`Leptos` vs `Dioxus` vs `oxichrome`)
- [x] Tulis `./AGENTS.md` & seluruh dokumentasi di `readme-ai-agent/`

## Milestone 3 — Scaffold Rust + macOS Glass UI (Selesai)
- [x] Init `extension-rust/` dengan `Cargo.toml` (`leptos 0.7`, `wasm-bindgen`, `web-sys`, `gloo-net`, `serde`)
- [x] Setup `dist/manifest.json` dengan `'wasm-unsafe-eval'` CSP + `build.sh` ekstrak inline script ke `wasm_init.js`
- [x] Buat `dist/styles.css` (macOS Rounded Glass Monochrome Dark + animasi 60fps + `prefers-reduced-motion`)
- [x] Buat `dist/chrome_bridge.js` & `background.js` (MV3 safe `arrayBufferToBase64`, tanpa `FileReader` di SW)

## Milestone 4 — Porting Fitur ke Rust (Selesai)
- [x] Implementasi `state.rs` & `bridge.rs` (`chrome.storage.local` + scrape + copy)
- [x] Implementasi `image_utils.rs` (Canvas2D resize & JPEG base64 adaptive <= 2.4MB)
- [x] Implementasi `api.rs` (OpenRouter auto `max_tokens` + `error` JSON check + `finish_reason`, Gemini, Groq)
- [x] Implementasi 4 komponen UI (`Studio`, `Magic`, `Trends`, `Settings`)

## Milestone 5 — Build, Cleanup & QA Chrome (Selesai)
- [x] Hapus semua file & folder versi lama (root hanya berisi `AGENTS.md`, `extension-rust/`, `readme-ai-agent/`)
- [x] Fix seluruh temuan `critic-challenger` (UTF-8 safe parser, `429` retry backoff, cold-start message buffer, layout 320px, zero `.unwrap()` di form)
- [x] Compile via `trunk build --release` + `build.sh` + `cargo test` (0 errors)
## Milestone 6 — Desktop Fullscreen & Monochrome Nodes Mode (Selesai)
- [x] Restorasi tombol Fullscreen / Side Panel di `TopNavbar` (`header_tabs.rs`) + 2-pane `.desktop-split` & `.desktop-settings-shell` (`07-desktop-fullscreen.css`)
- [x] Implementasi Monochrome Nodes Mode (`src/nodes/*`, `08-nodes-canvas.css`): 16 `NodeKind`, Kahn DAG runner, SVG Bezier/Palma wires (`active_edges_reactive`), `AddNodePopover`, `FullCatalogModal`, `WireDropQuickAdd`, `SavedFlowsDrawer`, `PipelineHistoryDrawer`, `ShareExportModal`, `NodesSettingsModal` (6 tab parity)
- [x] Perbaikan scraping (`bg_trends.js`, `background.js`), `Auto-Frame` (`spawn_images_in_frame`), `FrameGroup` drag + `Tidy`, & `"downloads"` permission
- [ ] Load unpacked `extension-rust/dist/` di Chrome browser user
