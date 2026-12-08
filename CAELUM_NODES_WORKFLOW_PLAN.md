# Caelum — Monochrome Node Workspace Workflow Plan

> **Visual Reference:** 12 live captures from `magnific.com/app/spaces` saved in `ss/` (`01-canvas-overview.png` through `12-text-node-selected.png`).
> **Architecture Goal:** Caelum Desktop (`sidepanel.html?mode=full`) in lightweight **solid monochrome dark-grey** mode — **0 gradients, 0 transparency, 0 backdrop-blur, 0 WebGL shaders**.

---

## 1. Exact Measured Visual Tokens (Audited via Live DOM)

| Token | Measured Value | Usage |
|---|---|---|
| **Canvas Background** | `#0F0F0F` (`rgb(15, 15, 15)`) + `#262626` `1.5px` dot-grid (`24px` spacing) | Infinite pan/zoom world stage |
| **Node Card / Popover Surface** | `#1C1C1E` / `#1E1E20` (100% opaque, `backdrop-filter: none`) | Node containers, left rail, popovers, drawers |
| **Card Border & Radius** | `1px solid #2E2E32`, `border-radius: 16px` | Default unselected node & modal shell |
| **Selected Node Border** | `1.5px solid #3B82F6` | Active selected node (`04`, `11`, `12`) |
| **Port Handle Circle** | `#2B2B2B` (`rgb(43, 43, 43)`), `24px` (primary) / `18px` (secondary), `1px solid #3D3D42` | External left input & right output ports |
| **Bezier / Palma Wire** | `#6F8BF7` (`rgb(111, 139, 247)`), `2px–3px` stroke (inactive `#4B5588`) | SVG cubic Bezier or orthogonal Palma wires |
| **Primary CTA / Active Tool** | Solid `#F4F4F5` fill + `#0F0F0F` ink | Active cursor tool, `Share` / `Export` button |
| **Typography** | `Inter` / `SF Pro Display` (`#F4F4F5` primary, `#A1A1AA` secondary, `#71717A` muted) | Crisp tabular numerals on zoom & batch counters |

---

## 2. Inspected UI Components & Interactions (`ss/` Reference Map)

1. **Top Header Bar (`48px–56px` solid `#141416`, `1px solid #242426` bottom):**
   - **Left:** `<` Back to Side Panel · Project badge · Breadcrumb `Personal project > Untitled Space` (inline rename).
   - **Right:** `Run Pipeline` icon · `History` drawer toggle (`ss/07-history-panel.png`) · `Flows` / Templates drawer (`ss/06-flows-panel.png`) · Solid white `Share / Export` pill (`ss/08-share-modal.png`) · Side Panel switcher.
2. **Left Floating Vertical Tool Rail (`ss/01`, `ss/02`):**
   - `+` Add Node -> opens searchable **Node Library Popover** (`ss/02-add-node-menu.png`) with category pills (`Image | Video | Audio | 3D | Utilities`), `MEDIA` (`Upload`, `Tab Scrape`), `NODES` (`Image Generator`, `Assistant`, `Text`, `Trends Radar`, `Image Upscaler`), Pin toggle, and keyboard footer (`N Open · ↑↓ Navigate · ↵ Insert`).
   - `Cursor` (Select/Move, active solid white circle), `Hand` (Pan), `Scissors` (Cut wire), `Frame` (Group box), `Comment`, `Undo`, `Redo`, `Settings`.
3. **Node Container & Floating Contextual Bar (`ss/11`, `ss/12`):**
   - Title & icon sit **outside above** the top-left corner (`[icon] Node Name #1`, `11px #A1A1AA`).
   - Selecting a node reveals a solid floating toolbar **above** the card:
     - **Generator Node (`ss/11`):** `[ ▶ Run | v | Link | Duplicate | Delete | ... ]`
     - **Text Node (`ss/12`):** `[ Edit | Color | Paragraph | B | I | List | ... ]`
   - Internal bottom dock of **Image Generator**: `[+]` ref button + mini ref thumbnails, prompt line, `[ - x1 + ]` batch, `[ Model v ]` searchable list, `[ 1:1 v ]` ratio, `[ 1K v ]` resolution, settings gear, and `▶` Run button.
4. **Bottom-Left & Bottom-Right Controls (`ss/03`, `ss/04`, `ss/05`, `ss/09`):**
   - **Bottom-Left:** `Page 1 v` space/page switcher (`ss/09-pages-menu.png`).
   - **Bottom-Right:** `View options` (`Show connections`, `PATH: Bezier / Palma` — `ss/04`), `MiniMap` toggle (solid `#1C1C1E` box with blue viewport rect — `ss/03` & `ss/11`), and `Zoom` menu (`Zoom in ⌘+`, `Zoom out ⌘-`, `Zoom 100% ⌘0`, `Zoom to fit D`, `Zoom to selection F` — `ss/05`).

---

## 3. Caelum Feature Mapping (100% Extension Parity)

| Node | Caelum Backend | Ports (In -> Out) | Key Action |
|---|---|---|---|
| **Tab Scrape** | `scrapeImages` (`targetTabId`) | `— -> Image` | Pick open browser tab & scrape images |
| **Image Upload** | Local file / clipboard | `— -> Image` | Drop/upload local reference image |
| **Trends Radar** | `scrapeTrends` (`background: true`) | `— -> Text, Image` | Fetch Adobe Stock / Shutterstock trends |
| **Text / Prompt** | Manual / `Studio` forensic / `Magic` | `Text, Image -> Text` | Forensic POS/NEG prompt or idea expansion |
| **Google Flow** | `bg_flow.js` (`generateFlowImage`) | `Text, Image -> Image` | Batch `x1–x4`, Nano Banana 2.1, aspect ratio |

---

## 4. Performance & Animation Rules (Lightweight 60fps)

- **Zero Blur / Zero Gradient:** No `backdrop-filter`, no `linear-gradient` on UI cards/wires, no `velaris_bg.js` WebGL loop while in Nodes mode.
- **Single GPU Layer:** Pan & zoom only mutate `transform: translate3d(panX, panY, 0) scale(zoom)` on `.nodes-world`.
- **Crisp Micro-Transitions Only:** `120ms ease-out` on border-color and hover fills (`#262629`), zero continuous idle CSS animations except subtle dashed dash-offset on active running wires.
