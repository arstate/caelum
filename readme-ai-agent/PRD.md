# Product Requirements Document (`PRD.md`)

## 1. Tujuan Produk
Menyediakan Chrome Extension Side Panel yang **100% gratis, tanpa login, cepat, dan rapi** untuk mengekstrak gambar dari halaman web atau file lokal lalu menghasilkan **English Image/Video Prompt + Negative Prompt** via OpenRouter (`nvidia/nemotron-3.5-super-vl:free`), Gemini, atau Groq.

## 2. Fitur Wajib (Scope v2.0.0)
1. **Zero Auth & Zero Paywall:** Langsung pakai saat dibuka; tidak ada overlay login, tidak ada batas 100 kuota.
2. **Studio Tab (Image-to-Prompt):**
   - Scrape gambar dari tab aktif (`>= minImageSize`, deduplikasi URL).
   - Upload multi-file lokal (`jpg`, `png`, `webp`) -> otomatis resize max `1024px` & kompres JPEG `0.85`.
   - Mode `Image` & `Footage`, Style preset, dan popover `Enhance` (Faithful/Improve/Creative, Lighting, Lens, Custom Negative).
   - Output **English-only** dalam format `Prompt:` + `Negative Prompt:` dengan `max_tokens` auto-fit.
3. **Magic Tab (Idea-to-Prompt):** Konversi ide teks menjadi `1–10` variasi prompt + negative prompt.
4. **Trends Tab:** Ambil keyword trending Shutterstock dan kirim 1-klik ke Magic Tab.
5. **Settings Tab:** Pilih provider, custom OpenRouter model slug, manajemen multi-key dengan rotasi otomatis, dan preferensi ukuran gambar minimum.

## 3. Glossary
- **Side Panel:** Panel samping persisten Chrome MV3 (`chrome.sidePanel`).
- **Auto-Fit Max Tokens:** Mengosongkan parameter `max_tokens` pada request OpenRouter agar model reasoning tidak terpotong di tengah proses berpikir.
- **Thin JS Bridge:** Layer JavaScript minimal untuk menjembatani Chrome Extension APIs ke Rust WASM.
