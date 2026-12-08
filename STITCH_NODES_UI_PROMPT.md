# Google Stitch UI Prompt — Caelum Monochrome Node Workspace

> **Reference Screenshots:** Attach `ss/10-zoom-to-fit-full.png`, `ss/02-add-node-menu.png`, `ss/11-image-generator-selected.png`, and `ss/12-text-node-selected.png` when prompting Google Stitch / v0 / Figma AI.

---

```text
Design a desktop web workspace UI (1440x900) for "Caelum — Node Workspace", an AI creative pipeline editor.

STRICT VISUAL & PERFORMANCE RULES (NON-NEGOTIABLE):
- ZERO gradients anywhere on the canvas, nodes, buttons, wires, or popovers.
- ZERO transparency, ZERO rgba glassmorphism, ZERO backdrop-filter blur. Every surface must be 100% solid opaque color.
- Strict monochrome dark-grey palette with crisp blue (#3B82F6 / #6F8BF7) used ONLY for active node selection borders, connected Bezier wires, and the MiniMap viewport box.

EXACT SOLID COLOR TOKENS:
- Infinite Canvas Background: #0F0F0F with #262626 1.5px dot-grid spaced every 24px.
- Top Header Bar: #141416 with 1px solid #242426 bottom border.
- Node Cards, Tool Rail, Popovers & Drawers: Solid #1C1C1E (or #1E1E20) with 1px solid #2E2E32 border, border-radius 16px, zero drop-shadow blur.
- Input Wells, Search Bars & Hover Rows: Solid #262629 with 1px solid #343438 border.
- External Port Circles: Solid #2B2B2B, 1px solid #3D3D42 border, 24px circle with 13px monochrome outline icon inside.
- Connected Wires: Solid #6F8BF7 2px smooth cubic Bezier curves.
- Primary Text: #F4F4F5; Secondary Text: #A1A1AA; Muted Hints: #71717A.
- Active Tool / Share Pill: Solid #F4F4F5 background with #0F0F0F dark text.
- Selected Node Ring: 1.5px solid #3B82F6.

LAYOUT ARCHITECTURE (1440x900):
1. Top Header Bar (height 52px, solid #141416):
   - Left: "<" back icon button | Project badge | Breadcrumb "Personal project > Caelum Studio".
   - Right: Run lightning icon | History clock icon | Solid white "Share" pill button | Flows/Sidepanel icon | Circular avatar "A".

2. Left Floating Vertical Tool Rail (left 16px, vertically centered, width 44px, solid #1C1C1E, 1px border #2E2E32, pill radius 9999px):
   - Monochrome 1.5px stroke icons stacked vertically:
     - "+" (Add Node)
     - Cursor arrow (active: solid #F4F4F5 circle with #0F0F0F icon)
     - Hand (Pan)
     - Scissors (Cut wire)
     - Frame box
     - Comment bubble
     - Undo / Redo
     - Settings gear
   - When "+" is active, show a solid #1C1C1E "Add Node" popover beside the rail with Search input at top, category pills [ Image | Video | Audio | 3D | Utilities ], "MEDIA" section (Upload, Tab Scrape), "NODES" section (Image Generator, Assistant, Text, Trends Radar, Image Upscaler), and bottom hint bar "↑↓ Navigate • ↵ Insert • See all".

3. Bottom Corner Controls:
   - Bottom-Left: Solid pill dropdown "Page 1 v" (#1C1C1E, 1px border #2E2E32).
   - Bottom-Right: Compact MiniMap panel (#1C1C1E, 1px border #2E2E32, blue viewport frame) above a compact pill row with Help, View Options (Bezier / Palma path toggle), MiniMap icon, and Zoom "74% v".

4. Infinite Dot-Grid Canvas with Left-to-Right Connected Nodes:
   - Node titles sit OUTSIDE above the top-left corner of each card in 11px #A1A1AA text with a tiny 12px icon.
   - Left Column — Source Media Cards:
     - Two stacked vertical 9:16 portrait image cards (rounded 16px, 1px border #2E2E32) with realistic editorial photography and a circular Image output port attached outside the top-right edge.
   - Middle Column — Text / Prompt Node ("Text #1"):
     - Solid #1C1C1E card (width 280px, radius 16px, 1px border #2E2E32) showing multi-line prompt text and a circular [T] output port outside its top-right edge.
   - Right Column — Selected "Image Generator #1" Node:
     - Floating Action Bar 10px ABOVE the card (solid #1C1C1E pill, 1px border #2E2E32): [ ▶ | v | Link | Duplicate | Trash | ... ].
     - Card has 1.5px solid #3B82F6 selection border, solid #1C1C1E fill, width 320px, height 300px, radius 16px.
     - External Left Input Ports (outside left edge): circular [T] Text port and circular [Image] Reference port.
     - External Right Output Port (outside top-right edge): circular [Image] output port.
     - Inside Bottom Control Area:
       - Reference row: "+" square button + 2 mini reference thumbnails.
       - Prompt input line: "Describe the image you want to generate..." in #71717A.
       - Compact bottom control row: "[ - x1 + ]" batch stepper, "[ Nano Banana 2.1 v ]" model selector pill, "[ 1:1 v ]" ratio pill, "[ 1K v ]" resolution pill, gear icon, and a solid #F4F4F5 circular "▶" run button on the right.

Keep the entire interface ultra-flat, razor-sharp, monochrome dark grey, with zero gradients, zero transparency, and zero blur.
```
