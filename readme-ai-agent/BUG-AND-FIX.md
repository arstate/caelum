# Bug & Fix Ledger (`BUG-AND-FIX.md`)

| Versi | Masalah / Bug | Akar Masalah | Solusi |
|---|---|---|---|
| `v1.2.0` | Model reasoning OpenRouter mengembalikan `content: null` | `max_tokens: 300` habis terpakai untuk token `reasoning` | Hapus batas keras `max_tokens` (auto-fit ke limit model) |
| `v1.2.0` | File upload PNG/WebP dikirim dengan MIME salah | `compressImageBase64()` selalu output JPEG, tapi `processQueue()` pakai `item.data.type` | Paksa `mimeType = 'image/jpeg'` setelah kompresi |
| `v1.2.0` | Akses diblokir login Google & kuota 100 | Gate Firebase Auth + `FREE_LIMIT = 100` | Dihapus total di `v1.3.0` & `v2.0.0` |
| `v1.2.0` | UI sidepanel berantakan & penuh scroll | `Research` tab redundant + inline CSS + kontrol Scrape & Upload bertumpuk | Gabung Scrape/Upload dalam 1 segmented card, hapus `Research` tab |
