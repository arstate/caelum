# Bug & Fix Ledger (`BUG-AND-FIX.md`)

| Versi | Masalah / Bug | Akar Masalah | Solusi |
|---|---|---|---|
| `v1.2.0` | Model reasoning OpenRouter mengembalikan `content: null` | `max_tokens: 300` habis terpakai untuk token `reasoning` | Hapus batas keras `max_tokens` (auto-fit ke limit model) |
| `v1.2.0` | File upload PNG/WebP dikirim dengan MIME salah | `compressImageBase64()` selalu output JPEG, tapi `processQueue()` pakai `item.data.type` | Paksa `mimeType = 'image/jpeg'` setelah kompresi |
| `v1.2.0` | Akses diblokir login Google & kuota 100 | Gate Firebase Auth + `FREE_LIMIT = 100` | Dihapus total di `v1.3.0` & `v2.0.0` |
| `v1.2.0` | UI sidepanel berantakan & penuh scroll | `Research` tab redundant + inline CSS + kontrol Scrape & Upload bertumpuk | Gabung Scrape/Upload dalam 1 segmented card, hapus `Research` tab |
| `v2.2.0` | Kabel node (`#wires-svg`) tidak muncul saat wire drag atau load template | `<Show>` + `<For>` di dalam `<svg>` Leptos 0.7 tidak me-render elemen SVG child (`<g>`, `<path>`); selain itu `store.active_edges()` pakai `get_untracked()` | Tambah `GraphStore::active_edges_reactive()` dan ganti `<Show>/<For>` di `WireLayer` (`wire_svg.rs`) dengan reactive `Vec<_>` langsung di dalam `<svg>` |
| `v2.2.0` | `TrendsRadar` menampilkan teks promo Adobe Stock (`"Can't find it? Generate it..."`) & hanya 2 thumbnail | `bg_trends.js` menerima card promo/Firefly di `<main>` via fallback `innerText`; `TrendsRadarBody` hardcode `.take(2)` | Perketat `isChromeUiNode`/`isPromoNoise` di `bg_trends.js` + scrollable 3-kolom grid, Auto-Frame `FrameGroup`, & full 6-tab `NodesSettingsModal` |
