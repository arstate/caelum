# Google Flow Image Generation Integration Plan (`FLOW_IMAGE_GEN_PLAN.md`)

## 1. Objective
Add a **Generate Image** feature to **Caelum — Prompt Studio** (`extension-rust/`) powered by **Google Flow** (`https://flow.google.com/project/<uuid>`) browser automation—with **zero backend server** and **zero API cost**, reusing the user's active Google Chrome session.

User pastes their Google Flow project URL once, configures Flow parameters directly inside Caelum, enters or sends a prompt (from Studio / Magic / Trends), and receives the generated images back inside Caelum's side panel.

---

## 2. Architecture Overview (Extension-Only, 2-Way Bridge)

```text
[Caelum Sidepanel (Rust/Leptos WASM)]
   │  flow_project_url, prompt, model, aspect_ratio, thinking_level, count (x1..x4)
   ▼
[chrome_bridge.js] -> chrome.runtime.sendMessage({ action: 'generateFlowImage', ... })
   ▼
[background.js (MV3 Service Worker)]
   ├─ 1. Find existing tab matching project URL (or create & focus tab)
   ├─ 2. Verify logged-in Flow workspace (detect login/captcha/credit errors early)
   ├─ 3. Inject Flow automation script via chrome.scripting.executeScript
   │      ├─ Snapshot existing image URLs in project DOM (Set<string>)
   │      ├─ Open Flow settings popover -> sync Model, Aspect Ratio, Thinking Level, Count
   │      ├─ Fill prompt input ("What do you want to create?") + dispatch input/change events
   │      ├─ Click Submit (->)
   │      └─ MutationObserver + polling (timeout 90–120s) for new generated <img> nodes
   └─ 4. Return generated image URLs + metadata to Caelum Sidepanel
```

---

## 3. Google Flow Settings Contract (Observed from Flow UI)
Caelum will mirror these exact controls so users never have to switch tabs to adjust settings:

| Setting | Flow UI Options | Caelum Control |
|---|---|---|
| **Project URL** | `https://flow.google.com/project/<uuid>` | `.input` pill (persisted in `chrome.storage.local`) |
| **Media Mode** | `Image` (default) / `Video` (Phase 2) | Segmented pill (`Image` locked for v1) |
| **Model** | `Nano Banana 2.1`, `Nano Banana Pro`, `Nano Banana 2 Lite` | `MorphDropdown` |
| **Aspect Ratio** | `16:9`, `9:16`, `1:1`, `3:4`, `4:5`, `2:3`, `3:2`, `4:3`, `5:4`, `21:9`, `4:1`, `8:1`, `1:4`, `1:8` | `MorphDropdown` |
| **Thinking Level** | `Low`, `Medium`, `High` | Segmented pill (`Low` / `Medium` / `High`) |
| **Batch Count** | `x1`, `x2`, `x3`, `x4` | Segmented pill (`x1` / `x2` / `x3` / `x4`) |

---

## 4. Implementation Milestones

### Milestone 1 — Live Flow DOM Discovery (CDP Inspection)
- Inspect live `flow.google.com/project/<id>` DOM via Chrome CDP (`tools.browse`).
- Lock resilient semantic selectors (`role`, `aria-label`, `placeholder`, `data-*`, exact button text) — never hashed CSS classes.
- Document exact DOM triggers for:
  - Prompt textarea/contenteditable (`What do you want to create?`)
  - Settings pill (`Nano Banana 2.1 · x4`) & popover controls
  - Submit button (`->`)
  - Generated media grid cards & high-res `<img>` URLs
  - Login wall, rate-limit, and `0 credits` / insufficient credits states

### Milestone 2 — State, Storage & Bridge (`state.rs`, `bridge.rs`, `chrome_bridge.js`)
- Persist `flow_project_url`, `flow_model`, `flow_aspect`, `flow_thinking`, `flow_count` in `chrome.storage.local`.
- Add `generate_flow_image(payload_json)` bridge call.
- Add cross-tab handoff: `Send to Flow` button on generated prompts in **Studio** and **Magic** tabs.

### Milestone 3 — MV3 Automation Engine (`background.js`)
- Validate URL matches `^https://flow\.google\.com/project/[a-zA-Z0-9-]+`.
- Reuse open project tab (prefer active window) or open new tab; optionally keep tab in a `Flow` tab group.
- Before-snapshot `Set` of existing `<img>` `src`/`currentSrc` so old project assets are never returned as new results.
- `MutationObserver` watching for `count` (`1..4`) newly rendered images with `naturalWidth > 0`.
- Clean error reporting: if login required, captcha, or generation fails, focus the Flow tab and surface an actionable status message in Caelum.

### Milestone 4 — Caelum UI (`create_tab.rs` + Dock Tab / `styles/05-tabs-results.css`)
- Build UI following **Caelum Velaris Obsidian & Crimson/Ember Glass** design system (see `STITCH_FLOW_UI_PROMPT.md`).
- Single-column / 2-up responsive result cards with `MultiButton` hover-expand actions (`Studio`, `Download`, `Open`).
- Unified `.shiny-btn.is-loading` animation isolated via `busy_source = Some("flow")`.

### Milestone 5 — Verification
- `cargo test`, `bash build.sh`, `node --check background.js`, `node --check chrome_bridge.js`.
- Live Chrome CDP end-to-end test against `flow.google.com/project/...` with `x1` and `x4` batches.

---

## 5. Risks & Guardrails
- **SPA Input Binding:** Flow uses a modern reactive editor; setting `.value` alone won't enable Submit. Must use native value setter / `InputEvent('input', { bubbles: true })` / `execCommand('insertText')`.
- **Tab Throttling:** Chrome throttles `setInterval` in background tabs. Use `MutationObserver` + optional brief tab activation during submit.
- **No Auth Bypass:** Never store Google credentials; rely strictly on the user's logged-in Chrome profile.
