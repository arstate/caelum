# Design System: macOS Rounded Glass Monochrome Dark (`STYLE-GUIDE.md`)

## 1. Prinsip Anti-AI-Slop
- **DILARANG:** Warna aksen `#6366f1` / `#4F46E5` (ungu/indigo generik), emoji di tombol/label UI, shadow neon warna-warni, atau animasi infinite pulse yang mengganggu.
- **WAJIB:** Permukaan gelap berlapis (*elevated obsidian*), kaca buram halus (*frosted glass*), border hairline 1px transparan, ikon vektor stroke monokrom `1.5px` (Lucide style), dan kontras teks WCAG >= 4.5:1.

---

## 2. Token Warna (Monochrome Obsidian & Frosted Glass)

| Token | Nilai | Fungsi |
|---|---|---|
| `--bg-canvas` | `#09090B` (oklch `0.14 0.005 285`) | Latar utama side panel |
| `--bg-glass` | `rgba(24, 24, 27, 0.72)` | Card & container utama (`backdrop-filter: blur(20px) saturate(160%)`) |
| `--bg-glass-elevated` | `rgba(39, 39, 42, 0.65)` | Input, dropdown, segmented control track |
| `--bg-glass-hover` | `rgba(63, 63, 70, 0.55)` | Hover state tombol sekunder & card |
| `--border-hairline` | `rgba(255, 255, 255, 0.08)` | Garis tepi luar semua glass card |
| `--border-highlight` | `inset 0 1px 0 rgba(255, 255, 255, 0.07)` | Kilau tipis tepi atas ala kaca macOS |
| `--text-primary` | `#FAFAFA` | Judul, teks aktif, CTA utama |
| `--text-secondary` | `#A1A1AA` | Label, deskripsi, ikon non-aktif |
| `--text-muted` | `#71717A` | Placeholder, metadata |
| `--cta-bg` | `#FAFAFA` | Tombol aksi utama (kontras tinggi monokrom) |
| `--cta-text` | `#09090B` | Teks di atas tombol aksi utama |
| `--status-ok` | `#D4D4D8` (atau `#34D399` titik kecil 6px) | Indikator status siap tanpa norak |
| `--status-err` | `#F87171` | Pesan error API / validasi |

---

## 3. Geometri, Radius & Tipografi
- **Border Radius:**
  - Card / Panel: `16px`
  - Input / Select / Result Box: `12px`
  - Segmented Pill / Button: `9999px` (pill) atau `10px` (compact button)
- **Tipografi:**
  - Font UI: `-apple-system, BlinkMacSystemFont, "SF Pro Text", "Inter", system-ui, sans-serif`
  - Font Prompt / Code / Key: `"SF Mono", ui-monospace, Menlo, monospace`
  - Angka & Counter: `font-variant-numeric: tabular-nums`

---

## 4. Koreografi Animasi Smooth (60fps GPU-Only)
Hanya animasikan `transform` dan `opacity` (plus `grid-template-rows` untuk accordion):
1. **Segmented Tab Pill:** Sliding indicator menggunakan `transform: translateX(...)` dengan `transition: transform 280ms cubic-bezier(0.22, 1, 0.36, 1)`.
2. **Tab Content Crossfade:** `opacity: 0 -> 1` + `translateY(6px -> 0)` selama `220ms cubic-bezier(0.22, 1, 0.36, 1)`.
3. **Tactile Button Press:** `:active { transform: scale(0.97); transition: transform 100ms ease-out; }`.
4. **Card Entry:** Stagger ringan `40ms` per kartu hasil (maks 5 kartu pertama) via `@keyframes fadeSlideUp`.
5. **Unified Async Loading Button Standard (WAJIB untuk semua tombol proses lama):**
   - Semua tombol async (`Generate Prompts`, `Scan Active Tab Images`, `Generate Variations`, `Fetch Trends`, dll) **WAJIB** menggunakan class `.tactile.shiny-btn` dan animasi `.is-loading` yang **100% seragam** seperti `Fetch Trends`:
     - `--shiny-bg: #17080C` (obsidian fill)
     - `--shiny-highlight: #FF0055` (neon crimson)
     - `--shiny-secondary: #FF7A1A` (amber orange)
     - `--shiny-shine: #EFF8FF` (ice white highlight)
     - Rotating `conic-gradient` border + diagonal shimmer `::after` + transisi `opacity 650ms cubic-bezier(0.25, 1, 0.5, 1)` + icon **diam** (tanpa `.spin-once`).
   - Wajib terisolasi per tombol via `state.busy_source` (`Some("scan" | "upload" | "generate" | "magic" | "trends")`) agar klik satu tombol tidak membuat tombol lain ikut masuk `.is-loading`.
6. **Accessibility:** Wajib bungkus aturan transisi dengan `@media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation-duration: 0.01ms !important; transition-duration: 0.01ms !important; } }`.
