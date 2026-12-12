# 04 — Caelum Nodes Mode: Drawers, Context Menus, Settings & Rollout

> **Scope:** Complete UI/UX and state specification for **Saved Flows Drawer**, **Pipeline History Drawer**, **Share Modal**, **Canvas & Node Context Menus**, **Nodes Settings Modal**, and the **Engineering Rollout Checklist**.

---

## 1. Top-Right Drawers & Modals

### 1.1 `Saved Flows` Drawer (`Flows` Button)
- **Geometry:** Right-docked `320px` panel (`#1A1A1C`, `border-l: #2D2D31`), overlays canvas without shifting node coordinates.
- **Tabs:** `My flows` | `Explore`.
- **Content:**
  - `Save Current Flow` CTA button at top.
  - Saved flow cards showing miniature schematic preview, flow title (`Watch Commercial Stock Pipeline`), node count (`8 nodes`), last modified timestamp, and `Load` / `Duplicate` / `Delete` actions.
  - `Explore` tab includes ready-to-use Caelum starter templates (`Trends → Magic → Flow Image → Stock CSV`, `Product Photo → Veo 3.1 Promo Video`).

### 1.2 `Pipeline History` Drawer (`Runs` Button)
- **Geometry:** Right-docked `340px` panel (`#1A1A1C`).
- **Tabs:** `Credits` | `Assets` | `Nodes`.
- **Content:**
  - `Credits`: Active Flow worker quota & daily batch usage.
  - `Assets`: Chronological grid of all generated images/videos from recent runs with one-click `Insert to Canvas` or `Download`.
  - `Nodes`: Per-run execution log (`Run #142 · 4/4 Completed · 18.4s`) with expandable per-node timing and `Re-run Pipeline` action.

### 1.3 `Share & Export` Modal (`Share` Button)
- **Geometry:** Centered `460px` modal (`#1A1A1C`, `border: #2D2D31`).
- **Actions:**
  - Copy shareable flow link / JSON snapshot (`Export Flow .json` / `Import Flow .json`).
  - Access level selector (`Private` | `Team View` | `Can Edit`).

---

## 2. Context Menus (Right-Click)

### 2.1 Canvas Right-Click Context Menu (`224px`)
Triggered on empty dot-grid right-click:
1. `Add node` (`N`) — opens Add Node Popover at cursor `(x, y)`
2. `Paste` (`⌘V`) — pastes copied nodes/edges at cursor
3. `Select all` (`⌘A`)
4. *Divider*
5. `Tidy up / Auto-layout` — runs layered DAG auto-spacing (`24px` grid-aligned)
6. `Zoom to fit` (`⇧1`) — frames all nodes inside viewport with `48px` padding
7. `Reset view` (`⌘0`) — resets zoom to `100%`

### 2.2 Node Right-Click Context Menu (`236px`)
Triggered on node header/body right-click:
1. `Run node` (`⌘↵`) — executes this node (and unresolved upstream dependencies)
2. `Prompt editor` — focuses/expands the node's prompt editor
3. `Add connected node` — opens Wire-Drop Quick Add from this node's primary output
4. `Disconnect all wires` — removes all edges attached to this node
5. *Divider*
6. `Duplicate` (`⌘D`) — clones node `+24px, +24px` offset
7. `Save to Flows` — saves selected subgraph as a reusable template
8. `Delete` (`⌫`, `#FB7185`) — removes node and attached edges (undoable)

---

## 3. Nodes Settings Modal (`Settings` Button)

- **Geometry:** `688×460px` modal with `172px` left sidebar tabs and scrollable right content pane:
  1. **General:**
     - `Default Export Folder` (`Downloads/Caelum_Exports/`, `Change` button)
     - `Auto-Save Flow Snapshots` toggle (every 30s to `chrome.storage.local`)
     - `Adobe Stock Auto-Tagging` toggle
     - `Google Flow Worker` health indicator (`Connected · bg_flow.js active`)
  2. **Canvas:**
     - `Snap Nodes to 24px Dot-Grid` toggle
     - `Wire Routing Style` (`Bezier` | `Palma`)
     - `Show Port Labels` toggle
  3. **API & Models:**
     - `Default Image Model` (`Nano Banana 2` | `Imagen 3`)
     - `Default Video Model` (`Veo 3.1`)
     - `Trends Scraper Source` (`Adobe Stock` | `Shutterstock` | `Both`)
  4. **Shortcuts:**
     - Read-only reference grid (`N` Add Node, `⌘↵` Run, `X` Cut Wire, `F` Frame, `C` Comment, `⇧1` Zoom to Fit).

---

## 4. Engineering Rollout Checklist (For Coding Agent)

1. **Phase 1 — Shell & Mode Switcher:**
   - Add `Nodes` tab at far-left of Desktop Mode top navbar; implement minimal 2-tab (`Nodes | Studio Mode`) header in Nodes Mode.
   - Build infinite `#141414` dot-grid canvas, pan/zoom controller, left vertical tool rail, and bottom bar (`Page Switcher`, `View Options`, `MiniMap`, `Zoom`).
2. **Phase 2 — Graph Engine & Wire Routing:**
   - Implement `nodes[]` / `edges[]` / `pages[]` store with `50`-step Undo/Redo and `chrome.storage.local` persistence.
   - Build SVG wire renderer supporting both `Bezier` and `Palma` paths, `Cut Wire (X)`, and `Wire-Drop Quick Add`.
3. **Phase 3 — Capture & Prompt Nodes:**
   - Wire `Image Upload`, `Tab Scrape` (`scrapeImages`), `Trends Radar` (`bg_trends.js`), `Assets Library`, `Prompt Studio 8-Layer`, `Magic Batch Expander`, `List Splitter`, `Text`, `Frame`, and `Comment`.
4. **Phase 4 — Flow Generators, Export & Overlays:**
   - Wire `bg_flow.js` worker to `Flow Image` & `Flow Video`, add `Generator Inspector Popover`, `Image Upscaler`, `Image Variations`, `Adobe Stock Metadata` (35 tags + CSV), `Flow Queue & Auto-Download` (`chrome.downloads`), plus `Saved Flows`, `Pipeline History`, `Share`, Context Menus, and `Settings Modal`.
5. **QA Verification:**
   - Verify switching `Studio Mode ↔ Nodes` preserves active prompts/assets, zero `backdrop-blur`, >=4.5:1 text contrast, and 1:1 wire alignment at `50%`, `100%`, and `150%` zoom.
