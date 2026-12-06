# Trends Scrape Fix Plan (CDP Verified)

## 1. Live CDP Root-Cause Findings
Tested directly in Chrome (`browse` CDP) on `https://stock.adobe.com/search?order=nb_downloads` and `https://www.shutterstock.com/en/search?sort=popular`:

1. **Adobe Stock Lazy-Load Placeholder (`spacer.gif`) vs Schema.org `<meta>`**:
   - Above-the-fold cards (#1–#25) have hydrated `<img>` tags, while cards #26–#99 initially have `<img src="https://stock.adobe.com/v1/pics/placeholders/spacer.gif">` (`1x1`).
   - `pickThumb()` in `extension-rust/background.js` only inspected `<img>`, `<picture source>`, `<video poster>`, and `background-image`, and skipped `spacer.gif`. It **never** inspected `<meta itemprop="thumbnailUrl">` or `<meta itemprop="contentUrl">`.
   - Every Adobe Stock cell already contains `<meta itemprop="thumbnailUrl" content="https://t3.ftcdn.net/...">` and `<meta itemprop="name" content="...">` in the initial DOM.
2. **Shutterstock Pagination**:
   - Shutterstock renders ~20 items per page (`?sort=popular&page=N`), so `Top 100` requires up to `6` pages (`maxPages = 6`) with smooth scroll per page.
3. **Keyword Input (`trends_tab.rs`)**:
   - `NodeRef<leptos::html::Input>` + `Enter` key submit ensures the live `<input>` value is always synced into `state.trend_keyword` before `scrapeTrends` is dispatched.

## 2. Execution Plan
1. Update `pickThumb(container)` in `extension-rust/background.js` to check `meta[itemprop="thumbnailUrl"]` and `meta[itemprop="contentUrl"]` (and also reject `placeholder` URLs in `normalizeUrl`).
2. Update Adobe Stock title extraction in `extractTrendsData` to include `meta[itemprop="name"]` as a clean title source.
3. Run `critic-challenger` audit on `background.js` + `chrome_bridge.js` + `trends_tab.rs`.
4. Run `verifier` (`cargo test`, `bash build.sh`, `node --check`) + live Chrome CDP injection test of `extractTrendsData` on Adobe Stock & Shutterstock.
