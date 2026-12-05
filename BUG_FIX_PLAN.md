# Caelum — Bug Fix & Verification Plan

## Phase 1 — Trends & Background Service Worker (`background.js`, `chrome_bridge.js`, `manifest.json`)
1. **Explicit Window Targeting & Auto-Switch (`BUG-05`):**
   - Pass current browser window (`chrome.windows.getCurrent`) from `chrome_bridge.js` -> `background.js` `scrapeTrends`, fallback to `chrome.windows.getLastFocused({ windowTypes: ['normal'] })`.
   - Call `chrome.tabs.create({ url: targetUrl, active: true, windowId })` and `chrome.windows.update(tab.windowId, { focused: true })` so Chrome always opens and switches directly to the Adobe Stock / Shutterstock Trends tab in the user's normal browser window.
   - Add `groupTrendsTab` after tab creation and ensure `safetyTimer` (25s) + `responded` guard never double-invoke `sendResponse`.
2. **Preserve Blocked/CAPTCHA Tabs (`BUG-02`):**
   - Only run `chrome.tabs.remove(tabId)` when `!keepOpen && !(payload && payload.blocked)`.
3. **Accurate Platform Selectors (`BUG-01`, `BUG-10`):**
   - Fix Shutterstock Trends selector to match `tr, a, [data-automation="trend-card"]` and extract clean trend terms.
   - Scope Adobe Stock selectors to result cells (`[data-t="search-result-cell"]`, `div[data-testid="search-result-cell"]`, `.search-result-cell`, `a[href*="/images/"]`, `a[href*="/video/"]`), removing bare `img[alt]`.
4. **MIME-Aware `fetchImage` & Safe Frame Handling (`BUG-12`, `BUG-13`):**
   - Return full `data:${mime};base64,${base64Data}` from `fetchImage`.
   - Guard `results.flatMap(r => (r && r.result) || [])` in `scrapeImages`.
5. **Context Menu & Trends Injector Persistence (`BUG-07`, `BUG-11`):**
   - Store pending `pendingContextScrape` / `pendingMagicKeyword` in `chrome.storage.local` when Side Panel isn't ready, and consume on `App` mount.
   - Add `*://*.shutterstock.com/trends*` to `manifest.json` `content_scripts`.
6. **Clean `content.js` & Dead Code (`BUG-09`, `BUG-19`):**
   - Guard `document.body` in `content.js` (remove noisy `console.log` spam) and remove dead `checkUpdate` handler in `background.js`.

## Phase 2 — Rust/Leptos & Core Engine (`src/*.rs`)
1. **Memoize `has_queue` (`BUG-03`):** Replace `Signal::derive` with `Memo::new` in `studio_tab.rs`.
2. **Dropzone & Filter Fix (`BUG-08`, `BUG-14`):** Stop click propagation on `<input type="file">`, reset input value after selection, and use `w >= min_sz && h >= min_sz`.
3. **API Hardening (`BUG-04`, `BUG-15`):** Guard `start < end` in `parse_magic_response` + add retry/backoff and raw-text error fallback in `send_gemini` + unit tests.
4. **Settings & Accessibility (`BUG-16`, `BUG-17`, `BUG-18`):**
   - Clamp `min_image_size` on `on:change`/`on:blur` instead of fighting `on:input`.
   - Auto-reset `copied_id` after 1.5s.
   - Fix Trend row keyboard accessibility & remove nested `<a>` inside `role="button"`.

## Phase 3 — Live Verification & Release
1. `cargo test` (including new unit tests for `parse_magic_response` reversed brackets).
2. `bash build.sh`, `node --check background.js`, `node --check chrome_bridge.js`, `node --check content.js`.
3. Live Chrome CDP (port 9223) check of `sidepanel.html` & extension console errors (`0` runtime errors).
4. Commit & push to `arstate/caelum` (`main`).
