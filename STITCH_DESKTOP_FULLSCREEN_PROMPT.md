# Google Stitch UI Prompt — Caelum Desktop Fullscreen Mode (1440×900)

Copy and paste the prompt below directly into **Google Stitch** to generate the redesigned **Desktop Fullscreen** layout for **Caelum — Prompt Studio**.

---

```text
Redesign "Caelum — Prompt Studio" from a stretched single-column Chrome side panel into a high-craft, pro-grade Desktop Fullscreen Workspace (1440×900) for AI prompt engineering, image reference scraping, and Adobe Stock metadata generation.

CRITICAL PROBLEMS TO FIX FROM THE OLD LAYOUT:
- Do NOT stretch mobile/sidepanel controls into 1100px-wide giant pills ("Generate Prompts", "Scan Active Tab Images").
- Do NOT leave 55% of the screen as empty blurred void at the bottom.
- Do NOT orphan a tiny floating bottom dock at the bottom center of a 1440px desktop screen.

VISUAL STYLE & COLOR SYSTEM:
- Aesthetic: Pro Dark Creative Studio (inspired by Raycast, Linear, and Magnific Studio) retaining Caelum's signature warm ember identity without muddy full-screen fog.
- Background Canvas: Deep obsidian #0A0809 with a restrained, subtle warm ember radial glow (#FF7A1A at 6% opacity, #FF0055 at 4% opacity) anchored only behind the top-left brand area — 90% of the canvas stays clean, high-contrast dark neutral.
- Surfaces: Crisp layered dark panels (#120F11 primary surface, #0D0B0C recessed input well, #1A1518 elevated hover/active), 1px hairline borders rgba(255, 255, 255, 0.09), subtle top specular edge rgba(255, 255, 255, 0.08), radius 14px for workspace panels and 10px for inner controls (reserve full 9999px pills ONLY for small badges, status dots, and segmented tabs).
- Accent: Warm Ember #FF7A1A (primary CTA, active states) with #EFF8FF crisp off-white primary text, #9E969A secondary text, #6E666A muted micro-labels (10px uppercase, tracking 0.08em).
- Typography: Inter / SF Pro Display, tabular-nums for all counters/ratios, Lucide 1.5px stroke monochrome SVG icons, zero emojis anywhere.

DESKTOP FULLSCREEN LAYOUT (1440×900, 100vh FIXED WORKSPACE — NO DEAD VOID):

1. UNIFIED TOP APPLICATION BAR (Height 56px, full width with 20px side padding, subtle bottom hairline border):
   - Left: Caelum glowing orange-crimson cat emblem (28px) + "Caelum" wordmark (16px semibold) + subtle version pill "v2.2".
   - Center: Integrated 5-tab segmented navigation pill [ Studio (active, warm ember pill) | Magic | Flow | Trends | History ]. Moving tabs here eliminates the orphaned bottom dock on desktop.
   - Right: Compact utility cluster — "Side Panel" collapse icon button (replaces fullscreen button when already in fullscreen tab) + "Settings" gear icon button.

2. TWO-PANE SPLIT WORKSPACE (Below Top Bar, fills remaining height `calc(100vh - 56px)` with 16px outer padding and 16px column gap):

   LEFT PANE — CONTROL & QUEUE RAIL (Fixed width 400px, full height, vertical flex stack with 12px gap):
   - Card 1: Source & Capture (compact, zero giant bars):
     - Header: "INPUT SOURCE" micro-label + segmented toggle [ Scrape Page | Upload File ].
     - Primary scan action: Clean 38px full-rail-width button "Scan Active Tab Images" with scan icon + keyboard shortcut hint `⌘⇧S`.
     - Metadata toggle row: "Adobe Stock Metadata" + subtle "Tags + EXIF" label + compact ember toggle switch (ON).
   - Card 2: Reference Queue (Flexible height `flex: 1`, minimum 220px):
     - Header: "Reference Queue" + tabular counter "3 / 8 selected" on left, compact text actions "All" and "Clear" on right.
     - Grid: Clean 3-column thumbnail grid (1:1 square thumbnails, 10px radius) showing sample photographic references with crisp ember selection ring + checkmark badge on selected items, and an inline "+ Drop or paste image" dashed slot at the end.
   - Card 3: Generation Controls (Pinned at bottom of Left Rail):
     - 2-column compact row:
       - Left: "MODE" segmented pill [ Image | Video ].
       - Right: "STYLE" sleek dropdown "Auto (Match Reference)" with chevron.
     - Action footer row: Compact icon+text button "Enhance" (left, 38px height) + Primary Ember CTA button "Generate Prompts" (right, `flex: 1`, 38px height, warm ember #FF7A1A fill, high-contrast dark ink #0A0809 semibold text, sparkle icon).

   RIGHT PANE — LIVE STUDIO OUTPUT STAGE (`flex: 1`, ~980px wide, scrollable inner canvas):
   - Stage Header Bar:
     - Left: "Generated Prompts" title (15px semibold) + active badge "3 References • Image Mode".
     - Right: Quick actions [ Copy All | Export JSON | Clear Output ].
   - Output Feed (2-column responsive grid or stacked forensic cards with generous readable line-length):
     - Show 2 realistic generated prompt cards side-by-side or cleanly stacked:
       - Each card has:
         - Top strip: Small 40×40 reference thumbnail + filename/index badge "#01" + model tag "Nemotron 3.5 VL" + action buttons [ Copy Prompt | Copy Negative | Send to Flow ].
         - Section 1 — "PROMPT" (10px uppercase muted label): Crisp 8-layer forensic English prompt paragraph (13px, line-height 1.55, max-width 68ch for easy reading).
         - Section 2 — "NEGATIVE PROMPT" (10px uppercase muted label): Muted red-tinted well containing clean negative constraints.
         - Section 3 — "ADOBE STOCK METADATA" (compact 2-column sub-grid):
           - `TITLE`: Concise commercial stock title + copy icon.
           - `KEYWORDS`: Clean wrap of clickable tag chips (e.g., `editorial portrait`, `natural light`, `minimalist studio`, `35mm film`, `+24 more`) + "Copy All Tags" pill.
   - If empty state is shown instead, render a refined centered empty canvas inside the Right Pane with a subtle dashed dropzone, 3 quick-start step chips (`1. Scan or Drop Image` -> `2. Pick Mode & Style` -> `3. Generate 8-Layer Prompt`), and recent history quick-load pills—never an empty black void.

Ensure crisp alignment, disciplined spacing (12px–16px), no oversized 1000px-wide pill buttons, and balanced visual density suitable for a power-user desktop creative tool.
```
