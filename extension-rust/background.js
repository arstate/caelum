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

function buildTrendUrl(platform, region, assetType, sortBy, page = 1, keyword = '') {
  const base = (TREND_URLS[platform] && TREND_URLS[platform][region]) || TREND_URLS.adobe_stock.global;
  const pageNum = Math.max(1, Number(page) || 1);
  const cleanKw = (keyword || '').trim();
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
    const pageParam = pageNum > 1 ? `&page=${pageNum}` : '';
    const cleanSlug = cleanKw
      .toLowerCase()
      .replace(/[^\p{L}\p{N}]+/gu, '-')
      .replace(/^-+|-+$/g, '');
    const slug = cleanSlug ? `/${encodeURIComponent(cleanSlug)}` : '';
    if (assetType === 'video') {
      return `${root}/video/search${slug}?sort=${ssSort}${pageParam}`;
    }
    const typeQueryMap = {
      photo: '&image_type=photo',
      vector: '&image_type=vector',
      illust: '&image_type=illustration'
    };
    return `${base}${slug}?sort=${ssSort}${typeQueryMap[assetType] || ''}${pageParam}`;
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
    photo: 'filters%5Bcontent_type%3Aphoto%5D=1',
    vector: 'filters%5Bcontent_type%3Azip_vector%5D=1',
    illust: 'filters%5Bcontent_type%3Aillustration%5D=1',
    video: 'filters%5Bcontent_type%3Avideo%5D=1'
  };
  const params = [];
  if (cleanKw) params.push(`k=${encodeURIComponent(cleanKw)}`);
  params.push(`order=${order}`);
  if (filterMap[assetType]) params.push(filterMap[assetType]);
  if (pageNum > 1) params.push(`search_page=${pageNum}`);
  return `${base}?${params.join('&')}`;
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
    const keyword = typeof message.keyword === 'string' ? message.keyword.trim() : '';
    const keepOpen = Boolean(message.keepOpen);
    const groupTitle = buildTrendsGroupTitle(platform, region);
    const pageTimeoutMs = limit > 25 ? 45000 : 25000;
    const maxPages = limit > 50 ? 6 : limit > 25 ? 4 : 2;

    const createTab = (winId, url) => new Promise((resolve, reject) => {
      const createOpts = { url, active: true };
      if (typeof winId === 'number') createOpts.windowId = winId;
      chrome.tabs.create(createOpts, (tab) => {
        if (chrome.runtime.lastError || !tab || !tab.id) {
          reject(new Error((chrome.runtime.lastError && chrome.runtime.lastError.message) || 'Failed to open trends tab'));
          return;
        }
        resolve(tab);
      });
    });

    const waitForTabComplete = (tabId, timeoutMs) => new Promise((resolve, reject) => {
      let done = false;
      let timer = null;

      const finish = (fn, val) => {
        if (done) return;
        done = true;
        if (timer) clearTimeout(timer);
        chrome.tabs.onUpdated.removeListener(onUpdated);
        chrome.tabs.onRemoved.removeListener(onRemoved);
        fn(val);
      };

      const onRemoved = (tid) => {
        if (tid === tabId) finish(reject, new Error('Trends tab was closed before extraction'));
      };

      const onUpdated = (tid, changeInfo) => {
        if (tid === tabId && changeInfo.status === 'complete') {
          finish(resolve, true);
        }
      };

      chrome.tabs.onUpdated.addListener(onUpdated);
      chrome.tabs.onRemoved.addListener(onRemoved);

      timer = setTimeout(() => {
        chrome.tabs.get(tabId, (t) => {
          if (chrome.runtime.lastError || !t) {
            finish(reject, new Error('Trends tab closed before completion'));
          } else {
            finish(resolve, true);
          }
        });
      }, timeoutMs);

      chrome.tabs.get(tabId, (t) => {
        if (!chrome.runtime.lastError && t && t.status === 'complete') {
          finish(resolve, true);
        }
      });
    });

    const navigateTab = (tabId, url, timeoutMs) => new Promise((resolve, reject) => {
      let done = false;
      let timer = null;

      const finish = (fn, val) => {
        if (done) return;
        done = true;
        if (timer) clearTimeout(timer);
        chrome.tabs.onUpdated.removeListener(onUpdated);
        chrome.tabs.onRemoved.removeListener(onRemoved);
        fn(val);
      };

      const onRemoved = (tid) => {
        if (tid === tabId) finish(reject, new Error('Trends tab was closed before extraction'));
      };

      let sawLoading = false;
      const onUpdated = (tid, changeInfo) => {
        if (tid !== tabId) return;
        if (changeInfo.status === 'loading' || changeInfo.url) {
          sawLoading = true;
        }
        if (sawLoading && changeInfo.status === 'complete') {
          finish(resolve, true);
        }
      };

      chrome.tabs.onUpdated.addListener(onUpdated);
      chrome.tabs.onRemoved.addListener(onRemoved);

      timer = setTimeout(() => {
        chrome.tabs.get(tabId, (t) => {
          if (chrome.runtime.lastError || !t) {
            finish(reject, new Error('Trends tab closed before completion'));
          } else {
            finish(resolve, true);
          }
        });
      }, timeoutMs);

      chrome.tabs.update(tabId, { url }, () => {
        if (chrome.runtime.lastError) {
          finish(reject, new Error(chrome.runtime.lastError.message));
        }
      });
    });

    const runExtraction = (tabId, pageLimit) => new Promise((resolve, reject) => {
      chrome.scripting.executeScript({
        target: { tabId },
        function: extractTrendsData,
        args: [platform, assetType, sortBy, pageLimit]
      }, (results) => {
        if (chrome.runtime.lastError) {
          reject(new Error(chrome.runtime.lastError.message));
          return;
        }
        resolve(results && results[0] && results[0].result);
      });
    });

    const resolveWindowId = () => new Promise((resolve) => {
      if (typeof message.windowId === 'number') {
        resolve(message.windowId);
      } else if (chrome.windows && chrome.windows.getLastFocused) {
        chrome.windows.getLastFocused({ windowTypes: ['normal'] }, (win) => {
          if (chrome.runtime.lastError) {
            resolve(null);
            return;
          }
          resolve(win && typeof win.id === 'number' ? win.id : null);
        });
      } else {
        resolve(null);
      }
    });

    (async () => {
      let targetTabId = null;
      let shouldCloseTab = !keepOpen;
      try {
        const winId = await resolveWindowId();
        const firstUrl = buildTrendUrl(platform, region, assetType, sortBy, 1, keyword);
        const tab = await createTab(winId, firstUrl);
        targetTabId = tab.id;

        if (typeof tab.windowId === 'number') {
          chrome.windows.update(tab.windowId, { focused: true }).catch(() => {});
          if (keepOpen) {
            groupTrendsTab(targetTabId, tab.windowId, groupTitle);
          }
        }

        const merged = new Map();
        for (let page = 1; page <= maxPages; page++) {
          const pageUrl = page === 1
            ? firstUrl
            : buildTrendUrl(platform, region, assetType, sortBy, page, keyword);
          if (page === 1) {
            await waitForTabComplete(targetTabId, pageTimeoutMs);
          } else {
            await navigateTab(targetTabId, pageUrl, pageTimeoutMs);
          }

          const remaining = limit - merged.size;
          const payload = await runExtraction(targetTabId, Math.min(100, remaining + 10));
          if (payload && payload.blocked) {
            shouldCloseTab = false;
            sendResponse({ success: false, error: payload.blocked });
            return;
          }

          const pageItems = (payload && Array.isArray(payload.items)) ? payload.items : [];
          let addedThisPage = 0;
          for (const item of pageItems) {
            const key = (item.url && item.url !== pageUrl ? item.url : '') || (item.term || '').toLowerCase();
            if (!key) continue;
            if (!merged.has(key)) {
              merged.set(key, item);
              addedThisPage++;
            } else {
              const existing = merged.get(key);
              if (!existing.thumb_url && item.thumb_url) {
                merged.set(key, item);
              }
            }
          }

          if (merged.size >= limit || addedThisPage === 0) {
            break;
          }
        }

        if (shouldCloseTab && targetTabId !== null) {
          chrome.tabs.remove(targetTabId).catch(() => {});
        }

        const items = Array.from(merged.values()).slice(0, limit);
        if (items.length > 0) {
          sendResponse({ success: true, data: items });
        } else {
          sendResponse({ success: false, error: 'No trends found on page (enable Keep Tab Open to inspect)' });
        }
      } catch (err) {
        if (shouldCloseTab && targetTabId !== null) {
          chrome.tabs.remove(targetTabId).catch(() => {});
        }
        sendResponse({ success: false, error: (err && err.message) || 'Failed to scrape trends' });
      }
    })();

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

  if (message.action === 'pingNativeUpdater') {
    if (!chrome.runtime.sendNativeMessage) {
      sendResponse({ available: false });
      return false;
    }
    chrome.runtime.sendNativeMessage(
      'com.caelum.updater',
      { action: 'ping' },
      (resp) => {
        if (chrome.runtime.lastError || !resp || !resp.ok) {
          sendResponse({ available: false });
        } else {
          sendResponse({ available: true });
        }
      }
    );
    return true;
  }

  if (message.action === 'applyNativeUpdate') {
    if (!chrome.runtime.sendNativeMessage) {
      sendResponse({ success: false, nativeMissing: true, error: '' });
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
            error: ''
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
        'header, nav, footer, aside, [role="navigation"], [role="banner"], [role="menu"], [role="complementary"], [data-t*="filter"], [data-t*="facet"], [data-t*="sidebar"], [data-t*="search-filters"], [data-automation*="filter"]'
      )
    );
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
        const img = cell.querySelector('img');
        const thumbUrl = pickThumb(cell);
        if (!thumbUrl) return;

        const rawTitle = (cell.querySelector('meta[itemprop="name"]') && cell.querySelector('meta[itemprop="name"]').getAttribute('content')) ||
          (img && img.getAttribute('alt')) ||
          (anchor && (anchor.getAttribute('title') || anchor.getAttribute('aria-label'))) ||
          (cell.innerText || '');
        const collapsed = rawTitle.replace(/\s+/g, ' ').trim();
        const cleanTerm = collapsed.length > 90 ? collapsed.slice(0, 90).trim() : collapsed;
        if (!cleanTerm || cleanTerm.length < 3 || isNavNoise(cleanTerm)) return;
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
