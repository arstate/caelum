# Caelum — Prompt Studio: Cross-Platform Auto-Update & GitHub Release Plan

## 1. Realita Teknis Chrome MV3 (Anti-Yes-Man Check)

1. **Apa yang BISA otomatis 100% di Chrome Unpacked Extension (GitHub):**
   - **Check Update Langsung di Settings:** Extension (`background.js` / WASM) fetch ke GitHub Releases API (`https://api.github.com/repos/<USER>/<REPO>/releases/latest`) untuk membandingkan `manifest.json` `version` lokal vs `tag_name` terbaru.
   - **Auto-Reload Extension (`chrome.runtime.reload()`):** MV3 memiliki API bawaan **`chrome.runtime.reload()`** yang langsung me-restart extension secara otomatis **tanpa menghapus `chrome.storage.local`** (selama folder unpacked-nya sama dan Extension ID tidak berubah).

2. **Batas Keamanan Chrome & Solusi 1-Click Auto-Replace (`Native Messaging Host`):**
   - Chrome Extension sandbox tidak boleh menimpa file di harddisk-nya sendiri secara langsung.
   - **Solusi Full Auto-Update (1-Click Replace + Auto-Restart):** Pakai **Native Messaging Host** ringan lintas OS (`updater-host`) yang dipasang **sekali** lewat installer (`install-updater.sh` di **Linux/macOS**, `install-updater.ps1` di **Windows**).
   - Begitu user klik **`Update Now`** di Settings:
     1. Extension kirim pesan via `chrome.runtime.sendNativeMessage('com.caelum.updater', { download_url, install_dir })`.
     2. Native Host download `caelum-prompt-studio-vX.Y.Z.zip` dari GitHub Releases, verifikasi file zip valid, **atomic replace** isi folder `dist/` (folder lama di-backup sementara ke `.backup` untuk rollback kalau gagal).
     3. Native Host balas `{ ok: true }` ke `background.js`.
     4. `background.js` langsung memanggil **`chrome.runtime.reload()`** -> extension otomatis restart ke versi baru!
   - **Fallback Tanpa Native Host:** Jika user belum menjalankan installer `install-updater`, tombol otomatis fallback ke **`Download Update (.zip)`** + **`Open chrome://extensions`** (tetap jalan di semua OS tanpa error).

3. **Jaminan Data Aman 100% (Zero Data Loss):**
   - Semua data user (`openrouter_keys`, `gemini_keys`, `groq_keys`, `provider`, `min_image_size`, dan `caelum_prompt_history_v1` hasil scraping & prompt) disimpan di **`chrome.storage.local`** (profil Chrome browser), **BUKAN** di dalam folder `dist/`.
   - **Kunci agar `chrome.storage.local` tidak ikut terhapus saat update:**
     - **Jangan pernah hapus & "Load unpacked" ulang** di folder baru (karena itu bikin Chrome generate Extension ID baru -> storage terpisah).
     - **Wajib timpa folder `dist/` di path yang sama persis** + panggil **`chrome.runtime.reload()`** -> Extension ID tetap sama, sehingga seluruh API key, settings, dan history scraping **100% utuh**.
   - **Schema Safety:** Semua struct di `src/state.rs` (`PersistedSettings`, `HistoryEntry`, `TrendItem`) pakai `#[serde(default)]` agar data versi lama tetap terbaca mulus di versi baru tanpa reset.

---

## 2. Alur Lengkap Sistem Update

```
[Developer Push Tag v2.1.0 ke GitHub]
        │
        ▼
[GitHub Actions Workflow (.github/workflows/release.yml)]
  ├── Install Rust + wasm32-unknown-unknown + Trunk
  ├── Run `cargo test` & `bash build.sh`
  └── Zip `dist/` -> `caelum-prompt-studio-v2.1.0.zip` -> Publish GitHub Release
        │
        ▼
[User di Windows / macOS / Linux (Chrome / Brave / Edge)]
  ├── Buka Tab Settings -> Card "App Updates"
  ├── Klik "Check for Updates"
  ├── Extension fetch `https://api.github.com/repos/<OWNER>/<REPO>/releases/latest`
  ├── Bandingkan SemVer: `local_version` (dari `chrome.runtime.getManifest().version`) vs `latest_tag`
  └── Hasil:
        ├── Up to date -> Badge "Up to date (v2.0.0)"
        └── Update tersedia -> Tampilkan versi baru + changelog singkat + tombol:
              ├── [Update & Restart Now] (jika Native Host terpasang:
              │     download ZIP -> atomic replace `dist/` -> `chrome.runtime.reload()`
              │     -> seluruh `chrome.storage.local` (API key, settings, history) TETAP UTUH)
              └── [Download Update .zip] + [Open Extensions] (fallback jika belum pasang Native Host)
```

---

## 3. Dukungan Cross-Platform (Windows, macOS, Linux)

### A. Runtime Extension (100% Cross-Platform)
- Output `dist/` adalah **WebAssembly + HTML + CSS + MV3 JS**. Tidak ada binary OS-specific di runtime, sehingga **100% identik di Chrome/Edge/Brave pada Windows, macOS (Intel & Apple Silicon), dan Linux**.
- Shortcut keyboard di `manifest.json` sudah cross-platform (`Ctrl+Shift+P` untuk Windows/Linux, `Command+Shift+P` untuk macOS).

### B. Build Script & Dev Environment (Untuk Contributor/Lokal)
- Saat ini baru ada `build.sh` (Bash untuk Linux & macOS).
- Agar bisa di-build lokal di **Windows** juga:
  - Tambah `build.ps1` (PowerShell native Windows 10/11) yang fungsinya identik dengan `build.sh`: `trunk build --release --public-url ./`, extract inline script ke `dist/wasm_init.js`, strip `integrity="..."`, copy assets & `icons/`.
  - Pastikan `build.sh` tetap kompatibel penuh di **macOS** (`#!/usr/bin/env bash`, hindari flag GNU-only seperti `sed -i` atau `cp -r` yang beda antara BSD macOS vs GNU Linux). Cek cepat: `build.sh` saat ini pakai Python 3 + `rm -rf` + `cp -r icons dist/icons` -> **sudah aman di macOS & Linux**.

---

## 4. Perubahan File yang Dibutuhkan (Implementation Plan)

### File Baru
1. `.github/workflows/release.yml`
   - Trigger: `push` tag `v*.*.*`.
   - Build `extension-rust/dist`, zip isinya, dan upload ke GitHub Release otomatis.
2. `extension-rust/build.ps1`
   - Script build ekuivalen `build.sh` khusus Windows PowerShell.
3. `extension-rust/updater/` (Cross-Platform Native Messaging Host untuk 1-Click Auto-Replace + Restart)
   - `caelum_updater.py` (Python 3 stdlib only, 0 dependency — download ZIP GitHub Releases, atomic swap `dist/` dengan `.backup` rollback, tidak menyentuh storage Chrome).
   - `install-updater.sh` (Linux & macOS: tulis manifest `com.caelum.updater.json` ke `~/.config/google-chrome/NativeMessagingHosts/` & `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/` + Brave/Chromium).
   - `install-updater.ps1` (Windows: buat wrapper `.bat` + registrasi Registry `HKCU:\Software\Google\Chrome\NativeMessagingHosts\com.caelum.updater`).

### File yang Dimodifikasi
1. `extension-rust/manifest.json`
   - Tambah `"nativeMessaging"` di `permissions` (untuk komunikasi 1-klik dengan Native Host).
   - Tambah `"https://api.github.com/*"` dan `"https://github.com/*"` / `"https://objects.githubusercontent.com/*"` di `host_permissions`.
2. `extension-rust/src/api.rs` (atau modul baru `src/updater.rs`)
   - Struct `ReleaseInfo { version, tag_name, body, download_url, html_url }`.
   - Parser SemVer sederhana (`"2.1.0"` > `"2.0.0"` tanpa crate tambahan, YAGNI).
   - Fetch `https://api.github.com/repos/<OWNER>/<REPO>/releases/latest` dengan header `Accept: application/vnd.github+json`.
3. `extension-rust/chrome_bridge.js` & `extension-rust/src/bridge.rs`
   - Expose `getAppVersion()` -> `chrome.runtime.getManifest().version`.
   - Expose `openExtensionPage()` -> buka `chrome://extensions` via `chrome.tabs.create({ url: 'chrome://extensions' })`.
4. `extension-rust/src/components/settings_tab.rs`
   - Tambah Card ke-4: **App Updates** (tampilkan current version dari `manifest.json`, tombol **`Check Updates`**, status badge, tombol **`Download Update (.zip)`**, dan tombol **`Open Extensions`**).
5. **Sanitasi API Key & Security Gate Sebelum Push GitHub (`extension-rust/src/state.rs`, `.gitignore`)**
   - Kosongkan `DEFAULT_OPENROUTER_KEY` (`pub const DEFAULT_OPENROUTER_KEY: &str = "";`) dan inisialisasi `openrouter_keys: RwSignal::new(Vec::new())` agar tidak ada secret/API key yang ikut ter-push ke GitHub.
   - Provider default tetap `Provider::OpenRouter` dengan model default `nvidia/nemotron-3.5-super-vl:free`; user isi API key sendiri di Settings (tersimpan aman di `chrome.storage.local` lokal browser masing-masing).
   - Pastikan `.gitignore` mengecualikan `target/`, `dist/`, `.env*`, dan file sementara sebelum `git push`, serta lakukan secret scan (`sk-or-`, `AIza`, `gsk_`) di seluruh repo.

---

## 5. Checklist Sebelum Eksekusi Implementasi

- [ ] Konfirmasi **username & nama repo GitHub** target (contoh: `username/caelum-prompt-studio`) agar URL `api.github.com/repos/...` langsung akurat.
- [ ] Konfirmasi eksekusi **Full Auto-Replace (`nativeMessaging` + `chrome.runtime.reload()` + `install-updater.sh`/`.ps1`)** dengan fallback download `.zip`.
- [ ] Kosongkan `DEFAULT_OPENROUTER_KEY` di `src/state.rs` dan jalankan secret scan sebelum `git init` / `git push` (plus revoke/rotate key lama yang sempat dipakai lokal kalau perlu).
