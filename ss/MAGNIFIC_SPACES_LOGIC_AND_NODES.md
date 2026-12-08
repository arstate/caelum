# Magnific Spaces — Scraped Architecture, Node Logic & UI Mechanics

> **Source:** Live DOM & interaction audit of `https://www.magnific.com/app/spaces/a1ab5f02-9ef5-4894-a785-6d7f71fbdf19`
> **Visual References:** 40+ full & cropped PNG screenshots in `ss/`

---

## 1. Canvas & Engine Architecture
- **Engine:** Vue 3 + Vue Flow (`.vue-flow__viewport`, `.vue-flow__node`, `.vue-flow__edge`, `.vue-flow__handle`).
- **World Transform:** Pan & zoom operate on `.vue-flow__viewport` (`transform: translate3d(x, y, 0) scale(z)`).
- **LOD (Level of Detail) Optimization:**
  - When zoomed out (`z < ~0.6`), `.vue-flow__handle` switches to `.spaces-handle-lod` and internal node control docks collapse/hide to keep 60fps.
  - Above `0.6x` or when selected, full internal controls (`stepper`, `model trigger`, `ratio`, `resolution`, `settings`, `run`) render inside the bottom dock.
- **Settings (`crop-31-settings-modal.png`):**
  - `Helper lines` (alignment snap guides)
  - `Rich tooltips` (hover preview cards)
  - `Node names when zoomed out` (keeps `[icon] Node Name #1` legible above card)
  - `Edge path type`: `Bezier` (smooth cubic curve) vs `Palma` (orthogonal rounded routing)
  - `When deleting a node with instances`: `Ask` | `Delete them` | `Keep as nodes`

---

## 2. Node Types & Exact Port Contracts (Scraped `data-handleid`)

| Node Type | Left Input Ports (`pos="left"`) | Right Output Ports (`pos="right"`) | Internal Controls & Floating Bar |
|---|---|---|---|
| **Media / Image Card** (`4cfcbf07...`, `29e1c620...`) | `—` (Source node) | `output` (Image) | Resolution badge (`2823 × 5016`), Status pill (`No status`) |
| **Text Node** (`Text #2`, `Text #3`) | `image`, `video`, `audio`, `text` | `text` | Multi-line editor + top floating bar (`Edit`, `Color`, `Paragraph`, `B`, `I`, `List`, `...`) |
| **Image Generator** (`Image Generator #1`) | `reference` (Image), `prompt` (Text) | `output` (Image) | `+` Add ref, `@Video Generator` ref cards, Prompt input, `[- x1 +]` batch, `Model` (`Auto`, `Google Nano Banana 2.1`, `Magnific One`, `GPT 2.6`, `Seedream 5.5/5 Pro`, `Qwen Image 3.0 Pro`), `Aspect Ratio` (`Auto`, `1:1`, `16:9`, `9:16`, `2:3`, `3:4`, `1:2`, `2:1`, `4:5`, `3:2`, `4:3`), `Resolution` (`1K`, `2K`, `4K`), `Settings` drawer (`Style`, `Templates`, `Prompt`, `1:1`, `1K`), `▶ Run` |
| **Video Generator** (`Video Generator #1`) | `references`, `video-reference`, `last-frame`, `first-frame`, `prompt` | `start-frame`, `end-frame`, `output`, `audio-output` | `+` Add ref, `[- x1 +]`, `Model`, `Aspect`, `Duration` (`15s`), `Resolution` (`1080p`), `Sound` toggle, `Settings`, `▶ Run` |
| **Multi-Input Composite / Flow App** (`71e4beb6...`) | Dynamic `input-<uuid>-1..6` | `output-<uuid>-7` | Encapsulated reusable Flow (`Flows` drawer) |

---

## 3. Edge & Connection Rules
- **Edge ID Format:** `<sourceNodeId>:<sourceHandleId>-><targetNodeId>:<targetHandleId>` (e.g. `b1c27f42-...:start-frame->3190866d-...:reference`).
- **Port Type Matching:**
  - `text` output -> `prompt` input (Text/Generator).
  - `output` / `start-frame` / `end-frame` (Image) -> `reference` / `first-frame` / `last-frame` input.
- **Wire Drag-to-Empty-Space (`crop-18-wire-drop-quick-add.png`):** Dropping an active wire on empty canvas opens a **Quick-Add Node** popover filtered to compatible downstream nodes, automatically wiring the new node on insert.
- **Cut Tool (`Scissors` in Left Rail):** Click/drag across any `.vue-flow__edge` to sever the connection.

---

## 4. Popover, Dropdown & Dropup Inventory (`ss/` Map)
- **Top Bar:**
  - `crop-08-space-title-menu.png`: `Open as folder`, `New space`, `Duplicate space`, `Rename`, `Change cover`, `Move space >`, `Backups`, `Export`, `File naming...`
  - `crop-23-run-in-agent.png`: Agent runner promo / integration
  - `06-flows-panel.png`: `My flows` / `Explore` + `+ Create flow`
  - `07-history-panel.png`: Workflow execution run history
  - `08-share-modal.png`: Invite, Link permission (`Can view`), Duplicate/Copy link
  - `crop-24-account-menu.png`: Plan (`Free`), `Upgrade`, `Create your team`, `Language`, `Theme`, `Use AI code`, `Log out`
- **Left Tool Rail (`crop-03`):**
  - `+` Add Node (`02-add-node-menu.png`, `crop-06-add-node-with-hover-card.png`, `full-01-add-node-see-all.png`)
  - `Cursor` (Select/Move), `Hand` (Pan), `Scissors` (Cut wire / Connection tool), `Frame / Sticky / Draw / Stickers`, `Comment`, `Undo`, `Redo`, `Settings` (`crop-31-settings-modal.png`)
- **Node Controls & Popups:**
  - Floating Top Action Bar (`crop-12`, `crop-21`): `[ ▶ | v | Connect v | Note | Trash | ... ]`
  - Right-click Node Context Menu (`crop-13-node-context-menu.png`): `Duplicate`, `Copy`, `Paste`, `Share >`, `Add to flow`, `Lock`, `Delete`
  - Model Picker (`crop-14-model-picker-popover.png`): Search + `FEATURED` + `All models`
  - Aspect Ratio (`crop-15-aspect-ratio-popover.png`): Visual ratio icons + labels
  - Generator Side Settings (`crop-19-generator-settings-popover.png`): `Model`, `Style`, `Templates`, `Prompt`, `Ratio`, `Resolution`
- **Bottom Corner Controls:**
  - Left: `Page 1` switcher (`crop-09-page-switcher-menu.png`) with `+ New` page
  - Right: `Give feedback`, `Learn more`, `View options` (`crop-10-view-options-popover.png`: `Show connections`, `Bezier` / `Palma`), `MiniMap` (`03-minimap-open.png`), `Zoom` (`crop-11-zoom-popover.png`: `⌘+`, `⌘-`, `⌘0`, `D`, `F`)
