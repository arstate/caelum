// Background Service Worker (MV3 Safe — No FileReader in SW)

chrome.sidePanel
  .setPanelBehavior({ openPanelOnActionClick: true })
  .catch((error) => console.error('Error setting panel behavior:', error));

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: 'scrapeImages',
    title: 'Scrape Images with Prompt Studio',
    contexts: ['page', 'image']
  });
});

chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === 'scrapeImages' && tab) {
    chrome.storage.local.set({ pendingContextScrape: true }).catch(() => {});
    chrome.sidePanel.open({ windowId: tab.windowId }).catch(() => {});
    setTimeout(() => {
      chrome.runtime.sendMessage({
        action: 'contextMenuScrape',
        tabId: tab.id
      }).catch(() => {});
    }, 600);
  }
});

function arrayBufferToBase64(buffer) {
  const bytes = new Uint8Array(buffer);
  const chunkSize = 0x8000;
  let binary = '';
  for (let i = 0; i < bytes.length; i += chunkSize) {
    const chunk = bytes.subarray(i, i + chunkSize);
    binary += String.fromCharCode.apply(null, chunk);
  }
  return btoa(binary);
}

const TREND_URLS = {
  shutterstock: {
    global: 'https://www.shutterstock.com/en/search',
    asia: 'https://www.shutterstock.com/id/search',
    europe: 'https://www.shutterstock.com/de/search',
    middle_east: 'https://www.shutterstock.com/ar/search',
    americas: 'https://www.shutterstock.com/es/search'
  },
  adobe_stock: {
    global: 'https://stock.adobe.com/search',
    asia: 'https://stock.adobe.com/jp/search',
    europe: 'https://stock.adobe.com/de/search',
    middle_east: 'https://stock.adobe.com/ae/search',
    americas: 'https://stock.adobe.com/search'
  }
};

function buildTrendUrl(platform, region, assetType, sortBy) {
  const base = (TREND_URLS[platform] && TREND_URLS[platform][region]) || TREND_URLS.adobe_stock.global;
  if (platform === 'shutterstock') {
    const ssSortMap = {
      downloads: 'popular',
      relevance: 'relevance',
      featured: 'popular',
      newest: 'newest',
      undiscovered: 'random'
    };
    const ssSort = ssSortMap[sortBy] || 'popular';
    const root = base.replace(/\/search$/, '');
    if (assetType === 'video') {
      return `${root}/video/search?sort=${ssSort}`;
    }
    const typeQueryMap = {
      photo: '&image_type=photo',
      vector: '&image_type=vector',
      illust: '&image_type=illustration'
    };
    return `${base}?sort=${ssSort}${typeQueryMap[assetType] || ''}`;
  }
  const adobeOrderMap = {
    downloads: 'nb_downloads',
    relevance: 'relevance',
    featured: 'featured',
    newest: 'creation',
    undiscovered: 'undiscovered'
  };
  const order = adobeOrderMap[sortBy] || 'nb_downloads';
  const filterMap = {
    photo: '&filters%5Bcontent_type%3Aphoto%5D=1',
    vector: '&filters%5Bcontent_type%3Azip_vector%5D=1',
    illust: '&filters%5Bcontent_type%3Aillustration%5D=1',
    video: '&filters%5Bcontent_type%3Avideo%5D=1'
  };
  return `${base}?order=${order}${filterMap[assetType] || ''}`;
}

function buildTrendsGroupTitle(platform, region) {
  const plat = platform === 'shutterstock' ? 'SS' : 'Adobe';
  const regMap = {
    global: 'Global',
    asia: 'Asia',
    europe: 'Europe',
    middle_east: 'Middle East',
    americas: 'Americas'
  };
  return `${plat} • ${regMap[region] || 'Global'}`;
}

async function closeAllTrendsGroupTabs() {
  try {
    if (!chrome.tabGroups || !chrome.tabs) return;
    const groups = await chrome.tabGroups.query({});
    const trendGroupIds = new Set(
      (groups || [])
        .filter((g) => g.title && (g.title.startsWith('Adobe •') || g.title.startsWith('SS •')))
        .map((g) => g.id)
    );
    if (trendGroupIds.size === 0) return;
    const tabs = await chrome.tabs.query({});
    const toRemove = (tabs || []).filter((t) => trendGroupIds.has(t.groupId)).map((t) => t.id);
    if (toRemove.length > 0) {
      await chrome.tabs.remove(toRemove);
    }
  } catch (err) {
    console.warn('closeAllTrendsGroupTabs warning:', err);
  }
}

async function groupTrendsTab(tabId, windowId, title) {
  try {
    if (!chrome.tabGroups || !chrome.tabs.group) return;
    const existing = await chrome.tabGroups.query({ windowId, title });
    if (existing && existing.length > 0) {
      await chrome.tabs.group({ tabIds: [tabId], groupId: existing[0].id });
    } else {
      const groupId = await chrome.tabs.group({ tabIds: [tabId] });
      await chrome.tabGroups.update(groupId, { title, color: 'orange' });
    }
  } catch (err) {
    console.warn('tabGroups warning:', err);
  }
}

chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (message.action === 'scrapeImages') {
    chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      if (chrome.runtime.lastError || !tabs || !tabs[0]) {
        sendResponse({
          success: false,
          error: (chrome.runtime.lastError && chrome.runtime.lastError.message) || 'No active tab found'
        });
        return;
      }
      chrome.scripting.executeScript({
        target: { tabId: tabs[0].id, allFrames: true },
        function: scrapeImagesFromPage
      }, (results) => {
        if (chrome.runtime.lastError) {
          sendResponse({ success: false, error: chrome.runtime.lastError.message });
          return;
        }
        if (results && results.length > 0) {
          const allImages = results.flatMap(frameResult => (frameResult && frameResult.result) || []);
          const seenUrls = new Set();
          const uniqueImages = [];
          allImages.forEach(img => {
            if (img.url && !seenUrls.has(img.url)) {
              seenUrls.add(img.url);
              uniqueImages.push(img);
            }
          });
          sendResponse({ success: true, images: uniqueImages });
        } else {
          sendResponse({ success: false, error: 'No results from scraping' });
        }
      });
    });
    return true;
  }

  if (message.action === 'fetchImage') {
    fetch(message.url)
      .then(async (response) => {
        if (!response.ok) {
          throw new Error(`HTTP ${response.status} fetching image`);
        }
        const contentType = response.headers.get('content-type') || '';
        if (contentType && !contentType.startsWith('image/') && !contentType.includes('octet-stream')) {
          throw new Error(`Unexpected content-type: ${contentType}`);
        }
        const rawType = (response.headers.get('content-type') || 'image/jpeg').split(';')[0].trim();
        const mime = rawType.startsWith('image/') ? rawType : 'image/jpeg';
        const buf = await response.arrayBuffer();
        const base64Data = arrayBufferToBase64(buf);
        sendResponse({ success: true, base64: `data:${mime};base64,${base64Data}` });
      })
      .catch(error => {
        sendResponse({ success: false, error: error.message });
      });
    return true;
  }

  if (message.action === 'closeTrendsTabs') {
    closeAllTrendsGroupTabs().finally(() => {
      sendResponse({ success: true });
    });
    return true;
  }

  if (message.action === 'scrapeTrends') {
    const platform = message.platform === 'shutterstock' ? 'shutterstock' : 'adobe_stock';
    const region = (TREND_URLS[platform] && TREND_URLS[platform][message.region]) ? message.region : 'global';
    const assetType = ['all', 'photo', 'vector', 'illust', 'video'].includes(message.assetType) ? message.assetType : 'all';
    const sortBy = ['downloads', 'relevance', 'featured', 'newest', 'undiscovered'].includes(message.sortBy) ? message.sortBy : 'downloads';
    const limit = Math.min(100, Math.max(1, Number(message.limit) || 25));
    const keepOpen = Boolean(message.keepOpen);
    const targetUrl = buildTrendUrl(platform, region, assetType, sortBy);
    const groupTitle = buildTrendsGroupTitle(platform, region);

    let targetTabId = null;
    let finished = false;
    let responded = false;
    let safetyTimer = null;

    const replyOnce = (payload) => {
      if (responded) return;
      responded = true;
      cleanup();
      sendResponse(payload);
    };

    const cleanup = () => {
      if (safetyTimer) {
        clearTimeout(safetyTimer);
        safetyTimer = null;
      }
      chrome.tabs.onUpdated.removeListener(onUpdated);
      chrome.tabs.onRemoved.removeListener(onRemoved);
    };

    const runExtraction = (tabId) => {
      chrome.scripting.executeScript({
        target: { tabId },
        function: extractTrendsData,
        args: [platform, assetType, sortBy, limit]
      }, (results) => {
        if (chrome.runtime.lastError) {
          if (!keepOpen) chrome.tabs.remove(tabId).catch(() => {});
          replyOnce({ success: false, error: chrome.runtime.lastError.message });
          return;
        }
        const payload = results && results[0] && results[0].result;
        if (payload && payload.blocked) {
          replyOnce({ success: false, error: payload.blocked });
          return;
        }
        if (!keepOpen) {
          chrome.tabs.remove(tabId).catch(() => {});
        }
        if (payload && Array.isArray(payload.items) && payload.items.length > 0) {
          replyOnce({ success: true, data: payload.items });
        } else {
          replyOnce({ success: false, error: 'No trends found on page (enable Keep Tab Open to inspect)' });
        }
      });
    };

    const onRemoved = (tid) => {
      if (targetTabId !== null && tid === targetTabId && !finished) {
        finished = true;
        cleanup();
        replyOnce({ success: false, error: 'Trends tab was closed before extraction' });
      }
    };

    const onUpdated = (tid, changeInfo) => {
      if (targetTabId !== null && tid === targetTabId && changeInfo.status === 'complete' && !finished) {
        finished = true;
        cleanup();
        runExtraction(targetTabId);
      }
    };

    chrome.tabs.onUpdated.addListener(onUpdated);
    chrome.tabs.onRemoved.addListener(onRemoved);

    safetyTimer = setTimeout(() => {
      if (!finished) {
        finished = true;
        cleanup();
        if (targetTabId !== null) {
          chrome.tabs.get(targetTabId, (t) => {
            if (chrome.runtime.lastError || !t) {
              replyOnce({ success: false, error: 'Trends tab closed before completion' });
              return;
            }
            runExtraction(targetTabId);
          });
        } else {
          replyOnce({ success: false, error: 'Trends tab creation timed out' });
        }
      }
    }, 15000);

    const openInWindow = (winId) => {
      const createOpts = { url: targetUrl, active: true };
      if (typeof winId === 'number') createOpts.windowId = winId;
      chrome.tabs.create(createOpts, (tab) => {
        if (chrome.runtime.lastError || !tab || !tab.id) {
          if (!finished) {
            finished = true;
            cleanup();
            replyOnce({
              success: false,
              error: (chrome.runtime.lastError && chrome.runtime.lastError.message) || 'Failed to open trends tab'
            });
          }
          return;
        }
        targetTabId = tab.id;
        if (typeof tab.windowId === 'number') {
          chrome.windows.update(tab.windowId, { focused: true }).catch(() => {});
          if (keepOpen) {
            groupTrendsTab(targetTabId, tab.windowId, groupTitle);
          }
        }

        if (tab.status === 'complete' && !finished) {
          finished = true;
          cleanup();
          runExtraction(targetTabId);
        }
      });
    };

    if (typeof message.windowId === 'number') {
      openInWindow(message.windowId);
    } else if (chrome.windows && chrome.windows.getLastFocused) {
      chrome.windows.getLastFocused({ windowTypes: ['normal'] }, (win) => {
        if (chrome.runtime.lastError) {
          openInWindow(null);
          return;
        }
        openInWindow(win && typeof win.id === 'number' ? win.id : null);
      });
    } else {
      openInWindow(null);
    }
    return true;
  }

  if (message.action === 'useKeywordFromTrends') {
    chrome.storage.local.set({ pendingMagicKeyword: message.keyword || '' }).catch(() => {});
    if (sender && sender.tab && typeof sender.tab.windowId === 'number') {
      chrome.sidePanel.open({ windowId: sender.tab.windowId }).catch(() => {});
    }
    chrome.runtime.sendMessage({
      action: 'fillMagicPrompt',
      keyword: message.keyword
    }).catch(() => {});
    sendResponse({ success: true });
    return false;
  }

  if (message.action === 'applyNativeUpdate') {
    if (!chrome.runtime.sendNativeMessage) {
      sendResponse({ success: false, nativeMissing: true, error: 'Native messaging API unavailable' });
      return false;
    }
    chrome.runtime.sendNativeMessage(
      'com.caelum.updater',
      { action: 'update', download_url: message.downloadUrl || '' },
      (resp) => {
        if (chrome.runtime.lastError) {
          sendResponse({
            success: false,
            nativeMissing: true,
            error: chrome.runtime.lastError.message || 'Native updater host not installed'
          });
          return;
        }
        if (resp && resp.ok) {
          sendResponse({ success: true });
          setTimeout(() => {
            chrome.runtime.reload();
          }, 350);
        } else {
          sendResponse({
            success: false,
            nativeMissing: false,
            error: (resp && resp.error) || 'Native update failed'
          });
        }
      }
    );
    return true;
  }

  if (message.action === 'openExtensionsPage') {
    chrome.tabs.create({ url: 'chrome://extensions' }, () => {
      if (chrome.runtime.lastError) {
        sendResponse({ success: false, error: chrome.runtime.lastError.message });
      } else {
        sendResponse({ success: true });
      }
    });
    return true;
  }

  return false;
});

async function extractTrendsData(platform, assetType = 'all', sortBy = 'downloads', limit = 25) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const maxItems = Math.min(100, Math.max(1, Number(limit) || 25));
  const jitter = () => 900 + Math.floor(Math.random() * 500);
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
    const first = srcset.split(',')[0] || '';
    return first.trim().split(/\s+/)[0] || '';
  };

  const normalizeUrl = (raw) => {
    if (!raw) return '';
    const trimmed = raw.trim();
    if (!trimmed || trimmed.startsWith('data:') || trimmed.startsWith('blob:')) return '';
    if (trimmed.includes('spacer') || trimmed.includes('blank.')) return '';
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
    const source = container.querySelector('picture source[srcset]');
    if (source) {
      const abs = normalizeUrl(firstSrcFromSet(source.getAttribute('srcset')));
      if (abs) return abs;
    }
    const video = container.querySelector('video[poster]');
    if (video) {
      const abs = normalizeUrl(video.getAttribute('poster'));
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
    return Boolean(el.closest('header, nav, footer, [role="navigation"], [role="banner"], [role="menu"]'));
  };

  const isNavNoise = (term) => {
    const t = (term || '').toLowerCase();
    return (
      t === 'profile' ||
      t === 'stock home page' ||
      t === 'adobe stock' ||
      t === 'sign in' ||
      t === 'home' ||
      t === 'pricing' ||
      t === 'learn more'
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

  for (let i = 0; i < 3; i++) {
    window.scrollBy({ top: 380 + Math.floor(Math.random() * 240), behavior: 'smooth' });
    await sleep(jitter());
  }

  if (isBlocked()) {
    return { items: [], blocked: isBlocked() };
  }

  const collect = () => {
    const trends = [];
    const seenTerms = new Set();

    if (platform === 'shutterstock') {
      const rows = document.querySelectorAll('table tbody tr, [data-automation="results-cell"]');
      rows.forEach((node) => {
        if (isChromeUiNode(node)) return;
        const row = node.tagName === 'TR' ? node : node.closest('tr, a, [data-automation="trend-card"]');
        if (!row || isChromeUiNode(row)) return;
        const cells = row.querySelectorAll('td');
        const termEl = row.querySelector('h2, h3, [data-automation="trend-term"], [data-automation="results-cell"]') || cells[1] || cells[0] || row;
        const imgEl = row.querySelector('img[alt]');
        const term = ((termEl && termEl.innerText) || (imgEl && imgEl.getAttribute('alt')) || '').split('\n')[0].trim();
        if (!term || term.length < 2 || isNavNoise(term) || seenTerms.has(term.toLowerCase())) return;
        seenTerms.add(term.toLowerCase());
        const linkEl = row.tagName === 'A' ? row : (row.querySelector('a[href]') || row.closest('a'));
        const url = linkEl ? linkEl.href : window.location.href;
        const results = cells[2] ? (cells[2].innerText || '').trim() : '';
        const demand = cells[3] ? (cells[3].innerText || '').trim() : '';
        const growth = cells[4] ? (cells[4].innerText || '').trim() : '';
        const thumbUrl = pickThumb(row);
        trends.push({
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

      if (trends.length === 0) {
        const ssAnchors = Array.from(document.querySelectorAll('main a[href*="/image-"], main a[href*="/video/clip-"], main a[href*="/video-"], main a[href*="/search/"], [data-automation="AssetGrids_GridItemContainer_div"] a[href]'))
          .filter((el) => !isChromeUiNode(el));
        ssAnchors.forEach((el) => {
          const card = el.closest('[data-automation="AssetGrids_GridItemContainer_div"], article, div[role="listitem"]') || el.parentElement;
          const img = (card && card.querySelector('img')) || el.querySelector('img');
          const thumbUrl = pickThumb(card || el);
          if (!thumbUrl) return;
          const term = ((img && img.getAttribute('alt')) || el.getAttribute('aria-label') || el.getAttribute('title') || el.innerText || '').split('\n')[0].trim();
          if (term && term.length > 2 && term.length < 90 && !isNavNoise(term) && !seenTerms.has(term.toLowerCase())) {
            seenTerms.add(term.toLowerCase());
            trends.push({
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
      const cellSelector = '[data-t="search-result-cell"], div[data-testid="search-result-cell"], .search-result-cell, main [data-t*="asset"], main article';
      let cells = Array.from(document.querySelectorAll(cellSelector)).filter((c) => !isChromeUiNode(c));

      if (cells.length === 0) {
        cells = Array.from(document.querySelectorAll('main a[href*="/images/"], main a[href*="/video/"]'))
          .filter((a) => !isChromeUiNode(a) && Boolean(pickThumb(a)));
      }

      cells.forEach((cell) => {
        const anchor = cell.tagName === 'A' ? cell : cell.querySelector('a[href*="/images/"], a[href*="/video/"], a[href]');
        const img = cell.querySelector('img');
        const thumbUrl = pickThumb(cell);
        if (!thumbUrl) return;

        const rawTitle = (img && img.getAttribute('alt')) ||
          (anchor && (anchor.getAttribute('title') || anchor.getAttribute('aria-label'))) ||
          (cell.innerText || '');
        const cleanTerm = rawTitle.replace(/\s+/g, ' ').trim();
        if (!cleanTerm || cleanTerm.length < 3 || cleanTerm.length > 90 || isNavNoise(cleanTerm)) return;
        const key = cleanTerm.toLowerCase();
        if (seenTerms.has(key)) return;
        seenTerms.add(key);
        const url = anchor && anchor.href ? anchor.href : window.location.href;
        trends.push({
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

    return trends.slice(0, maxItems);
  };

  let extracted = collect();
  const deadline = Date.now() + (maxItems > 30 ? 6500 : 4500);
  while ((extracted.length < maxItems || !extracted.some((it) => it.thumb_url)) && Date.now() < deadline) {
    if (extracted.length < maxItems) {
      window.scrollBy(0, 1400);
    }
    await sleep(500);
    extracted = collect();
  }
  return { items: extracted, blocked: null };
}

function scrapeImagesFromPage() {
  const images = [];
  const seenUrls = new Set();

  document.querySelectorAll('img').forEach(img => {
    const src = img.currentSrc || img.src || img.getAttribute('data-src');
    if (src && !src.startsWith('data:') && !seenUrls.has(src)) {
      const rect = img.getBoundingClientRect();
      if ((img.naturalWidth >= 120 && img.naturalHeight >= 120) || (rect.width >= 120 && rect.height >= 120)) {
        seenUrls.add(src);
        images.push({
          url: src,
          width: img.naturalWidth || Math.round(rect.width),
          height: img.naturalHeight || Math.round(rect.height),
          alt: img.alt || ''
        });
      }
    }
  });

  document.querySelectorAll('*').forEach(el => {
    const style = window.getComputedStyle(el);
    const bgImage = style.backgroundImage;
    if (bgImage && bgImage !== 'none' && bgImage.startsWith('url(')) {
      const urlMatch = bgImage.match(/url\(['"]?(.*?)['"]?\)/);
      if (urlMatch && urlMatch[1]) {
        const src = urlMatch[1];
        if (!src.startsWith('data:') && !seenUrls.has(src)) {
          const rect = el.getBoundingClientRect();
          if (rect.width >= 120 && rect.height >= 120) {
            seenUrls.add(src);
            images.push({
              url: src,
              width: Math.round(rect.width),
              height: Math.round(rect.height),
              alt: ''
            });
          }
        }
      }
    }
  });

  return images;
}
