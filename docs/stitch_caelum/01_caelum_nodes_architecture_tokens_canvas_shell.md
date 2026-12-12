# 01 — Caelum Nodes Mode: Architecture, Design Tokens & Canvas Shell

> **Target:** Implement **Caelum Nodes Mode** seamlessly inside the Caelum v2.2 Chrome Extension (`extension-rust/`) alongside the existing Desktop/Side Panel views (`Studio`, `Magic`, `Flow`, `Trends`, `History`, `Settings`).
> **Visual Benchmark:** Magnific Spaces monochrome dot-grid node workspace + Caelum dark obsidian/amber brand identity.

---

## 1. Visual Design System & Strict Rules

### 1.1 Color Tokens (Opaque Monochrome Dark)
| Role | Hex | Usage |
| :--- | :--- | :--- |
| **Canvas Ground** | `#141414` | Infinite workspace background |
| **Dot Grid Pattern** | `#262626` | `radial-gradient(#262626 1.5px, transparent 1.5px)`, `background-size: 24px 24px` |
| **Top Navbar Surface** | `#0A0809` | Unified 56px top bar (`border-b: rgba(255,255,255,0.09)`) |
| **Navbar Pill Track** | `#120F11` | Segmented mode switcher & action button containers |
| **Toolbar / Popover Surface** | `#1A1A1C` | Left vertical rail, Add Node popover, Inspector, Context menus, Settings modal (`border: #2D2D31`) |
| **Node Card Surface** | `#1E1E20` | Default node body (`border: 1px solid #2E2E32`, `border-radius: 14px`) |
| **Node Input Well** | `#161618` / `#242428` | Prompt boxes, search inputs, inner wells (`border: #2C2C32`) |
| **Selection & Active Wire** | `#3B82F6` | Selected node border (`1.5px solid #3B82F6`), active ports, Bezier/Palma wires |
| **Caelum Primary Accent** | `#FF7A1A` | Active `Nodes` tab pill (`text-[#0A0809]`), `Run` lightning icon, `Trends` Live badge |
| **Text Primary** | `#F4F4F5` / `#EFF8FF` | Node titles, headings, primary labels |
| **Text Secondary** | `#A1A1AA` / `#94949E` | Subtitles, metadata, keyboard hints (**minimum `#94949E` on `#1A1A1C` for >=4.5:1 WCAG contrast**) |
| **Semantic Status** | `#34D399` (Success) · `#FB7185` (Error/Stock) · `#FBBF24` (List/Queue) · `#A78BFA` (Prompt/AI) | Port badges & status pills only |

### 1.2 Surface & Typography Rules
- **ZERO Glassmorphism / Blur:** Never use `backdrop-filter: blur(...)` or `backdrop-blur-*`. Every panel, node, drawer, and modal is 100% solid opaque.
- **ZERO Drop-Shadow Blobs:** Separation comes from crisp `1px` borders (`#2D2D31`, `#2E2E32`) and deliberate surface stepping (`#141414` → `#1A1A1C` → `#1E1E20`).
- **Fonts:**
  - UI & Headings: `Inter` (`400`, `500`, `600`)
  - Technical / Dimensions / Shortcuts / Counts: `JetBrains Mono` with `font-variant-numeric: tabular-nums`
- **Icons:** Lucide Icons (`stroke-width: 1.5` default, `1.75` active).

---

## 2. Unified Top Application Bar (`56px` Fixed Header)

Must feel like **one unified app** when switching between **Studio Mode** and **Nodes Mode**:

### 2.1 Desktop Mode Navbar (`Studio`, `Magic`, `Flow`, `Trends`, `History`)
- **Left:** Caelum Cat Emblem (`28×28`, `app_logo_painting_cat.svg`) + `Caelum` (`16px` semibold) + `v2.2` pill.
- **Center (6-Tab Pill Switcher, far-left `Nodes` tab):**
  - `Nodes` | `Studio` | `Magic` | `Flow` | `Trends` | `History`
- **Right:** `Side Panel` collapse button + `Settings` gear button.

### 2.2 Nodes Mode Navbar (Minimal 2-Tab Clean Bar)
- **Left:** Identical Caelum Cat Emblem + `Caelum` + `v2.2` pill.
- **Center (Minimal 2-Tab Pill Switcher):**
  - `Nodes` (Active `#FF7A1A` pill, dark `#0A0809` text)
  - `Studio Mode` (Returns immediately to the last active Desktop tab without losing graph state)
- **Right Action Group:**
  1. `Run` (`#FF7A1A` zap icon) — executes the entire DAG or selected node.
  2. `Flows` — toggles the right-hand Saved Flows drawer.
  3. `Runs` — toggles the right-hand Pipeline History & Credits drawer.
  4. `Share` — opens Share / Export JSON modal.
  5. `Side Panel` — collapses/docks to Chrome Side Panel mode.
  6. `Settings` — opens Nodes Settings Modal.

---

## 3. Left Floating Vertical Tool Rail

- **Position:** `left: 16px`, vertically centered (`top: 50%; transform: translateY(-50%)`), `width: 44px`, `border-radius: 9999px`, `background: #1A1A1C`, `border: 1px solid #2A2A2D`.
- **Tools (Top to Bottom):**
  1. `+` (`N`) — Toggle **Add Node Popover** (turns into white circle `#F4F4F5` with dark `×` when open).
  2. `Select` (`V`) — Pointer selection & box-marquee select (default active: white circle `#F4F4F5` with `#141414` icon).
  3. `Pan` (`H`) — Drag canvas viewport (also triggered by holding `Space` or Middle-Mouse drag).
  4. `Cut Wire` (`X`) — Click or drag across any SVG wire to sever connection.
  5. `Frame` (`F`) — Draw or spawn a dashed Group Frame container (`1. Capture`, `2. Prompt`, etc.).
  6. `Comment` (`C`) — Place a Comment Pin annotation anywhere on the canvas.
  7. *Divider (`1px` `#2A2A2D`)*
  8. `Undo` (`⌘Z`) & `Redo` (`⌘⇧Z`) — 50-step command history stack.
  9. `Canvas Settings` — Quick open Canvas tab in Settings Modal.

---

## 4. Infinite Canvas Viewport, Wire Engine & Bottom Controls

### 4.1 Pan, Zoom & Grid Snapping
- Maintain `viewport = { x: number, y: number, zoom: number }` (`0.25` to `2.0`).
- Apply CSS transform on `#nodes-world`: `transform: translate(${x}px, ${y}px) scale(${zoom})`.
- Dot-grid background (`#dot-grid-canvas`) translates and scales `background-position` and `background-size` (`24 * zoom`) in sync with `viewport` so dots stay anchored to world coordinates.
- Snap node drag coordinates to `24px` increments when `snapToGrid` is enabled.

### 4.2 SVG Wire Engine (`Bezier` vs `Palma`)
- Render an `<svg id="wires-svg">` layer at `z-index: 10` (`pointer-events: none` on SVG, `pointer-events: stroke` on `<path>` for hover/cut).
- **Bezier Mode (Default):**
  ```js
  const dx = Math.max(Math.abs(x2 - x1) * 0.5, 48);
  const d = `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}`;
  ```
- **Palma Mode (Stepped Right-Angle):**
  ```js
  const midX = (x1 + x2) / 2;
  const d = `M ${x1} ${y1} L ${midX} ${y1} L ${midX} ${y2} L ${x2} ${y2}`;
  ```
- **Port Coordinate Calculation:** Compute port center in world-space directly from `node.x`, `node.y`, and the port element's offset inside the node (`portRect.left - nodeRect.left` divided by `zoom`) so wires never drift across zoom levels.

### 4.3 Bottom Bar Controls
- **Bottom-Left (`left: 16px, bottom: 16px`):** `Page 1 ▾` button → opens **Page Switcher Popover** (`Page 1`, `Page 2`, `+ New Page`). Each page stores its own isolated `nodes[]` and `edges[]`.
- **Bottom-Right (`right: 16px, bottom: 16px`):**
  1. `View Options` (`eye` icon) → opens **View Options Popover** (`Show connections`, `Bezier | Palma`, `Show dot-grid`).
  2. `MiniMap` (`map` icon) → toggles **MiniMap** (`220×142px`) showing schematic node blocks + live blue viewport rectangle (clickable/draggable to pan).
  3. `Zoom` (`100% ▾`) → opens **Zoom Popover** (`Zoom in ⌘+`, `Zoom out ⌘-`, `Zoom to fit ⇧1`, `100%`, `50%`).

---

## 5. Core Graph State Schema (TypeScript Reference)

```ts
export type PortType = 'text' | 'image' | 'video' | 'audio' | 'list' | 'metadata' | 'any';

export interface NodePort {
  id: string;
  label: string;
  type: PortType;
  direction: 'in' | 'out';
}

export interface CanvasNode {
  id: string;
  type:
    | 'image-upload' | 'tab-scrape' | 'trends-radar' | 'assets-library'
    | 'prompt-studio' | 'magic-expander' | 'text-note' | 'list-splitter'
    | 'frame-group' | 'comment-pin'
    | 'flow-image' | 'flow-video'
    | 'image-upscaler' | 'image-variations' | 'stock-metadata' | 'auto-download';
  title: string;
  x: number;
  y: number;
  width: number;
  status: 'idle' | 'running' | 'success' | 'error';
  data: Record<string, unknown>;
  outputs?: Record<string, unknown>;
}

export interface CanvasEdge {
  id: string;
  sourceNodeId: string;
  sourcePortId: string;
  targetNodeId: string;
  targetPortId: string;
}

export interface WorkspacePage {
  id: string;
  name: string;
  nodes: CanvasNode[];
  edges: CanvasEdge[];
  viewport: { x: number; y: number; zoom: number };
}
```
