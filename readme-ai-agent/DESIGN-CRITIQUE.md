# Design Critique (`DESIGN-CRITIQUE.md`)

## Audit UI Lama (`v1.2/v1.3`) vs Target (`v2.0 macOS Glass`)

| Aspek | Kondisi Lama (AI Slop) | Target Baru (macOS Rounded Glass Monochrome) |
|---|---|---|
| **Palet Warna** | `#4F46E5` Indigo-500 di atas putih terang | `#09090B` Obsidian + `rgba(24,24,27,0.72)` blur glass + aksen `#FAFAFA` |
| **Ikon & Label** | Campuran emoji (`🤖`, `🔒`, `⚡`) + SVG | 100% ikon stroke monokrom `1.5px` konsisten, zero emoji |
| **Navigasi** | 5 tab statis dengan border bawah biru | 4 tab macOS Segmented Pill dengan sliding indicator smooth |
| **Kepadatan Layout** | Scrape & Upload dipisah jauh, scroll panjang | 1 card sumber gambar dengan toggle `Scrape | Upload` + sticky action bar |
| **Animasi** | `btnHighlight` pulse infinite norak | `cubic-bezier(0.22, 1, 0.36, 1)` 220ms–280ms + `scale(0.97)` press + reduced-motion guard |
