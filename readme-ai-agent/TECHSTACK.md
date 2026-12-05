# Tech Stack & Rust WASM Research (`TECHSTACK.md`)

## 1. Perbandingan Framework Rust untuk Chrome Extension Side Panel (2026)

| Opsi | Bundle Size (gzip) | Reactivity | Kematangan MV3 | Keputusan |
|---|---|---|---|---|
| **Leptos 0.7+ (CSR)** | ~35–100 KB | Fine-grained Signals (tanpa VDOM) | Tinggi (via `wasm-pack --target web`) | **DIPILIH (#1)** |
| **Dioxus 0.6+** | ~60–150 KB | Signals + VDOM | Sedang-Tinggi (lebih cocok cross-platform desktop/mobile) | Ditolak (overhead bundle lebih besar untuk sidepanel) |
| **Yew** | ~110–150 KB | Virtual DOM klasik | Stabil tapi lebih lambat | Ditolak |
| **oxichrome** | ~28 KB (wrapper) | Leptos + macro | Experimental (`v0.2.0`) | Ditolak (risiko tinggi untuk MV3 `sidePanel` + `scripting`) |

---

## 2. Arsitektur Keputusan (ADR)

### ADR-01: Hybrid Rust WASM (UI & Logic) + Thin JS Bridge (Chrome APIs)
- **Alasan:** Chrome MV3 `chrome.scripting.executeScript`, `chrome.sidePanel`, dan `chrome.storage` menggunakan callback/Promise JS. Menulis wrapper `web-sys` mentah untuk semua API Chrome membuang waktu tanpa keuntungan performa.
- **Solusi:**
  - `chrome_bridge.js` (~60 baris): mengekspos fungsi `async` sederhana ke `window.__extBridge` (`scrapeImages()`, `fetchImageBase64(url)`, `storageGet(keys)`, `storageSet(obj)`, `copyText(str)`).
  - Rust memanggil fungsi bridge tersebut lewat `#[wasm_bindgen] extern "C"`.

### ADR-02: MV3 Content Security Policy untuk WebAssembly
Chrome Extension MV3 melarang `unsafe-eval`, tetapi **mengizinkan WASM** dengan directive khusus di `manifest.json`:
```json
"content_security_policy": {
  "extension_pages": "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'; connect-src 'self' https://openrouter.ai https://generativelanguage.googleapis.com https://api.groq.com https://*;"
}
```

- **Toolchain Lokal Terverifikasi:** `rustc 1.98.0`, target `wasm32-unknown-unknown`, dan `trunk` sudah terpasang di `~/.cargo/bin` (siap compile tanpa install ulang).

### ADR-03: Crate Rust yang Digunakan (`Cargo.toml`)
- `leptos = { version = "0.7", features = ["csr"] }` — UI reaktif & zero VDOM overhead.
- `wasm-bindgen`, `wasm-bindgen-futures`, `js-sys` — Interop async JS Promise <-> Rust `Future`.
- `web-sys` — Akses DOM (`HtmlCanvasElement`, `CanvasRenderingContext2d`, `FileReader`, `Blob`, `Url`).
- `gloo-net` — HTTP POST ke OpenRouter, Gemini, dan Groq.
- `serde`, `serde_json` — Parse JSON response AI & `chrome.storage`.

---

## 3. Struktur Folder Target (`v2.0.0`)

```text
extension-rust/
├── Cargo.toml
├── build.sh                  # wasm-pack build --target web --out-dir dist/pkg
├── src/
│   ├── lib.rs                # Entry #[wasm_bindgen(start)] mount Leptos app
│   ├── bridge.rs             # FFI bindings ke chrome_bridge.js
│   ├── state.rs              # Signals: Provider, Keys, Queue, Results, Settings
│   ├── api/
│   │   ├── mod.rs
│   │   ├── openrouter.rs     # OpenRouter client (max_tokens auto, reasoning-safe)
│   │   ├── gemini.rs         # Gemini Vision/Text client
│   │   └── groq.rs           # Groq client
│   ├── prompt_engine.rs      # English-only Prompt + Negative Prompt builder
│   ├── image_utils.rs        # Canvas2D resize & JPEG compression (0.85)
│   └── components/
│       ├── header_tabs.rs    # macOS segmented pill navigation
│       ├── studio_tab.rs     # Scrape + Upload + Style + Results
│       ├── magic_tab.rs      # Batch idea-to-prompt
│       ├── trends_tab.rs     # Shutterstock trends
│       └── settings_tab.rs   # Provider, Model, Multi-key manager
└── dist/                     # Folder siap Load Unpacked di Chrome
    ├── manifest.json
    ├── sidepanel.html        # Loader minimal (<script type="module"> init WASM)
    ├── styles.css            # macOS Rounded Glass Monochrome Dark CSS
    ├── background.js         # Service Worker (scrape & CORS image fetch)
    ├── content.js
    ├── trends_injector.js
    ├── chrome_bridge.js      # Thin bridge untuk Rust
    ├── icons/
    └── pkg/                  # Output wasm-pack (.wasm + .js glue)
```
