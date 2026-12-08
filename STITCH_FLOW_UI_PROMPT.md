# Google Stitch UI Prompt — Caelum "Flow Generate" Tab

Copy and paste the prompt below directly into **Google Stitch** to generate the UI concept matching **Caelum — Prompt Studio**.

---

```text
Design a sleek, high-craft dark Chrome Extension Side Panel UI screen (viewport width 400px, height 840px) for an AI image generation tab called "Flow Generate" inside the app "Caelum — Prompt Studio".

VISUAL STYLE & COLOR SYSTEM (STRICT):
- Aesthetic: Obsidian & Crimson/Ember Liquid Frosted Glass ("Velaris Glass"), macOS-inspired precision, zero generic purple/indigo (#6366f1 is strictly forbidden), zero emojis anywhere in the UI.
- Background Canvas: Deep obsidian #0D0303 with subtle organic crimson (#FF0055) and warm ember (#FF7A1A) ambient glow behind frosted glass cards.
- Glass Cards: Translucent dark surface rgba(22, 10, 13, 0.72) with backdrop blur (20px), 1px hairline border rgba(239, 248, 255, 0.14), top inner specular highlight inset 0 1px 0 rgba(239, 248, 255, 0.16), border-radius 18px.
- Typography: SF Pro Display / Inter sans-serif, crisp off-white #EFF8FF (95% opacity) primary text, #8E8489 muted uppercase micro-labels (10px, letter-spacing 0.08em), tabular numerals for ratios and counts.
- Icons: Minimal 1.5px stroke monochrome SVG icons (Lucide style).

LAYOUT STRUCTURE (TOP TO BOTTOM):
1. Floating Top Navbar (pill-shaped frosted glass, fixed top):
   - Left: Minimal glowing orange-crimson cat emblem + "Caelum" title (20px semibold).
   - Right: Circular frosted glass Settings gear icon button.

2. Main Glass Control Card ("Flow Image Studio"):
   - Card Header:
     - Left: Small crimson sparkle/wand icon + title "Flow Image Studio".
     - Right: Primary CTA pill button "Generate" with warm orange-ember gradient (#FF7A1A to #FF0055 glow), white/dark-ink high-contrast label, tactile pill radius 9999px.
   - Section A — Flow Project URL:
     - Micro-label: "FLOW PROJECT URL"
     - Full-width pill input (height 36px, radius 9999px, dark well rgba(16, 6, 8, 0.68), 1px hairline border) with placeholder "https://flow.google.com/project/..." and a small inline connection status dot + "Linked" pill badge on the right.
   - Section B — Prompt Input:
     - Micro-label: "PROMPT"
     - Compact rounded dark textarea (radius 14px, 3–4 lines) with placeholder "Describe what you want Google Flow to generate..." and a subtle bottom-right micro action pill "Paste from Studio".
   - Section C — Flow Generation Settings (2x2 clean grid, matching pill heights 36px):
     - Row 1 Left: "MODEL" -> Frosted pill dropdown showing "Nano Banana 2.1" with chevron.
     - Row 1 Right: "ASPECT RATIO" -> Frosted pill dropdown showing "16:9 Widescreen" with aspect frame icon + chevron.
     - Row 2 Left: "THINKING" -> Compact 3-segment frosted pill track: [ Low | Medium | High ] with "High" active in elevated glass pill.
     - Row 2 Right: "BATCH" -> Compact 4-segment frosted pill track: [ x1 | x2 | x3 | x4 ] with "x4" active in warm ember accent pill.

3. Generated Results Section (below control card):
   - Sub-header row: "GENERATED OUTPUTS" on left + "4 images • Nano Banana 2.1" muted tabular counter on right.
   - Full-width single-column hero result cards (16:9 / aspect-matched rounded 16px media cards stacked vertically with 10px gap):
     - Show realistic dark-luxury AI generated artwork previews (e.g., ethereal deep-space nebula and moody architectural lighting).
     - Top-left overlay: frosted rank badge "1" + model/ratio pill "16:9 • High".
     - Top-right overlay: compact frosted MultiButton icon cluster [ Grid/Studio | Download | External Link ] that expands labels on hover.
     - Bottom-left subtle gradient scrim with 1-line truncated prompt caption.

4. Floating Bottom Navigation Dock (pill-shaped frosted glass, fixed bottom with progressive blur behind it):
   - 5 compact pill tabs: [ Studio | Magic | Flow (active expanded orange-ember pill with text "Flow") | Trends | History ].

Keep spacing tight and balanced for a 400px Chrome side panel, with generous internal card padding (14px), crisp contrast, and zero clutter.
```
