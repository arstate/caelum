# Caelum — Full Bug Audit Report

Date: 2026-12-05
Scope: `extension-rust/` (Manifest V3, Background Service Worker, JS-WASM Bridge, Leptos UI, API/Prompt/Image Engine)

---

## CRITICAL

### BUG-01: Shutterstock Trends primary selector returns 0 items
- **Location:** `extension-rust/background.js:355-373`
- **Root Cause:** `extractTrendsData` queries `[data-automation="results-cell"]` then calls `node.closest('tr')` and returns early if null. Shutterstock Trends renders `<a>` cards rather than `<table><tr>`, so `closest('tr')` is always `null`.
- **Impact:** Primary extraction yields 0 items and falls back to generic `a[href*="/search/"], h2, h3`, scraping UI headings or failing with `"No trends found on page"`.

### BUG-02: CAPTCHA / Bot-blocked Trends tab closed before user can solve it
- **Location:** `extension-rust/background.js:161-171`
- **Root Cause:** `if (!keepOpen) chrome.tabs.remove(tabId)` runs unconditionally *before* checking `payload && payload.blocked`.
- **Impact:** When Cloudflare/CAPTCHA blocks the page, the extension closes the tab and tells the user to complete verification in the closed tab.

### BUG-03: `has_queue` `Signal::derive` destroys & recreates entire Queue DOM on every tile click
- **Location:** `extension-rust/src/components/studio_tab.rs:371`, `497-504`
- **Root Cause:** `Signal::derive` is not memoized in Leptos 0.7. Clicking any tile mutates `state.queue`, re-evaluating `{move || if !has_queue.get() ...}`, unmounting `#queue-card`, resetting scroll position, and forcing image re-decode.

### BUG-04: Slice panic in `parse_magic_response` on reversed brackets
- **Location:** `extension-rust/src/api.rs:109-113`
- **Root Cause:** `&cleaned[start..=end]` panics in WASM if LLM output contains `]` before `[` (`start > end`).

---

## HIGH

### BUG-05: `chrome.tabs.create` in `scrapeTrends` omits `windowId` & window focus
- **Location:** `extension-rust/background.js:210`
- **Root Cause:** Creating a tab without `windowId` targets Chrome's last-focused window (which can be DevTools, a minimized window, or another browser window instead of the window hosting the open Side Panel).
- **Impact:** Clicking **Fetch Trends** either opens the tab in the wrong window, fails to switch focus to the newly opened Adobe Stock / Shutterstock tab, or gets stuck if the Side Panel window wasn't focused.

### BUG-06: 15s `safetyTimer` races `extractTrendsData` (up to 13.6s) + SPA hydration + double `sendResponse` risk
- **Location:** `extension-rust/background.js:198-208`, `342-345`, `426-430`
- **Root Cause:** `safetyTimer` fires at 15s and calls `runExtraction(targetTabId)` even while `status === 'loading'` or mid-redirect. Slow SPA load causes empty extraction. Also lacks a `responded` guard.

### BUG-07: Context menu "Scrape Images" never triggers scraping
- **Location:** `extension-rust/background.js:15-25`, `extension-rust/src/lib.rs:71-73`
- **Root Cause:** Blind `setTimeout(..., 600)` drops the message if WASM takes >600ms to boot, and `lib.rs` only switches to `ActiveTab::Studio` without invoking `scrape_images()`.

### BUG-08: Dropzone `input.click()` double-trigger & duplicate file upload ignored
- **Location:** `extension-rust/src/components/studio_tab.rs:455-476`
- **Root Cause:** `<input type="file">` is inside `.dropzone` without `ev.stop_propagation()`, so `input.click()` bubbles back to `.dropzone` and opens the file dialog twice. `input.set_value("")` is also missing on `on:change` in `studio_tab.rs`.

### BUG-09: `content.js` throws `TypeError` when `document.body` is null
- **Location:** `extension-rust/content.js:24-27`
- **Root Cause:** Runs on `<all_urls>` and calls `imageObserver.observe(document.body, ...)` unconditionally, crashing on non-HTML/XML/SVG documents and spamming `console.log`.

---

## MEDIUM

### BUG-10: Adobe Stock trend selector `img[alt]` scrapes UI icons/logos
- **Location:** `extension-rust/background.js:396`
- **Root Cause:** Bare `img[alt]` matches navigation logos and decorative icons outside search result cells.

### BUG-11: `trends_injector.js` drops keyword when Side Panel is closed & misses locale-less URL
- **Location:** `extension-rust/manifest.json:40`, `extension-rust/background.js:231-238`
- **Root Cause:** `*://*.shutterstock.com/*/trends*` misses `https://www.shutterstock.com/trends`, and `useKeywordFromTrends` discards the keyword if Side Panel is not open.

### BUG-12: `image_utils.rs` hardcodes `data:image/jpeg;base64,` for all fetched images
- **Location:** `extension-rust/src/image_utils.rs:10-14`, `extension-rust/background.js:126`
- **Root Cause:** `fetchImage` returns raw base64 without MIME type; SVG/PNG/WebP images fail strict decoding when labeled `image/jpeg`.

### BUG-13: `scrapeImages` crashes on restricted frames (`frameResult` null)
- **Location:** `extension-rust/background.js:97`
- **Root Cause:** `results.flatMap(frameResult => frameResult.result || [])` throws `TypeError` if any iframe returns `null`.

### BUG-14: `scrapeImages` dimension filter uses `||` instead of `&&`
- **Location:** `extension-rust/src/components/studio_tab.rs:121`
- **Root Cause:** `w >= min_sz || h >= min_sz` allows `1200x1` tracking pixels through.

### BUG-15: `send_gemini` lacks retry/backoff and raw-text error handling
- **Location:** `extension-rust/src/api.rs:335-361`
- **Root Cause:** Unlike `send_openai_compat`, `send_gemini` fails immediately on 429/503 and crashes JSON parsing on HTML error pages.

### BUG-16: `min_image_size` input fights user typing
- **Location:** `extension-rust/src/components/settings_tab.rs:327-334`
- **Root Cause:** Clamping `n.max(32)` inside `on:input` overwrites the input box immediately while typing `"100"`.

---

## LOW

### BUG-17: `Copied` button label never resets
- **Location:** `studio_tab.rs`, `magic_tab.rs`, `history_tab.rs`
- **Root Cause:** `copied_id` stays `"Copied"` permanently until another item is clicked.

### BUG-18: Trend rows lack keyboard activation & nest `<a>` inside `role="button"`
- **Location:** `extension-rust/src/components/trends_tab.rs:187-226`

### BUG-19: Dead `checkUpdate` handler in `background.js`
- **Location:** `extension-rust/background.js:240-274` (superseded by `chrome_bridge.js:fetch`).
