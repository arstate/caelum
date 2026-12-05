# Google Stitch UI Prompt — Caelum Trends Tab (Side Panel 380px)

Copy-paste prompt di bawah ini ke **Google Stitch** (`stitch.withgoogle.com`):

---

```text
Design a sleek, dark-mode Chrome Extension Side Panel UI (width: 380px, height: 760px) for "Caelum — Prompt Studio", focused on the "Trends" tab for microstock contributors (Adobe Stock & Shutterstock).

Aesthetic & Color Tokens (MUST match strictly):
- Background canvas: #0D0303 (deep obsidian) with subtle ambient radial glow orbs in crimson (#FF0055 at 16% opacity) and warm orange (#FF7A1A at 14% opacity)
- Glass cards: #160A0D at 78% opacity with backdrop-blur, 1px hairline border rgba(239, 248, 255, 0.14), border-radius 18px
- Recessed wells/pills: #100608 with subtle inner shadow
- Text: primary rgba(239, 248, 255, 0.95), secondary rgba(239, 248, 255, 0.70), muted #8E8489
- Primary accent: #FF7A1A (warm orange) and #FF0055 (crimson). NO purple/indigo (#6366f1).
- Typography: Inter / SF Pro Display, clean tabular numerals for ranks and metrics, zero emojis.

Layout Structure (top to bottom):
1. Fixed Floating Top Navbar (pill glass bar, full width minus 12px margin):
   - Left: small rounded-square orange-to-crimson cat icon + "Caelum" bold title
   - Right: circular glass Settings gear icon button

2. Main Card — "Realtime Trends" Controls (glass card):
   - Header row: crimson trend-line icon + "Realtime Trends" title on left; compact glass pill button "Fetch Trends" with refresh icon on right.
   - 2-column selector row:
     - Left dropdown pill: "PLATFORM" -> "Adobe Stock" (with chevron)
     - Right dropdown pill: "REGION" -> "Global" (with chevron)
   - Asset Type Filter row (segmented horizontal pill bar with 5 compact pills):
     - "All" (active orange/crimson glow pill), "Images", "Vectors", "Illust", "Videos"
   - Toggle pill row: "Keep Tab Open" on left, "OFF" label + minimalist circular toggle switch on right.

3. Trend Results Feed (scrollable list of rich visual trend cards, 4–5 items visible):
   Each Trend Card is a sleek horizontal glass row (border-radius 14px, padding 10px, hover glow border):
   - Left: 56x56px rounded-10px thumbnail image preview (showing realistic stock photography/vector/video frame) with a tiny rank badge "#1" (orange highlight for #1, dark glass for #2+) overlaid on top-left corner.
   - Middle:
     - Top line: Bold 1-2 line trending keyword title (e.g., "Minimalist Glassmorphism UI Abstract", "Eco Solar Rooftop Architecture")
     - Bottom metadata row: compact uppercase asset-type pill ("PHOTO" in ice-blue, "VECTOR" in warm amber, "VIDEO" in crimson) + platform tag ("Adobe" or "SS") + live metrics ("+184% Growth · High Demand" or "12.4K results").
   - Right action cluster (compact vertical or horizontal icon buttons):
     - "Send to Studio" (image/sparkle icon button to reverse-prompt the thumbnail)
     - "Use in Magic" (wand icon button to send keyword to Magic batch generator)
     - "Open Source" (external link icon button)

4. Fixed Floating Bottom Dock (floating glass pill bar, centered):
   - 4 navigation items: Studio, Magic, Trends (active expanded pill with orange/crimson highlight + "Trends" label), History.

Keep spacing tight, ultra-legible, tactile, zero clutter, no extra chrome.
```
