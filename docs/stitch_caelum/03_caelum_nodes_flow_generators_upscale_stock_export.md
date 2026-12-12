# 03 — Caelum Nodes Mode: Flow Generators, Post-Processing & Stock Export

> **Scope:** Implementation spec for **DAG Pipeline Execution**, **Google Flow Image & Video Generators (`bg_flow.js`)**, **Generator Inspector Popover**, **Image Upscaler & Variations**, **Adobe Stock Metadata**, and **Flow Queue & Auto-Download**.

---

## 1. DAG Execution Engine (`Run` Pipeline & Per-Node `Run`)

1. **Topological Sort:** When user clicks `Run` in the top navbar (or `⌘↵` on a selected node), compute upstream dependencies via Kahn's algorithm on `edges[]`.
2. **Data Propagation:**
   - Each node reads its resolved inputs from connected upstream `sourceNode.outputs[sourcePortId]`.
   - When `List Splitter` feeds a generator, the runner executes the generator once per list item and collects all outputs into the node's gallery grid.
3. **Node Execution States:**
   - `idle`: Default `#2E2E32` border.
   - `running`: Animated progress bar inside node footer + `#FF7A1A` status pill (`Rendering 2/4...`).
   - `success`: Outputs rendered as thumbnails/video preview + `#34D399` ready badge.
   - `error`: `#FB7185` border + inline retry button with error message from `bg_flow.js`.

---

## 2. Google Flow Generator Nodes (`bg_flow.js`)

### 2.1 `Google Flow Image Generator` (`flow-image`)
- **Header (`single-line`, `whitespace-nowrap`):**
  - Left: Image icon + `Flow Image #1`
  - Right: Model pill (`Nano Banana 2 ▾`), Ratio (`4:5`), Resolution (`2K`), Batch (`x4`), Gear button (`Inspector`).
- **Body:**
  - `2×2` generated output grid (with `#1..#4` index pills; clicking any thumbnail opens lightbox or sets it as primary output).
  - Multi-Reference thumbnail strip (`+` button to attach local/upstream refs).
  - Inline prompt preview bar + `#FF7A1A` `Run` button.
- **Ports:**
  - `IN`: `text` (`T`), `image` (`Ref`), `list` (`List`).
  - `OUT`: `image` (generated image or batch).
- **Worker Payload (`bg_flow.js`):**
  ```json
  {
    "type": "FLOW_GENERATE_IMAGE",
    "model": "nano-banana-2",
    "prompt": "...",
    "negativePrompt": "...",
    "aspectRatio": "4:5",
    "resolution": "2K",
    "batchSize": 4,
    "referenceImages": ["..."]
  }
  ```

### 2.2 `Google Flow Video Generator` (`flow-video`)
- **Header:** Video icon + `Flow Video #1` + `Veo 3.1 ▾` + `16:9` + `10s` + `Sound On/Off` toggle.
- **Body:** `16:9` video preview player with play button, timecode overlay (`00:04 / 00:10 · 1080p · 24fps`), inline prompt bar, and `Render` button.
- **5 Left Input Ports:**
  1. `T` (`text`) — Motion/scene prompt
  2. `Start` (`image`) — Start Frame
  3. `End` (`image`) — End Frame
  4. `Vid` (`video`) — Reference Video
  5. `Aud` (`audio`) — Audio Track
- **Output Port:** `OUT: video` (`.mp4` blob/URL).

### 2.3 Generator Inspector Popover (Gear Button)
Clicking the Gear button on any generator opens a `276px` docked Inspector Popover with live sub-pickers:
- **Model Picker:** `Nano Banana 2` (Pinned), `Imagen 3` (Google), `Veo 3.1` (New).
- **Style & `@Reference`:** Style dropdown (`Auto`, `Editorial`, `Product Macro`) + `@reference` token slot (`@watch_01`).
- **Aspect Ratio Grid:** `1:1`, `4:5`, `16:9`, `9:16`, `3:2`, `2:3`.
- **Resolution Pills:** `1K`, `2K`, `4K` (for Video: `720p`, `1080p` + Duration `5s`, `10s`, `15s`).

---

## 3. Post-Processing Nodes

### 3.1 `Image Upscaler` (`image-upscaler`)
- **UI:** `476px` wide, `4x UltraSharp` badge, `1024 → 4096×4096` mono readout, interactive **split before/after slider** (`1K` left / `4K` right), `Scale Factor` (`2x` / `4x`), `Detail Pass` (`Micro-Grain`), and `Ready` status.
- **Ports:** `IN: image` → `OUT: image`.

### 3.2 `Image Variations / Editor` (`image-variations`)
- **UI:** `276px` wide, `Restyle` / `Inpaint` mode pill, 3-thumbnail variation strip, `Denoise Strength` slider (`0.00–1.00`, default `0.65`).
- **Ports:** `IN: image` → `OUT: image`.

---

## 4. Commercial Export & Stock Automation Nodes

### 4.1 `Adobe Stock Metadata` (`stock-metadata`)
- **UI:** `476px` wide, `35 Ranked Tags` counter.
  - **Commercial Stock Title:** Editable input (max 200 chars, SEO-optimized).
  - **Keyword Chips:** 12–35 ranked tags with one-click remove/add.
  - **Category:** Auto-classified Adobe Stock category (`Business & Lifestyle`, `Technology`, etc.).
  - **Actions:** `Copy All Tags` (copies comma-separated tags to clipboard) + `Export CSV` (downloads Adobe Stock-compliant CSV: `Filename,Title,Keywords,Category,Releases`).
- **Ports:** `IN: image` (and optional `text`) → `OUT: metadata` (`CSV`).

### 4.2 `Flow Queue & Auto-Download` (`auto-download`)
- **UI:** `476px` wide, `Auto-Save ON` green pill, destination path display (`Downloads/Caelum_Exports/`), live file list (`watch_titanium_01_4K.png · Saved · 12.4 MB`, `watch_travertine_stock.csv · Saved · 4.2 KB`).
- **Extension Hook:** Uses `chrome.downloads.download({ url, filename: 'Caelum_Exports/' + name, conflictAction: 'uniquify' })` automatically whenever upstream `image`, `video`, or `metadata` (`CSV`) nodes complete.
- **Ports:** `IN: any` (`image` / `video` / `metadata`).
