# User Flow & State Architecture (`USER-FLOW.md`)

## 1. End-to-End User Flow (Mermaid)

```mermaid
flowchart TD
    A[Klik Icon / Ctrl+Shift+P] --> B[Buka Side Panel - Tab Studio]
    B --> C{Pilih Sumber Gambar}
    C -->|Scrape Page| D[background.js: executeScript allFrames]
    D --> E[Filter >= minSize & Deduplicate URL]
    C -->|Upload File| F[Input File / Drag & Drop]
    E --> G[Pilih Gambar -> Masuk Queue]
    F --> G
    G --> H[Atur Mode, Style, & Enhance Popover]
    H --> I[Klik Generate]
    I --> J[Rust Canvas2D Compress -> JPEG Base64]
    J --> K{Provider Active}
    K -->|OpenRouter| L[POST openrouter.ai/api/v1/chat/completions]
    K -->|Gemini| M[POST generativelanguage.googleapis.com]
    K -->|Groq| N[POST api.groq.com/openai/v1/chat/completions]
    L & M & N --> O[Parse English Prompt + Negative Prompt]
    O --> P[Render Result Card + Copy / Export .txt]

    B --> Q[Tab Magic]
    Q --> R[Input Ide + Count + Style]
    R --> K

    B --> S[Tab Trends]
    S --> T[Scrape Shutterstock Trends]
    T --> U[Klik Keyword -> Auto-fill Magic Tab]
    U --> Q
```

## 2. State Machine Per Proses Queue (Rust Signals)

| State | Kondisi UI | Aksi User Tersedia |
|---|---|---|
| `Idle` | Queue kosong / siap dipilih | Scrape, Upload, ubah Settings |
| `Queued(N)` | `N > 0` item dipilih | Klik `Generate (N)`, hapus item, atur Enhance |
| `Processing(i, N)` | Progress bar aktif, card `i` status `Analyzing...` | Tunggu / Cancel queue |
| `Completed` | Card tampilkan `Prompt` + `Negative Prompt` | Copy per card, Copy All, Export `.txt` |
| `Error(msg)` | Card tampilkan error spesifik (misal 429/network) | Retry item gagal / ganti API key |
