# Analisis & Roadmap Implementasi `stitch_caelum.zip`

> **Sumber:** `/mnt/DATA/FILE/SOFTWARE LINUX/caelum/stitch_caelum.zip` (29 files: 4 spec `.md` + 12 HTML prototype `code.html`).
> **Status:** Dipelajari lengkap sebagai blueprint desain resmi **Caelum v2.3+ (Desktop Fullscreen + Monochrome Nodes Mode)**.

---

## 1. Ringkasan Isi Paket (`stitch_caelum.zip`)

Paket ini berisi **2 sistem tampilan yang saling terhubung** dalam 1 aplikasi (`56px` Unified Top Application Bar):

### A. Desktop Fullscreen Mode (`6` Layar HTML)
Mengatasi masalah layout Side Panel yang melar (`1000px` tombol sosis + 55% dead void) dengan pola **2-Pane Pro Split (`400px` Left Rail + `1fr` Right Stage)** di `100vh` locked viewport:
1. **`caelum_studio_desktop_fullscreen`** — Left Rail: Source (`Scrape Page`/`Upload File`), Scan CTA, Adobe Stock Metadata toggle, 3-col Reference Queue, Mode (`Image`/`Video`) + Style + `Enhance` + `Generate Prompts`. Right Stage: Stage header (`Copy All`, `Export JSON`, `Clear`), kartu output 8-layer forensic `PROMPT` + `NEGATIVE PROMPT` + `ADOBE STOCK METADATA` chips.
2. **`caelum_magic_desktop_fullscreen`** — Left Rail: Seed/Idea input + count (`1–10`) + Style/Angle controls. Right Stage: Batch Variations grid siap copy/kirim ke Flow.
3. **`caelum_flow_desktop_fullscreen`** — Left Rail: Project URL (`Linked`/`Unlinked`), Prompt, Model (`Nano Banana 2.1`/`Imagen 3`), Aspect Ratio, Thinking (`Low/Med/High`), Batch (`x1–x4`). Right Stage: Live Render Gallery 16:9 / aspect-matched.
4. **`caelum_trends_desktop_fullscreen`** — Left Rail: Trends Radar filter (Adobe Stock / Shutterstock, Region: Global/Asia/Europe/ME/Americas, Search). Right Stage: Trend Catalog grid + direct keyword transfer ke Magic/Nodes.
5. **`caelum_history_desktop_fullscreen`** — Left Rail: Archive filter + entry list. Right Stage: Detail Inspector 2-kolom (Kiri: Forensic Prompt & Negative; Kanan: Attached Reference & Generation Params).
6. **`caelum_settings_desktop_modal`** — Centered modal dengan sidebar 4 kategori (`API & Models`, `Prompt & Metadata`, `Flow & Extension`, `Storage & Data`).

### B. Monochrome Nodes Mode (`4` Spec MD + `6` Layar HTML)
Canvas node-graph tak terbatas ala Magnific Spaces (100% solid opaque, **0 `backdrop-blur`**, **0 gradient kabut**, **0 drop-shadow blob**):
- **`01_caelum_nodes_architecture_tokens_canvas_shell.md`** + `caelum_monochrome_node_workspace`:
  - Canvas `#141414` + dot-grid `#262626` (`24×24px`), node card `#1E1E20` (`border: #2E2E32`, `radius: 14px`), selection & wire `#3B82F6`, primary accent `#FF7A1A`.
  - Top Bar minimal 2-tab (`Nodes` | `Studio Mode`) + right cluster (`Run`, `Flows`, `Runs`, `Share`, `Side Panel`, `Settings`).
  - Left Vertical Tool Rail (`44px` pill): `+ Add (N)`, `Select (V)`, `Pan (H)`, `Cut Wire (X)`, `Frame (F)`, `Comment (C)`, `Undo/Redo`, `Canvas Settings`.
  - Bottom Bar: `Page Switcher` (kiri bawah) + `View Options (Bezier/Palma)`, `MiniMap (220×142px)`, `Zoom 25%–200%` (kanan bawah).
- **`02_caelum_nodes_catalog_capture_prompt_nodes.md`** + `caelum_nodes_mode_add_node_catalog` + `caelum_nodes_mode_capture_prompt_utilities`:
  - Add Node Popover (`308px` + `236px` hover preview), Full Catalog Modal (`664×444px`, 16 node dalam 3 kolom), Wire-Drop Quick Add (`248px` filtered by compatible port).
  - Port Matrix (`image`, `text`, `list`, `video`, `audio`, `metadata`).
  - Capture & Prompt Nodes: `Image Upload`, `Tab Scrape`, `Trends Radar` (dual output `text` + `image`), `Assets Library`, `Prompt Studio 8-Layer` (`584px` 2-kolom POS+NEG), `Magic Batch Expander`, `List Splitter` (fan-out ke Flow), `Text/Note`, `Frame/Group`, `Comment Pin`.
- **`03_caelum_nodes_flow_generators_upscale_stock_export.md`** + `caelum_nodes_mode_generators_post_process_stock_export`:
  - DAG Runner (Kahn's topological sort, state `idle`/`running`/`success`/`error`).
  - `Google Flow Image` (`bg_flow.js`, `2×2` grid), `Google Flow Video` (`Veo 3.1`, 5 input ports: `T`, `Start`, `End`, `Vid`, `Aud`), `Generator Inspector Popover` (`276px`).
  - Post-Process & Export: `Image Upscaler` (`4x`, interactive before/after slider), `Image Variations`, `Adobe Stock Metadata` (35 ranked tags + Export CSV), `Flow Queue & Auto-Download` (`chrome.downloads` ke `Downloads/Caelum_Exports/`).
- **`04_caelum_nodes_drawers_context_menus_settings.md`** + `caelum_nodes_mode_drawer_modal_states` + `caelum_nodes_mode_canvas_controls_settings`:
  - `Saved Flows` drawer (`320px` kanan: `My flows` | `Explore` templates), `Pipeline History` drawer (`340px`: `Credits` | `Assets` | `Nodes`), `Share & Export .json` modal (`460px`).
  - Canvas & Node Right-Click Context Menus (`224px` / `236px`), Nodes Settings Modal (`688×460px`, 4 tab).

---

## 2. Token Visual & Disiplin Teknis Kunci

| Aspek | Desktop Fullscreen (`Studio`..`History`) | Monochrome Nodes Mode (`Nodes`) |
|---|---|---|
| **Canvas** | `#0A0809` (glow ember halus 6% top-left saja) | `#141414` + dot-grid `#262626` (`24px`) |
| **Surface** | `#120F11` / `#0D0B0C` well (`border: rgba(255,255,255,0.09)`) | `#1A1A1C` / `#1E1E20` (`border: #2E2E32`) |
| **Blur / Glass** | Minimal/ringan hanya pada header (`bg-[#0A0809]/95`) | **0 `backdrop-blur`**, 100% solid opaque |
| **Accent** | `#FF7A1A` (CTA & tab aktif) | `#FF7A1A` (tab `Nodes`, `Run`) + `#3B82F6` (selection & wire) |
| **Font** | `Inter` + `JetBrains Mono` (`tabular-nums`) | `Inter` + `JetBrains Mono` (`tabular-nums`) |
| **Navbar** | 6-tab (`Nodes \| Studio \| Magic \| Flow \| Trends \| History`) | 2-tab (`Nodes \| Studio Mode`) + (`Run`, `Flows`, `Runs`, `Share`, `Side Panel`, `Settings`) |

---

## 3. Catatan Kritis & Celah Teknis (Before Coding)

1. **Toolchain Build (`extension-rust/`):**
   - Di mesin ini `trunk` dan target `wasm32-unknown-unknown` belum terpasang (saat ini berjalan dari `dist/` prebuilt `v2.2.0`).
   - **Opsi A (Cepat, Zero-Rust):** Implementasikan **Desktop Fullscreen CSS/JS Layer** dulu di `dist/` (atau `styles/07-desktop-fullscreen.css`) + patch `sidepanel.html` & DOM layout `>= 960px` tanpa menyentuh WASM.
   - **Opsi B (Full Native Leptos + Nodes Mode):** Install `rustup` + `wasm32-unknown-unknown` + `trunk`, lalu refactor `src/components/*` agar **Desktop Fullscreen** dan **Nodes Mode** (`16` node + SVG wire engine + DAG runner) menjadi native Rust/Leptos state.
2. **Permission & Hook Chrome Extension:**
   - `manifest.json` v2.2.0 belum punya permission `"downloads"` — wajib ditambahkan untuk node `Flow Queue & Auto-Download` (`chrome.downloads.download`).
   - Side Panel toggle (`Side Panel` button di kanan navbar) perlu `chrome.sidePanel.open` / `window.close()` agar mulus bolak-balik Fullscreen Tab ↔ Side Panel.
3. **Urutan Eksekusi Paling Waras (Bertahap):**
   - **Tahap 1 — Desktop Fullscreen Polish (`Studio`, `Magic`, `Flow`, `Trends`, `History`, `Settings`):** Bereskan UI yang sekarang jelek di desktop (`>= 960px`) dengan 2-pane layout (`400px` rail + `1fr` stage), pindahkan nav dock ke top bar 56px, dan rapikan radius/warna `#0A0809`/`#120F11`.
   - **Tahap 2 — Nodes Shell & Graph Engine:** Canvas `#141414` dot-grid, pan/zoom, left rail, bottom bar, Bezier/Palma SVG wires, Undo/Redo, `chrome.storage.local` pages.
   - **Tahap 3 — Capture, Prompt & Utility Nodes:** Sambungkan `Image Upload`, `Tab Scrape`, `Trends Radar`, `Prompt Studio 8-Layer`, `Magic Expander`, `List Splitter`.
   - **Tahap 4 — Flow Generators, Upscaler, Stock CSV & Auto-Download:** Sambungkan `bg_flow.js`, Inspector, Upscaler slider, Adobe Stock CSV, `chrome.downloads`, dan `Saved Flows` / `Pipeline History` drawers.
