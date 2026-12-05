# Security & Privacy (`SECURITY.md`)

1. **Zero Telemetry & Zero Backend Auth:** Seluruh kode Firebase Auth, Firestore, dan Lynk.id dihapus. Tidak ada data pengguna atau URL yang dikirim ke server pihak ketiga selain provider AI yang dipilih user.
2. **CSP Strict MV3:**
   - `script-src 'self' 'wasm-unsafe-eval'` (hanya mengizinkan JS & WASM lokal dalam paket ekstensi, tanpa remote script).
   - `connect-src` dibatasi ke endpoint AI (`openrouter.ai`, `generativelanguage.googleapis.com`, `api.groq.com`) dan fetch gambar lokal/tab.
3. **API Key Hygiene:**
   - Key disimpan lokal di `chrome.storage.sync` milik profil browser user.
   - Di UI Settings, key ditampilkan termasking (`...xxxx` 4 karakter terakhir).
   - Untuk distribusi publik nanti, `DEFAULT_OPENROUTER_KEY` wajib dikosongkan agar user mengisi key masing-masing.
4. **DOM Safety:** Semua output teks dari AI dirender melalui text node Leptos (otomatis escaped, zero `innerHTML` injection).
