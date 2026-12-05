# Master Plan — Rust Rewrite & macOS Monochrome Glass UI (v2.0.0)

## 1. Ringkasan Eksekutif & Reality Check
Ekstensi saat ini (`v1.3.0`) berjalan dengan Vanilla JS (`sidepanel.js` ~2.000 baris), HTML monolitik (`sidepanel.html` ~2.090 baris), dan CSS campuran (`sidepanel.css` + inline styles).

**Tujuan v2.0.0:**
1. **Rewrite core logic & UI Side Panel ke Rust (WASM)** menggunakan **Leptos (CSR)** + **Thin JS Bridge** untuk Chrome MV3 APIs.
2. **Redesign total UI/UX** dari tampilan form panjang bergaya Tailwind generik (`#4F46E5` indigo + emoji) menjadi **macOS Rounded Glass Monochrome Dark** yang bersih, padat, bebas AI slop, dan memiliki animasi spring/cubic-bezier 60fps.
3. **Output Prompt Konsisten:** English-only, otomatis menghasilkan `Prompt:` + `Negative Prompt:` dengan `max_tokens` auto-fit sesuai kapasitas model.

---

## 2. Breakdown Workflow & Alur UI/UX Baru (Anti-Slop)

### Masalah Alur Lama (`v1.3.0`)
- 5 Tab (`Main`, `Magic`, `Trends`, `Research`, `Settings`) di mana tab `Research` hanya berisi tombol menuju web eksternal (`netlify.app`).
- Tab `Main` terlalu panjang ke bawah: user harus scroll melewati Status Bar -> Scrape -> Divider -> Upload -> Mode/Lang -> Style -> Collapsible Enhancement -> Generate -> Results.
- Kontrol `Prompt Language` (ID/EN) masih ada di UI padahal output sudah dipaksa English-only.

### Alur Baru yang Lebih Tajam (`4 Tab Segmented Control`)
Menggunakan **macOS Segmented Pill Switcher** di header yang sticky:
1. **`Studio` (ex-Main):**
   - **Source Switcher (2-in-1 Card):** Segmented toggle `[Scrape Page | Upload File]` dalam satu glass card—hemat 40% ruang vertikal.
   - **Visual Queue Strip:** Thumbnail horizontal/grid compact (`3-4` kolom) dengan badge status & tombol `Clear` / `Select All`.
   - **Compact Generation Bar (Sticky Bottom):** Pilihan `Mode (Image / Footage)`, `Style`, popover `Enhance` (Variation, Lighting, Lens, Custom Negative), dan tombol utama **`Generate Prompts`** (monochrome high-contrast pill `#FAFAFA` text `#09090B`).
   - **Result Cards:** Accordion/card bersih menampilkan `Prompt` + `Negative Prompt` dengan tombol `Copy` 1-klik dan `Export .txt`.
2. **`Magic` (Idea-to-Prompt):**
   - Input ide singkat + jumlah variasi (`1–10`) + preset style -> menghasilkan batch kartu `Prompt` & `Negative Prompt` siap copy.
3. **`Trends` (Shutterstock Keyword Harvester):**
   - Scrape keyword trending Shutterstock -> klik keyword langsung auto-isi ke tab `Magic` dengan transisi tab otomatis.
4. **`Settings`:**
   - Provider selector (`OpenRouter`, `Gemini`, `Groq`), Model input (`nvidia/nemotron-3.5-super-vl:free`), Multi-Key Manager (masked key chips + add/delete), Min Image Size, dan Auto-open panel.
   - *Tab `Research` dihapus* (YAGNI — hanya link eksternal).

---

## 3. Arsitektur Rust + Chrome MV3 Hybrid

Chrome Extension MV3 tidak dapat menjalankan Rust murni tanpa JS untuk Chrome APIs (`chrome.scripting`, `chrome.sidePanel`, `chrome.tabs`). Solusi paling stabil:

```text
+---------------------------------------------------------------+
| Chrome Side Panel (sidepanel.html + CSS + WASM)               |
|  - Leptos UI Components (macOS Glass Monochrome)              |
|  - Reactive Signals (Queue, Results, Settings, Toast)         |
|  - Prompt Builder (English-only + Negative Prompt)            |
|  - HTTP Client (gloo-net / web-sys fetch -> OpenRouter/dll)   |
|  - Image Resizer (web-sys Canvas2D -> JPEG base64)            |
+------------------------------+--------------------------------+
                               | wasm-bindgen (chrome_bridge.js)
+------------------------------v--------------------------------+
| Chrome MV3 Thin JS Layer                                      |
|  - background.js (Service Worker: scrapeImages, fetchImage)   |
|  - trends_injector.js (Shutterstock Trends DOM button)        |
|  - chrome_bridge.js (chrome.storage.sync & runtime.sendMessage)|
+---------------------------------------------------------------+
```

---

## 4. Roadmap Eksekusi
1. **Milestone 1 (Selesai):** Ekstrak, audit v1.2, patch v1.3.0 (Free OpenRouter + Negative Prompt).
2. **Milestone 2 (Saat Ini):** Lock `PLAN.md`, `TECHSTACK.md`, `STYLE-GUIDE.md`, `USER-FLOW.md`, dan `TASK.md`.
3. **Milestone 3 (Setup & UI Prototype):** Init workspace Cargo (`leptos` + `wasm-pack`), implementasi CSS macOS Monochrome Glass + animasi.
4. **Milestone 4 (Core Porting):** Porting scraper bridge, Canvas2D image compressor, OpenRouter/Gemini/Groq client, dan Magic/Trends tabs ke Rust.
5. **Milestone 5 (QA & Packaging):** Test load unpacked di Chrome, cek CSP `'wasm-unsafe-eval'`, audit 0 error console, dan build script `.zip`.
