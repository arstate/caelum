# Plan: Trends v2 — Thumbnail Image Preview + Asset Type Filter + Auto-Close Tab Group + Stitch UI

## 1. Tambahan Fitur Baru
- **Thumbnail Image di Setiap Trend Card (`thumb_url`):**
  - Saat `extractTrendsData` jalan di Adobe Stock / Shutterstock, selain `term`, `demand`, `growth`, `results`, `url`, `asset_type`, ambil juga **`thumb_url`** (URL thumbnail gambar/preview dari item/card trend tersebut).
  - User bisa langsung lihat visual trend-nya (bukan cuma teks), plus **1-klik Send Thumbnail ke Studio** (buat langsung di-reverse-prompt) atau **1-klik Send Keyword ke Magic**.
- **Asset Type Filter:**
  - `All`, `Images` (Photos), `Vectors`, `Illustrations`, `Videos`.
  - Masing-masing map ke query filter resmi Adobe Stock (`filters[content_type:photo]=1`, `zip_vector=1`, `illustration=1`, `video=1`) dan URL/tab Shutterstock Trends (`/trends`, `/trends/images`, `/trends/vectors`, `/trends/video`).
- **Auto-Close Tab & Tab Group (`Keep Tab Open = OFF`):**
  - Saat `Keep Tab Open = OFF`: tab otomatis ditutup setelah extract selesai (kecuali kena CAPTCHA).
  - Saat user mengubah toggle `Keep Tab Open` dari `ON -> OFF`: background worker langsung menutup semua tab di group `Adobe • *` dan `SS • *` lewat `closeTrendsTabs`.

---

## 2. Alur Eksekusi
1. **Desain UI via Google Stitch (Sekarang):**
   - Pakai prompt di `STITCH_TRENDS_UI_PROMPT.md` di Google Stitch untuk generate desain UI Trends Tab yang konsisten 100% sama Caelum Obsidian-Crimson-Orange glassmorphism.
   - Setelah lu kirim balik hasil UI/HTML/screenshot dari Stitch ke gw, gw implementasikan ke `trends_tab.rs` + `styles.css`.
2. **Backend & Data Pipeline (`background.js`, `chrome_bridge.js`, `bridge.rs`, `state.rs`):**
   - Update `TrendItem` (`thumb_url`, `asset_type`, `category`), `TREND_URLS` + `assetType` builder, `extractTrendsData` (ambil `thumb_url` + `asset_type` + metrik), dan `closeTrendsTabs` handler.
3. **Verifikasi & Push GitHub:**
   - `cargo test` + `bash build.sh` + `node --check` + push ke `arstate/caelum`.
