async function extractTrendsData(platform, assetType = 'all', sortBy = 'downloads', limit = 25) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const maxItems = Math.min(100, Math.max(1, Number(limit) || 25));
  const sortLabelMap = {
    downloads: 'Top Downloads',
    relevance: 'Relevance',
    featured: 'Featured',
    newest: 'Newest',
    undiscovered: 'Undiscovered'
  };
  const sortLabel = sortLabelMap[sortBy] || 'Top Downloads';

  const inferType = (url, text, fallbackType) => {
    if (fallbackType && fallbackType !== 'all') return fallbackType;
    const u = (url || '').toLowerCase();
    const t = (text || '').toLowerCase();
    if (u.includes('/video') || t.includes('footage')) return 'video';
    if (u.includes('vector') || t.includes('vector') || t.includes('eps') || t.includes('svg')) return 'vector';
    if (u.includes('illust') || t.includes('illustration')) return 'illust';
    return 'photo';
  };

  const firstSrcFromSet = (srcset) => {
    if (!srcset) return '';
    const first = srcset.trim().split(/,\s+(?=https?:\/\/|\/\/|\/)/)[0] || '';
    return first.trim().split(/\s+/)[0] || '';
  };

  const normalizeUrl = (raw) => {
    if (!raw) return '';
    const trimmed = raw.trim();
    if (!trimmed || trimmed.startsWith('data:') || trimmed.startsWith('blob:')) return '';
    const lower = trimmed.toLowerCase();
    if (lower.includes('spacer') || lower.includes('blank.') || lower.includes('/placeholders/') || lower.includes('placeholder.')) return '';
    if (/\.svg(\?|#|$)/i.test(lower)) return '';
    if (/\.(mp4|webm|mov|m4v|m3u8)(\?|#|$)/i.test(lower)) return '';
    try {
      return new URL(trimmed, window.location.href).href;
    } catch (_e) {
      return '';
    }
  };

  const pickThumb = (container) => {
    if (!container) return '';
    const imgs = container.tagName === 'IMG' ? [container] : Array.from(container.querySelectorAll('img'));
    for (const img of imgs) {
      const rect = img.getBoundingClientRect ? img.getBoundingClientRect() : { width: 0, height: 0 };
      if (rect.width > 0 && rect.width < 28 && rect.height > 0 && rect.height < 28) continue;
      const candidates = [
        img.currentSrc,
        img.src,
        img.getAttribute('data-src'),
        img.getAttribute('data-lazy-src'),
        img.getAttribute('data-original'),
        firstSrcFromSet(img.getAttribute('srcset')),
        firstSrcFromSet(img.getAttribute('data-srcset'))
      ];
      for (const raw of candidates) {
        const abs = normalizeUrl(raw);
        if (abs) return abs;
      }
    }
    const sources = Array.from(container.querySelectorAll('picture source[srcset], source[srcset]'));
    for (const source of sources) {
      const abs = normalizeUrl(firstSrcFromSet(source.getAttribute('srcset')));
      if (abs) return abs;
    }
    const video = container.querySelector('video[poster]');
    if (video) {
      const abs = normalizeUrl(video.getAttribute('poster'));
      if (abs) return abs;
    }
    const metaThumb = container.querySelector('meta[itemprop="thumbnailUrl"][content]');
    if (metaThumb) {
      const abs = normalizeUrl(metaThumb.getAttribute('content'));
      if (abs) return abs;
    }
    const metaContent = container.querySelector('meta[itemprop="contentUrl"][content]');
    if (metaContent) {
      const abs = normalizeUrl(metaContent.getAttribute('content'));
      if (abs) return abs;
    }
    const bgTarget = container.querySelector('[style*="background-image"]') || container;
    const bg = bgTarget && window.getComputedStyle(bgTarget).backgroundImage;
    if (bg && bg.startsWith('url(')) {
      const m = bg.match(/url\(['"]?(.*?)['"]?\)/);
      if (m && m[1]) {
        const abs = normalizeUrl(m[1]);
        if (abs) return abs;
      }
    }
    return '';
  };

  const isChromeUiNode = (el) => {
    if (!el || !el.closest) return false;
    return Boolean(
      el.closest(
        'header, nav, footer, aside, [role="navigation"], [role="banner"], [role="menu"], [role="complementary"], [data-t*="filter"], [data-t*="facet"], [data-t*="sidebar"], [data-t*="search-filters"], [data-t*="promo"], [data-t*="banner"], [data-t*="generate"], [data-t*="firefly"], [data-t*="upsell"], [data-automation*="filter"], [data-automation*="banner"], [data-automation*="promo"], [data-automation*="upsell"], [data-testid*="promo"], [data-testid*="banner"], [data-testid*="firefly"], a[href*="firefly"], a[href*="/generate"]'
      )
    );
  };

  const isPromoNoise = (term) => {
    const t = (term || '')
      .toLowerCase()
      .replace(/[\u2018\u2019]/g, "'")
      .replace(/[^\w\s']/g, ' ')
      .replace(/\s+/g, ' ')
      .trim();
    if (!t) return false;
    const patterns = [
      "can't find it",
      'cant find it',
      'generate it',
      'generate images',
      'creative exploration',
      'free trial',
      'sign up',
      'adobe firefly',
      'made easier faster',
      'try firefly',
      'start your free trial'
    ];
    return patterns.some((p) => t.includes(p));
  };

  const isNavNoise = (term) => {
    const t = (term || '').toLowerCase().trim();
    if (
      t === 'profile' ||
      t === 'stock home page' ||
      t === 'adobe stock' ||
      t === 'sign in' ||
      t === 'home' ||
      t === 'pricing' ||
      t === 'learn more'
    ) {
      return true;
    }
    return isPromoNoise(t);
  };

  const isBlockedAdobeUrl = (href) => {
    if (!href) return true;
    const u = href.toLowerCase();
    return (
      u.includes('firefly') ||
      u.includes('/generate') ||
      u.includes('/pricing') ||
      u.includes('/plans') ||
      u.includes('/learn') ||
      u.includes('/promo') ||
      u.includes('/free-trial') ||
      u.includes('/creativecloud') ||
      u.includes('helpx.adobe.com') ||
      u.includes('account.adobe.com')
    );
  };

  const isBlocked = () => {
    const t = (document.title || '').toLowerCase();
    if (
      t.includes('just a moment') ||
      t.includes('attention required') ||
      document.querySelector('#challenge-running, .cf-browser-verification')
    ) {
      return 'Bot/CAPTCHA verification detected — complete it in the opened tab & retry.';
    }
    return null;
  };

  if (isBlocked()) {
    return { items: [], blocked: isBlocked() };
  }

  const accumulated = new Map();

  const upsertTrend = (item) => {
    const key = (item.url && item.url !== window.location.href ? item.url : '') || item.term.toLowerCase();
    if (!key) return;
    if (!accumulated.has(key)) {
      accumulated.set(key, item);
    } else {
      const existing = accumulated.get(key);
      if (!existing.thumb_url && item.thumb_url) {
        accumulated.set(key, item);
      }
    }
  };

  const collectIntoAccumulator = () => {
    if (platform === 'shutterstock') {
      let matchedTable = false;
      const rows = document.querySelectorAll('table tbody tr, [data-automation="results-cell"]');
      rows.forEach((node) => {
        if (isChromeUiNode(node)) return;
        const row = node.tagName === 'TR' ? node : node.closest('tr, a, [data-automation="trend-card"]');
        if (!row || isChromeUiNode(row)) return;
        const cells = row.querySelectorAll('td');
        const termEl = row.querySelector('h2, h3, [data-automation="trend-term"], [data-automation="results-cell"]') || cells[1] || cells[0] || row;
        const imgEl = row.querySelector('img[alt]');
        const rawTerm = ((termEl && termEl.innerText) || (imgEl && imgEl.getAttribute('alt')) || '').split('\n')[0].replace(/\s+/g, ' ').trim();
        const term = rawTerm.length > 90 ? rawTerm.slice(0, 90).trim() : rawTerm;
        if (!term || term.length < 2 || isNavNoise(term)) return;
        matchedTable = true;
        const linkEl = row.tagName === 'A' ? row : (row.querySelector('a[href]') || row.closest('a'));
        const url = linkEl ? linkEl.href : '';
        const results = cells[2] ? (cells[2].innerText || '').trim() : '';
        const demand = cells[3] ? (cells[3].innerText || '').trim() : '';
        const growth = cells[4] ? (cells[4].innerText || '').trim() : '';
        const thumbUrl = pickThumb(row);
        upsertTrend({
          term,
          results,
          demand,
          growth,
          url,
          platform: 'shutterstock',
          asset_type: inferType(url, term, assetType),
          thumb_url: thumbUrl
        });
      });

      if (accumulated.size < maxItems && !document.querySelector('table tbody tr')) {
        const ssAnchors = Array.from(document.querySelectorAll('main a[href*="/image-"], main a[href*="/video/clip-"], main a[href*="/video-"], main a[href*="/search/"], [data-automation="AssetGrids_GridItemContainer_div"] a[href]'))
          .filter((el) => !isChromeUiNode(el));
        ssAnchors.forEach((el) => {
          const card = el.closest('[data-automation="AssetGrids_GridItemContainer_div"], article, div[role="listitem"]') || el.parentElement;
          const img = (card && card.querySelector('img')) || el.querySelector('img');
          const thumbUrl = pickThumb(card || el);
          if (!thumbUrl) return;
          const rawTerm = ((img && img.getAttribute('alt')) || el.getAttribute('aria-label') || el.getAttribute('title') || el.innerText || '').split('\n')[0].replace(/\s+/g, ' ').trim();
          const term = rawTerm.length > 90 ? rawTerm.slice(0, 90).trim() : rawTerm;
          if (term && term.length > 2 && !isNavNoise(term)) {
            upsertTrend({
              term,
              results: '',
              demand: sortLabel,
              growth: '',
              url: el.href || window.location.href,
              platform: 'shutterstock',
              asset_type: inferType(el.href, term, assetType),
              thumb_url: thumbUrl
            });
          }
        });
      }
    } else {
      const cellSelector = '[data-t="search-result-cell"], div[data-testid="search-result-cell"], .search-result-cell, main [data-t="asset-card"], main article';
      let cells = Array.from(document.querySelectorAll(cellSelector)).filter((c) => !isChromeUiNode(c));

      if (cells.length === 0) {
        cells = Array.from(document.querySelectorAll('main a[href*="/images/"], main a[href*="/video/"], main a[href*="/templates/"], main a[href*="/3d-assets/"]'))
          .filter((a) => !isChromeUiNode(a));
      }

      cells.forEach((cell) => {
        const anchor = cell.tagName === 'A' ? cell : cell.querySelector('a[href*="/images/"], a[href*="/video/"], a[href*="/templates/"], a[href*="/3d-assets/"], a[href]');
        if (!anchor || !anchor.href || anchor.href === window.location.href) return;
        if (isChromeUiNode(anchor) || isBlockedAdobeUrl(anchor.href)) return;
        const img = cell.querySelector('img');
        const thumbUrl = pickThumb(cell);
        if (!thumbUrl) return;

        const metaNameEl = cell.querySelector('meta[itemprop="name"]');
        const metaTitle = metaNameEl ? metaNameEl.getAttribute('content') : '';
        const imgAlt = img ? img.getAttribute('alt') : '';
        const anchorLabel = anchor.getAttribute('title') || anchor.getAttribute('aria-label') || '';
        const primaryTitle = (metaTitle || imgAlt || anchorLabel || '').trim();
        let rawTitle = primaryTitle;
        if (!rawTitle) {
          const fallbackText = (cell.innerText || '').trim();
          if (isPromoNoise(fallbackText)) return;
          rawTitle = fallbackText;
        }
        const collapsed = rawTitle.replace(/\s+/g, ' ').trim();
        const cleanTerm = collapsed.length > 90 ? collapsed.slice(0, 90).trim() : collapsed;
        if (!cleanTerm || cleanTerm.length < 3 || isNavNoise(cleanTerm) || isPromoNoise(cleanTerm)) return;
        const url = anchor.href;
        upsertTrend({
          term: cleanTerm,
          results: '',
          demand: sortLabel,
          growth: '',
          url,
          platform: 'adobe_stock',
          asset_type: inferType(url, cleanTerm, assetType),
          thumb_url: thumbUrl
        });
      });
    }
  };

  await sleep(650);
  if (isBlocked()) {
    return { items: [], blocked: isBlocked() };
  }

  collectIntoAccumulator();
  const deadline = Date.now() + (maxItems > 25 ? 20000 : 8000);
  let noNewAtBottom = 0;

  while (accumulated.size < maxItems && Date.now() < deadline) {
    const prevSize = accumulated.size;
    const step = 480 + Math.floor(Math.random() * 180);
    window.scrollBy({ top: step, behavior: 'smooth' });
    await sleep(600 + Math.floor(Math.random() * 200));

    if (isBlocked()) {
      return { items: [], blocked: isBlocked() };
    }

    collectIntoAccumulator();

    const atBottom = (window.innerHeight + window.scrollY) >= (document.documentElement.scrollHeight - 40);
    if (accumulated.size === prevSize && atBottom) {
      noNewAtBottom++;
      if (noNewAtBottom === 1) {
        window.scrollBy(0, -140);
        await sleep(220);
        window.scrollBy(0, 220);
        await sleep(450);
        collectIntoAccumulator();
      }
      if (noNewAtBottom >= 2) break;
    } else {
      noNewAtBottom = 0;
    }
  }

  return { items: Array.from(accumulated.values()).slice(0, maxItems), blocked: null };
}

