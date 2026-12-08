# Caelum Nodes Mode — Mapping Magnific Logic to Extension & Google Flow Backend

> **Purpose:** Adaptasi langsung arsitektur node Magnific Spaces ke ekosistem **Caelum** (`extension-rust/` + `bg_flow.js` + `bg_trends.js` + `scrapeImages`) dengan tampilan **Solid Monochrome Dark-Grey** (0 gradient, 0 transparency, 0 backdrop-blur).

---

## 1. Mapping Node Magnific -> Node Caelum

| Magnific Node | Caelum Node | Extension / Background Logic | Input Ports | Output Ports |
|---|---|---|---|---|
| **Media Upload** | **Image Upload** | Local `<input type="file">` / Clipboard paste -> DataURL / Blob | `—` | `image` |
| *— (New)* | **Tab Scrape** | `chrome.runtime.sendMessage({ action: "scrapeImages", targetTabId })` | `—` | `image` |
| *— (New)* | **Trends Radar** | `chrome.runtime.sendMessage({ action: "scrapeTrends", background: true })` (Adobe Stock / Shutterstock) | `—` | `text`, `image` |
| **Text Node** | **Prompt / Studio Node** | Manual prompt OR `Studio` 8-Layer Forensic POS/NEG OR `Magic` expansion via Gemini API | `image`, `text` | `text` |
| **Image Generator** | **Google Flow Generator** | `bg_flow.js` -> `generateFlowImage({ prompt, aspectRatio, count, model, referenceImages, targetTabId })` | `reference` (Image[]), `prompt` (Text) | `output` (Image[]) |

---

## 2. Alur Eksekusi Pipeline (`Run Node` / `Run Pipeline`)

1. **Topological Resolution:**
   - Saat user klik `▶ Run` pada **Google Flow Generator**, engine membaca semua incoming edges ke node tersebut:
     - Edge ke port `prompt` -> ambil `text` dari **Prompt / Studio Node** (jika kosong, pakai input prompt internal node).
     - Edge ke port `reference` -> kumpulkan array `dataUrl` dari **Image Upload**, **Tab Scrape**, atau output **Google Flow Generator** sebelumnya (chaining image-to-image).
2. **Dispatch ke `bg_flow.js`:**
   - Node meneruskan payload ke background service worker:
     ```json
     {
       "action": "generateFlowImage",
       "prompt": "<resolved_prompt_text>",
       "aspectRatio": "1:1 | 16:9 | 9:16 | 3:4 | 4:3",
       "count": 1..4,
       "model": "Nano Banana 2.1",
       "resolution": "1K | 2K",
       "referenceImages": ["data:image/..."]
     }
     ```
3. **Live Progress & Output Hydration:**
   - Selama `bg_flow.js` berjalan, wire masuk & border node aktif menampilkan status running (tanpa blur/gradient).
   - Hasil gambar dari Google Flow otomatis masuk ke preview grid di dalam node **Google Flow Generator** dan tersedia di port `output` untuk di-chain ke node berikutnya atau di-download/upscale.

---

## 3. Aturan UI Ringan (Monochrome Strict)
- **Palette:** Canvas `#0F0F0F` + dot `#262626`, Card/Popover `#1C1C1E`, Border `1px solid #2E2E32`, Selected `1.5px solid #3B82F6`, Wire `#6F8BF7`, Port `#2B2B2B`.
- **Zero Heavy Effects:** Tidak ada `backdrop-filter: blur()`, tidak ada `rgba()` glassmorphism, tidak ada `linear-gradient`, tidak ada WebGL shader di Nodes mode.
- **Popovers yang Wajib Diimplementasikan di Caelum Nodes:**
  1. **Add Node Popover (`+`):** Search + kategori (`Source`, `Prompt`, `Generate`, `Utilities`) + keyboard nav (`↑↓`, `↵`).
  2. **Model Picker (`Auto / Nano Banana 2.1`):** Searchable list model Google Flow / Gemini.
  3. **Aspect Ratio Popover (`1:1`, `16:9`, `9:16`, `3:4`, `4:3`):** Visual mini-frame icons.
  4. **View Options (`Bezier` vs `Palma`):** Toggle koneksi & style garis.
  5. **Zoom Menu (`⌘+`, `⌘-`, `⌘0`, `D`, `F`)** + **MiniMap** toggle.
