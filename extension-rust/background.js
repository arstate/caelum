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
    global: 'https://www.shutterstock.com/en/trends',
    asia: 'https://www.shutterstock.com/id/trends',
    europe: 'https://www.shutterstock.com/de/trends',
    middle_east: 'https://www.shutterstock.com/ar/trends',
    americas: 'https://www.shutterstock.com/es/trends'
  },
  adobe_stock: {
    global: 'https://stock.adobe.com/search?order=nb_downloads',
    asia: 'https://stock.adobe.com/jp/search?order=nb_downloads',
    europe: 'https://stock.adobe.com/de/search?order=nb_downloads',
    middle_east: 'https://stock.adobe.com/ae/search?order=nb_downloads',
    americas: 'https://stock.adobe.com/search?order=nb_downloads'
  }
};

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

chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
  if (message.action === 'scrapeImages') {
    chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      if (!tabs[0]) {
        sendResponse({ success: false, error: 'No active tab found' });
        return;
      }
      chrome.scripting.executeScript({
        target: { tabId: tabs[0].id, allFrames: true },
        function: scrapeImagesFromPage
      }, (results) => {
        if (chrome.runtime.lastError) {
          console.warn('Scraping warning:', chrome.runtime.lastError.message);
        }
        if (results && results.length > 0) {
          const allImages = results.flatMap(frameResult => frameResult.result || []);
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
        const buf = await response.arrayBuffer();
        const base64Data = arrayBufferToBase64(buf);
        sendResponse({ success: true, base64: base64Data });
      })
      .catch(error => {
        sendResponse({ success: false, error: error.message });
      });
    return true;
  }

  if (message.action === 'scrapeTrends') {
    const platform = message.platform === 'shutterstock' ? 'shutterstock' : 'adobe_stock';
    const region = (TREND_URLS[platform] && TREND_URLS[platform][message.region]) ? message.region : 'global';
    const keepOpen = Boolean(message.keepOpen);
    const targetUrl = TREND_URLS[platform][region];
    const groupTitle = buildTrendsGroupTitle(platform, region);

    let targetTabId = null;
    let finished = false;
    let safetyTimer = null;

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
        args: [platform]
      }, (results) => {
        if (!keepOpen) {
          chrome.tabs.remove(tabId).catch(() => {});
        }
        if (chrome.runtime.lastError) {
          sendResponse({ success: false, error: chrome.runtime.lastError.message });
          return;
        }
        const payload = results && results[0] && results[0].result;
        if (payload && payload.blocked) {
          sendResponse({ success: false, error: payload.blocked });
        } else if (payload && Array.isArray(payload.items) && payload.items.length > 0) {
          sendResponse({ success: true, data: payload.items });
        } else {
          sendResponse({ success: false, error: 'No trends found on page (enable Keep Tab Open to inspect)' });
        }
      });
    };

    const onRemoved = (tid) => {
      if (targetTabId !== null && tid === targetTabId && !finished) {
        finished = true;
        cleanup();
        sendResponse({ success: false, error: 'Trends tab was closed before extraction' });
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
          runExtraction(targetTabId);
        } else {
          sendResponse({ success: false, error: 'Trends tab creation timed out' });
        }
      }
    }, 15000);

    chrome.tabs.create({ url: targetUrl, active: true }, (tab) => {
      if (!tab || !tab.id) {
        if (!finished) {
          finished = true;
          cleanup();
          sendResponse({ success: false, error: 'Failed to open trends tab' });
        }
        return;
      }
      targetTabId = tab.id;
      groupTrendsTab(targetTabId, tab.windowId, groupTitle);

      if (tab.status === 'complete' && !finished) {
        finished = true;
        cleanup();
        runExtraction(targetTabId);
      }
    });
    return true;
  }

  if (message.action === 'useKeywordFromTrends') {
    chrome.runtime.sendMessage({
      action: 'fillMagicPrompt',
      keyword: message.keyword
    }).catch(() => {});
    sendResponse({ success: true });
    return true;
  }

  if (message.action === 'checkUpdate') {
    const currentVersion = chrome.runtime.getManifest().version || '0.0.0';
    fetch('https://api.github.com/repos/arstate/caelum/releases/latest', {
      headers: {
        Accept: 'application/vnd.github+json'
      }
    })
      .then(async (res) => {
        if (!res.ok) {
          throw new Error(`GitHub API HTTP ${res.status}`);
        }
        const data = await res.json();
        const assets = Array.isArray(data.assets) ? data.assets : [];
        const zipAsset = assets.find((a) =>
          a && typeof a.name === 'string' && a.name.toLowerCase().endsWith('.zip') && a.browser_download_url
        );
        const downloadUrl = (zipAsset && zipAsset.browser_download_url) || data.zipball_url || '';
        sendResponse({
          success: true,
          currentVersion,
          tagName: data.tag_name || '',
          body: data.body || '',
          downloadUrl,
          htmlUrl: data.html_url || ''
        });
      })
      .catch((err) => {
        sendResponse({
          success: false,
          currentVersion,
          error: err.message || 'Failed to check updates'
        });
      });
    return true;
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
});

async function extractTrendsData(platform) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const jitter = () => 1400 + Math.floor(Math.random() * 800);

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
        const row = node.tagName === 'TR' ? node : node.closest('tr');
        if (!row) return;
        const cells = row.querySelectorAll('td');
        const termCell = row.querySelector('[data-automation="results-cell"]') || cells[1] || cells[0];
        if (!termCell) return;
        const term = (termCell.innerText || '').trim();
        if (!term || seenTerms.has(term.toLowerCase())) return;
        seenTerms.add(term.toLowerCase());
        const linkEl = termCell.querySelector('a') || row.querySelector('a[href]');
        const url = linkEl ? linkEl.href : window.location.href;
        const results = cells[2] ? (cells[2].innerText || '').trim() : '';
        const demand = cells[3] ? (cells[3].innerText || '').trim() : '';
        const growth = cells[4] ? (cells[4].innerText || '').trim() : '';
        trends.push({ term, results, demand, growth, url, platform: 'shutterstock' });
      });

      if (trends.length === 0) {
        document.querySelectorAll('a[href*="/search/"], h2, h3').forEach((el) => {
          const term = (el.innerText || '').trim();
          if (term && term.length > 2 && term.length < 70 && !seenTerms.has(term.toLowerCase())) {
            seenTerms.add(term.toLowerCase());
            const linkEl = el.closest('a') || el.querySelector('a');
            trends.push({
              term,
              results: '',
              demand: '',
              growth: '',
              url: linkEl ? linkEl.href : window.location.href,
              platform: 'shutterstock'
            });
          }
        });
      }
    } else {
      const selectors = [
        '[data-t="search-result-cell"] a[href*="/images/"], [data-t="search-result-cell"] img',
        'div[data-testid="search-result-cell"] a[href], div[data-testid="search-result-cell"] img',
        '.search-result-cell a[href], .search-result-cell img',
        'a[href*="/images/"][title], a[href*="/video/"][title], img[alt]'
      ];
      const candidates = document.querySelectorAll(selectors.join(', '));
      candidates.forEach((el) => {
        const anchor = el.closest('a') || (el.tagName === 'A' ? el : null);
        const img = el.tagName === 'IMG' ? el : el.querySelector('img');
        const rawTitle = (anchor && (anchor.getAttribute('title') || anchor.getAttribute('aria-label'))) ||
          (img && img.getAttribute('alt')) ||
          (el.innerText || '');
        const cleanTerm = rawTitle.replace(/\s+/g, ' ').trim();
        if (!cleanTerm || cleanTerm.length < 3 || cleanTerm.length > 90) return;
        const key = cleanTerm.toLowerCase();
        if (seenTerms.has(key)) return;
        seenTerms.add(key);
        const url = anchor && anchor.href ? anchor.href : window.location.href;
        trends.push({
          term: cleanTerm,
          results: '',
          demand: 'Top Downloads',
          growth: '',
          url,
          platform: 'adobe_stock'
        });
      });
    }

    return trends.slice(0, 30);
  };

  let extracted = collect();
  const deadline = Date.now() + 7000;
  while (extracted.length === 0 && Date.now() < deadline) {
    await sleep(600);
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
