# DESIGN.md — Caelum Desktop Fullscreen UI Redesign

> **Scope:** Memperbaiki tampilan Caelum Prompt Studio saat dibuka di **Desktop Fullscreen Tab** (`>= 960px` / `1440×900`) tanpa merusak layout **Side Panel** (`360px–440px`).

---

## 1. Diagnosis: Kenapa UI Sekarang Terlihat Jelek di Fullscreen

1. **Sidepanel Stretched Syndrome (`max-width: 1120px` 1-Kolom):**
   - Layout 400px cuma dilebarkan jadi 1120px (`01-base-tokens.css` baris 135).
   - Akibatnya tombol pill (`Scrape Page`, `Scan Active Tab Images`, `Generate Prompts`) melar jadi **sosis 1000px** yang secara ergonomis & visual terlihat aneh.
2. **Dead Void 55% di Layar Bawah:**
   - Karena semua kontrol ditumpuk vertikal di atas, separuh bawah layar `1440×900` kosong melompong hanya berisi kabut radial merah-oranye.
3. **Orphaned Bottom Dock:**
   - Floating dock di bawah cocok untuk Side Panel sempit (dekat jari/cursor bawah), tapi di layar `1440×900` terlihat terisolasi sendirian di dasar layar kosong.
4. **Over-Pilling & Heavy Glass Fog:**
   - Hampir semua elemen pakai `border-radius: 9999px` bertumpuk di dalam card `border-radius: 18px` dengan blur + radial glow besar. Di layar lebar, ini mengurangi ketajaman kontras dan terasa seperti widget mobile yang dipaksa jadi desktop app.

---

## 2. Arsitektur Solusi: Dual-Mode Responsive (`Sidepanel` vs `Desktop Split`)

Gunakan CSS breakpoint `@media (min-width: 960px)` (plus class deteksi opsional `body.is-fullscreen-tab`) agar:
- **`< 960px` (Chrome Side Panel):** Tetap 1 kolom + Bottom Dock seperti sekarang.
- **`>= 960px` (Desktop Fullscreen Tab):** Otomatis berubah menjadi **2-Pane Pro Workspace** (`100vh` locked, zero dead void).

### A. Layout Grid Desktop (`>= 960px`)
```text
+-----------------------------------------------------------------------+
| [Cat] Caelum   |  [ Studio | Magic | Flow | Trends | History ]  | [⤢][⚙]|  <- 56px Top Bar
+------------------------+----------------------------------------------+
| LEFT RAIL (400px)      | RIGHT STAGE (1fr / ~980px)                   |
|                        |                                              |
| [Source: Scrape|Upload]|  STAGE HEADER: Generated Prompts  [Copy All] |
| [Scan Active Tab]      |  +----------------------------------------+  |
| [Adobe Stock Metadata] |  | #01 [Thumb]  [Copy] [Neg] [Send Flow]  |  |
|------------------------|  | PROMPT: 8-layer forensic English...    |  |
| QUEUE (flex: 1)        |  | NEGATIVE: ...                          |  |
| 3-col square thumbs    |  | METADATA: Title + Keyword Chips        |  |
|                        |  +----------------------------------------+  |
|------------------------|  (atau Empty State terstruktur: Quick Start  |
| [Mode] [Style]         |   + Recent History + Dropzone)               |
| [Enhance] [Generate]   |                                              |
+------------------------+----------------------------------------------+
```

### B. Perubahan Komponen Kunci di Desktop (`>= 960px`)
1. **Top Navbar + Tab Navigation Unified:**
   - Pindahkan `.dock-wrap` / 5 tab (`Studio`, `Magic`, `Flow`, `Trends`, `History`) ke tengah `.top-navbar` pada `>= 960px`.
   - Hapus bottom floating dock di desktop agar ruang vertikal 100% milik workspace.
   - Tombol Fullscreen di kiri Settings berubah jadi indikator/tombol **"Close Tab"** atau **"Compact"** saat sudah berada di tab penuh.
2. **Left Control Rail (`width: 390px–420px`, `flex-shrink: 0`):**
   - Semua tombol CTA (`Scan Active Tab Images`, `Generate Prompts`) otomatis proporsional (~360px, bukan 1000px).
   - Queue card mendapat `flex: 1` dengan grid thumbnail **3 kolom** (`grid-template-columns: repeat(3, minmax(0, 1fr))`) dan scroll internal.
   - Panel `Mode + Style + Enhance + Generate` selalu menempel rapi di bawah rail (sticky/pinned bottom of left pane).
3. **Right Output Stage (`flex: 1`, `min-width: 0`, `overflow-y: auto`):**
   - Khusus menampung hasil **Generated Prompts**, **Metadata Chips**, **Magic Batch Results**, **Trends Grid**, atau **History Archive** dalam grid 1–2 kolom dengan panjang baris optimal (`max-width: 68ch` untuk teks prompt).
   - **Empty State Pro:** Jika belum ada output, tampilkan dropzone terpusat + 3 langkah cepat + daftar History terakhir (bukan ruang kosong).

---

## 3. Design Tokens Refinement (Desktop Clarity)

| Token / Elemen | Lama (Sidepanel) | Baru (Desktop Fullscreen) | Alasan |
|---|---|---|---|
| `--bg-canvas` | `#0D0303` + 2 orb besar 100% | `#0A0809` + ambient glow halus 6% di top-left saja | Mengurangi kabut merah berlumpur di layar 1440px |
| `--bg-surface` | `rgba(22, 10, 13, 0.72)` + `blur(20px)` | `#120F11` (92% solid, `blur(12px)` ringan) | Teks prompt panjang lebih tajam & minim GPU overhead |
| `--border-hairline` | `rgba(239, 248, 255, 0.14)` | `rgba(255, 255, 255, 0.09)` | Garis pemisah panel lebih elegan, tidak berisik |
| Control Radius | `9999px` (semua tombol/input jadi pil) | `10px` untuk button/input/dropdown; `14px` untuk card; `9999px` hanya untuk badge & segmented tabs | Menghilangkan kesan "tombol sosis" saat lebar > 300px |
| CTA Primary | Full-width gradient bar | `#FF7A1A` solid crisp dengan teks `#0A0809` semibold + hover `#FF9240` | Kontras tinggi (WCAG AAA) dan fokus visual jelas |

---

## 4. Rencana Implementasi di Codebase Caelum (`extension-rust/`)

Saat siap dieksekusi ke kode Caelum (bisa via CSS + JS patch langsung di `dist/` atau di `src/` + `styles/`):
1. **`styles/07-desktop-fullscreen.css`** (media query `@media (min-width: 960px)`):
   - `.app-shell` diubah ke `max-width: 100%; height: 100vh; overflow: hidden; padding: 68px 16px 16px;`.
   - `.tab-panel` pada Studio/Magic/Flow diubah menjadi `display: grid; grid-template-columns: 400px minmax(0, 1fr); gap: 16px; height: 100%;`.
   - `.dock-wrap` diposisikan ke `top: 10px; bottom: auto; z-index: 60;` (sejajar di tengah `.top-navbar`) sehingga menyatu jadi Desktop Top Navigation Bar.
   - Left rail cards (`source`, `queue`, `controls`) dikelompokkan di kolom 1; `#results-section` / output cards di kolom 2 (`grid-column: 2; grid-row: 1 / span 3; overflow-y: auto;`).
2. **Radius Discipline:** Override `border-radius: 10px` pada `.btn-primary`, `.btn-scan`, `.segmented-control`, dan `.glass-card` (`14px`) khusus di `@media (min-width: 960px)`.
3. **Empty State Placeholder:** Tambahkan empty-state card terstruktur di kolom kanan saat `#results-section` kosong agar tidak ada area mati.
