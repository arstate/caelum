# 02 — Caelum Nodes Mode: Catalog, Capture, Prompt & Utility Nodes

> **Scope:** Exact UI, port compatibility, and Caelum extension logic for **Add Node Catalog**, **Wire-Drop Quick Add**, and all **10 non-generator nodes** (`Capture & Input` + `Prompt, Magic & Utilities`).

---

## 1. Add Node System (`N` Key or `+` Rail Button)

### 1.1 Left-Docked Add Node Popover (`308px` wide)
- **Search Input:** Instant fuzzy filter across node titles, model names, and Caelum module names (`scrapeImages`, `bg_trends.js`, `bg_flow.js`).
- **Category Pills:** `All` | `Capture` | `Prompt` | `Image` | `Video` | `Utilities` | `Export`.
- **Sections:**
  - `Capture & Media`: `Image Upload`, `Tab Scrape`, `Trends Radar` (`Live` badge), `Assets Library`.
  - `Nodes`: `Google Flow Image` (pinned), `Google Flow Video` (`New` badge), `Prompt Studio 8-Layer`, `Magic Batch Expander`, `Text / Note`, `List Splitter`, `Image Upscaler`, `Adobe Stock Metadata`, `Flow Queue & Download`.
- **Hover Description Card (`236px` wide):** Appears to the right of the hovered row showing icon, module source, description, `Inputs` summary, and `Outputs` summary.
- **Footer:** Keyboard hints (`N Open`, `↑↓ Nav`, `↵ Insert`) + `See All` button.

### 1.2 Full Catalog Modal ("See All")
- `664×444px` centered/docked modal displaying all **16 Caelum nodes** in a 3-column categorized grid (`Capture & Input`, `Prompt & Utilities`, `Flow & Stock Export`) with port badges (`OUT: Img`, `OUT: Batch`, `Txt + Img`, `POS + NEG`, `OUT: List`, `Nano / Im3`, `Veo 3.1`, `CSV / ZIP`). Clicking any card inserts it at viewport center.

### 1.3 Wire-Drop Quick Add
- When the user drags a wire from an output port and releases on empty canvas:
  1. Render a dashed `#3B82F6` Bezier wire to the drop point.
  2. Open a `248px` **Connect to Node** popover filtered **only to nodes with a compatible input port** for that source port type (`image` → `Flow Image`, `Flow Video`, `Upscaler`, `Variations`, `Stock Metadata`).
  3. Clicking an item or pressing `↵` spawns the node at `(dropX, dropY)` and auto-creates the edge.

---

## 2. Port Compatibility Matrix

| Source Port Type | Compatible Target Input Ports |
| :--- | :--- |
| `image` | `Prompt Studio (Img)`, `Flow Image (Ref)`, `Flow Video (Start/End)`, `Upscaler (Img)`, `Variations (Img)`, `Stock Metadata (Img)`, `Auto-Download (File)` |
| `text` | `Prompt Studio (Txt)`, `Magic Expander (Seed)`, `Flow Image (T)`, `Flow Video (T)`, `Stock Metadata (Prompt)` |
| `list` | `List Splitter (List)`, `Flow Image (List)` (triggers batch fan-out) |
| `video` | `Flow Video (Ref Video)`, `Auto-Download (File)` |
| `audio` | `Flow Video (Audio)` |
| `metadata` | `Auto-Download (CSV/JSON)` |

---

## 3. Capture & Input Nodes (Detailed Spec)

### 3.1 `Image Upload` Node (`image-upload`)
- **UI:** `248px` wide, header with dimensions (`1024×1024`), image preview well (`object-cover`), `Replace` / `Paste` action bar.
- **Behavior:** Supports OS file drag-and-drop, `Ctrl/Cmd+V` clipboard paste, and `<input type="file" accept="image/*">`. Stores DataURL / Blob URL in `node.data.imageUrl`.
- **Ports:** `OUT: image`.

### 3.2 `Tab Scrape` Node (`tab-scrape` — `scrapeImages`)
- **UI:** `248px` wide, active tab URL badge, `All` / `Clear` header buttons, `3×2` thumbnail grid with `#3B82F6` 2px selection borders, footer counter (`4 / 6 selected`).
- **Extension Hook:** Calls `chrome.tabs.query({ active: true, currentWindow: true })` and executes `scrapeImages` content script to return `{ url, width, height }[]`.
- **Ports:** `OUT: image` (selected array / batch).

### 3.3 `Trends Radar` Node (`trends-radar` — `bg_trends.js`)
- **UI:** `252px` wide, `Live` orange badge, segmented toggle (`Adobe Stock` | `Shutterstock`), clickable trending keyword pills (`Brushed Titanium`, `Warm Caustics`), 2-column trend reference thumbnails, `Refresh` trigger.
- **Extension Hook:** Dispatches `{ type: 'FETCH_TRENDS', source: 'adobe_stock' | 'shutterstock', query }` to `bg_trends.js`.
- **Dual Output Ports:**
  - Top Port (`T`, `text`): Emits selected trend keywords joined as prompt tags.
  - Bottom Port (`Img`, `image`): Emits selected trend thumbnail URLs as visual references.

### 3.4 `Assets Library` Node (`assets-library`)
- **UI:** `252px` wide, `Brand Kit` badge, 3-column saved asset grid, `Browse` button opening full asset picker.
- **Ports:** `OUT: image`.

---

## 4. Prompt, Magic & Utility Nodes (Detailed Spec)

### 4.1 `Prompt Studio 8-Layer` Node (`prompt-studio`)
- **UI:** `584px` wide (when expanded), two-column forensic editor:
  - Left well: `POS · 8-LAYER FORENSIC` (Subject, Lens, Lighting, Material, Composition, Color, Atmosphere, Quality).
  - Right well: `NEG · EXCLUSIONS` (artifacts, neon glow, watermark, distortion).
  - Header controls: Style Preset dropdown (`Auto / Match Reference ▾`) + `Enhance` (`#FF7A1A` button).
- **Selected State:** Blue `#3B82F6` border + floating pill toolbar centered above the node (`Edit`, `Color dot`, `Run ▶`, `Duplicate`, `Delete`).
- **Ports:** `IN: text`, `IN: image` → `OUT: text` (`P` compiled POS+NEG payload).

### 4.2 `Magic Batch Expander` Node (`magic-expander`)
- **UI:** `286px` wide, `x6` variation count badge, `Seed:` input well, scrollable list of generated forensic variations (`1. Studio Rim...`, `2. Obsidian Slate...`).
- **Behavior:** Takes `Seed` text (or upstream `Prompt Studio` / `Trends` text) and expands into `N` (4–10) distinct prompt variations using Caelum's Magic LLM endpoint.
- **Ports:** `IN: text` → `OUT: list` (array of prompt strings).

### 4.3 `List Splitter` Node (`list-splitter`)
- **UI:** `282px` wide, `6 Queued` amber badge, `Fan-Out Mode: Parallel → Flow`, indexed rows `[0] Studio Rim · Ready`, `[1] Obsidian Slate · Ready`, `[2..5] Batch Queue`.
- **Behavior:** Iterates over incoming `list` items and dispatches them sequentially or in parallel to connected downstream `Flow Image` / `Flow Video` nodes.
- **Ports:** `IN: list` → `OUT: text` (streamed per item).

### 4.4 `Text / Note` (`text-note`), `Frame / Group` (`frame-group`), `Comment Pin` (`comment-pin`)
- **`Text / Note`:** Minimalist editable textarea node for raw prompt snippets or client briefs (`OUT: text`).
- **`Frame / Group` (`F`):** Dashed container (`rgba(24,24,27,0.72)`, `border: 1px dashed #34343A`, `border-radius: 18px`) with editable stage title (`1. CAPTURE & INPUT`) and node counter. Dragging the frame moves all enclosed nodes together.
- **`Comment Pin` (`C`):** Collaboration card with author avatar, timestamp, note body, and `Resolve` toggle.
