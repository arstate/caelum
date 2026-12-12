importScripts('bg_trends.js', 'bg_flow.js');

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

function extractFlowProjectId(rawUrl) {
  if (!rawUrl || typeof rawUrl !== 'string') return '';
  try {
    const u = new URL(rawUrl);
    if (u.origin !== 'https://flow.google.com') return '';
    const m = u.pathname.match(/^\/project\/([a-zA-Z0-9-]+)/);
    return m ? m[1] : '';
  } catch (_e) {
    return '';
  }
}

function waitForTabComplete(tabId, timeoutMs = 30000, waitForNavigation = false) {
  return new Promise((resolve, reject) => {
    let done = false;
    let timer = null;
    let sawLoading = !waitForNavigation;

    const finish = (fn, val) => {
      if (done) return;
      done = true;
      if (timer) clearTimeout(timer);
      chrome.tabs.onUpdated.removeListener(onUpdated);
      chrome.tabs.onRemoved.removeListener(onRemoved);
      fn(val);
    };

    const onRemoved = (tid) => {
      if (tid === tabId) finish(reject, new Error('Flow tab was closed'));
    };

    const onUpdated = (tid, changeInfo) => {
      if (tid !== tabId) return;
      if (changeInfo.status === 'loading' || changeInfo.url) sawLoading = true;
      if (sawLoading && changeInfo.status === 'complete') finish(resolve, true);
    };

    chrome.tabs.onUpdated.addListener(onUpdated);
    chrome.tabs.onRemoved.addListener(onRemoved);
    timer = setTimeout(() => finish(resolve, true), timeoutMs);

    if (!waitForNavigation) {
      chrome.tabs.get(tabId, (t) => {
        if (!chrome.runtime.lastError && t && t.status === 'complete' && !t.discarded) {
          finish(resolve, true);
        }
      });
    }
  });
}

async function ensureFlowTabGroup(tab) {
  if (!tab || !tab.id || !chrome.tabs.group) return;
  try {
    if (typeof tab.groupId === 'number' && tab.groupId !== -1) return;
    let existingGroupId = null;
    if (chrome.tabGroups && chrome.tabGroups.query) {
      existingGroupId = await new Promise((res) => {
        chrome.tabGroups.query({ windowId: tab.windowId, title: 'Caelum Flow' }, (groups) => {
          res(!chrome.runtime.lastError && groups && groups.length > 0 ? groups[0].id : null);
        });
      });
    }
    const groupOpts = existingGroupId !== null
      ? { groupId: existingGroupId, tabIds: [tab.id] }
      : { tabIds: [tab.id] };
    const groupId = await new Promise((res) => {
      chrome.tabs.group(groupOpts, (gid) => res(chrome.runtime.lastError ? null : gid));
    });
    if (existingGroupId === null && groupId !== null && groupId !== undefined && chrome.tabGroups && chrome.tabGroups.update) {
      await new Promise((res) => {
        chrome.tabGroups.update(groupId, { title: 'Caelum Flow', color: 'orange' }, () => res());
      });
    }
  } catch (_e) {}
}

async function findOrCreateFlowTab(projectUrl, { preferredWindowId = null, createIfMissing = true } = {}) {
  const targetProjectId = extractFlowProjectId(projectUrl);
  if (!targetProjectId) throw new Error('Invalid Flow Project URL.');

  const tabs = await new Promise((resolve, reject) => {
    chrome.tabs.query({}, (res) => {
      if (chrome.runtime.lastError) reject(new Error(chrome.runtime.lastError.message));
      else resolve(res || []);
    });
  });

  const pickPreferred = (list) => {
    if (!list || list.length === 0) return null;
    if (preferredWindowId !== null) {
      const sameWin = list.find((t) => t.windowId === preferredWindowId);
      if (sameWin) return sameWin;
    }
    return list[0];
  };

  const exactMatches = tabs.filter((t) => extractFlowProjectId(t.pendingUrl || t.url || '') === targetProjectId);
  const exactTab = pickPreferred(exactMatches);
  if (exactTab && exactTab.id) {
    return { tab: exactTab, created: false, navigated: false };
  }

  if (!createIfMissing) return null;

  let caelumGroupIds = new Set();
  if (chrome.tabGroups && chrome.tabGroups.query) {
    const groups = await new Promise((res) => {
      chrome.tabGroups.query({ title: 'Caelum Flow' }, (gs) => res(chrome.runtime.lastError ? [] : (gs || [])));
    });
    caelumGroupIds = new Set(groups.map((g) => g.id));
  }

  const groupMatches = tabs.filter((t) => caelumGroupIds.has(t.groupId));
  const flowMatches = tabs.filter((t) => /^https:\/\/flow\.google\.com(\/|$)/i.test(t.pendingUrl || t.url || ''));
  const reuseTab = pickPreferred(groupMatches) || pickPreferred(flowMatches);

  if (reuseTab && reuseTab.id) {
    const updatedTab = await new Promise((resolve, reject) => {
      chrome.tabs.update(reuseTab.id, { url: projectUrl, active: false }, (t) => {
        if (chrome.runtime.lastError) reject(new Error(chrome.runtime.lastError.message));
        else resolve(t || reuseTab);
      });
    });
    return { tab: updatedTab, created: false, navigated: true };
  }

  const createOpts = { url: projectUrl, active: false };
  if (preferredWindowId !== null) createOpts.windowId = preferredWindowId;
  const newTab = await new Promise((resolve, reject) => {
    chrome.tabs.create(createOpts, (nt) => {
      if (chrome.runtime.lastError || !nt || !nt.id) {
        reject(new Error((chrome.runtime.lastError && chrome.runtime.lastError.message) || 'Failed to open Flow tab'));
        return;
      }
      resolve(nt);
    });
  });
  return { tab: newTab, created: true, navigated: true };
}

async function ensureFlowTabReady(projectUrl, preferredWindowId = null, timeoutMs = 30000) {
  const { tab, created, navigated } = await findOrCreateFlowTab(projectUrl, { preferredWindowId, createIfMissing: true });
  await ensureFlowTabGroup(tab);
  if (!created && !navigated && tab.discarded) {
    await new Promise((res) => chrome.tabs.reload(tab.id, {}, () => res()));
    await waitForTabComplete(tab.id, timeoutMs, true);
  } else if (created || navigated || tab.status !== 'complete') {
    await waitForTabComplete(tab.id, timeoutMs, navigated);
  }
  return tab;
}

async function withFlowDebugger(tabId, fn) {
  if (!chrome.debugger) return { attached: false };
  const target = { tabId };
  const attached = await new Promise((res) => {
    chrome.debugger.attach(target, '1.3', () => res(!chrome.runtime.lastError));
  });
  if (!attached) return { attached: false };
  const sendCmd = (method, params) => new Promise((res) => {
    chrome.debugger.sendCommand(target, method, params, () => res(!chrome.runtime.lastError));
  });
  const clickAt = async (pt) => {
    await sendCmd('Input.dispatchMouseEvent', { type: 'mouseMoved', x: pt.x, y: pt.y });
    await sendCmd('Input.dispatchMouseEvent', { type: 'mousePressed', x: pt.x, y: pt.y, button: 'left', clickCount: 1 });
    await sendCmd('Input.dispatchMouseEvent', { type: 'mouseReleased', x: pt.x, y: pt.y, button: 'left', clickCount: 1 });
  };
  try {
    return { attached: true, result: await fn({ sendCmd, clickAt }) };
  } finally {
    await new Promise((res) => chrome.debugger.detach(target, () => res()));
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
    const backgroundMode = Boolean(message.background);
    const groupTitle = buildTrendsGroupTitle(platform, region);
    const pageTimeoutMs = limit > 25 ? 45000 : 25000;
    const maxPages = limit > 50 ? 6 : limit > 25 ? 4 : 2;

    const createTab = (winId, url) => new Promise((resolve, reject) => {
      const createOpts = { url, active: !backgroundMode };
      if (typeof winId === 'number') createOpts.windowId = winId;
      chrome.tabs.create(createOpts, (tab) => {
        if (chrome.runtime.lastError || !tab || !tab.id) {
          reject(new Error((chrome.runtime.lastError && chrome.runtime.lastError.message) || 'Failed to open trends tab'));
          return;
        }
        resolve(tab);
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
          if (!backgroundMode) {
            chrome.windows.update(tab.windowId, { focused: true }).catch(() => {});
          }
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

  if (message.action === 'openExternalUrl') {
    const targetUrl = typeof message.url === 'string' ? message.url.trim() : '';
    if (!targetUrl || !/^https?:\/\//i.test(targetUrl)) {
      sendResponse({ success: false, error: 'Invalid URL' });
      return false;
    }
    chrome.tabs.create({ url: targetUrl }, () => {
      if (chrome.runtime.lastError) {
        sendResponse({ success: false, error: chrome.runtime.lastError.message });
      } else {
        sendResponse({ success: true });
      }
    });
    return true;
  }

  if (message.action === 'generateFlowImage') {
    const projectUrl = typeof message.projectUrl === 'string' ? message.projectUrl.trim() : '';
    if (!/^https:\/\/flow\.google\.com\/project\/[a-zA-Z0-9-]+/.test(projectUrl)) {
      sendResponse({
        success: false,
        error: 'Invalid Flow Project URL. Expected https://flow.google.com/project/<id>'
      });
      return false;
    }
    const prompt = typeof message.prompt === 'string' ? message.prompt.trim() : '';
    if (!prompt) {
      sendResponse({ success: false, error: 'Prompt is empty' });
      return false;
    }
    const negativePrompt = typeof message.negativePrompt === 'string' ? message.negativePrompt.trim() : '';
    const fullPrompt = negativePrompt ? `${prompt}\n\nAvoid: ${negativePrompt}` : prompt;
    const mode = typeof message.mode === 'string' ? message.mode : 'Image';
    const model = typeof message.model === 'string' ? message.model : 'Nano Banana 2.1';
    const aspect = typeof message.aspect === 'string' ? message.aspect : '16:9';
    const thinking = typeof message.thinking === 'string' ? message.thinking : 'High';
    const count = Math.min(4, Math.max(1, Number(message.count) || 4));
    const preferredWindowId = typeof message.windowId === 'number' ? message.windowId : null;
    const rawRefImage = typeof message.refImage === 'string' ? message.refImage.trim() : '';

    const resolveRefDataUrl = async (src) => {
      if (!src) return '';
      if (src.startsWith('data:image/')) return src;
      if (/^https?:\/\//i.test(src)) {
        try {
          const resp = await fetch(src);
          if (!resp.ok) return '';
          const mime = resp.headers.get('content-type') || 'image/jpeg';
          return `data:${mime};base64,${arrayBufferToBase64(await resp.arrayBuffer())}`;
        } catch (_e) {
          return '';
        }
      }
      return '';
    };

    (async () => {
      let keepAlive = null;
      const cleanup = () => {
        if (keepAlive) {
          clearInterval(keepAlive);
          keepAlive = null;
        }
      };
      try {
        keepAlive = setInterval(() => {
          chrome.runtime.getPlatformInfo(() => {});
        }, 20000);

        const tab = await ensureFlowTabReady(projectUrl, preferredWindowId, 30000);
        const refDataUrl = await resolveRefDataUrl(rawRefImage);
        const execMain = (fn, args) => new Promise((resolve, reject) => {
          chrome.scripting.executeScript({
            target: { tabId: tab.id },
            world: 'MAIN',
            function: fn,
            args
          }, (results) => {
            if (chrome.runtime.lastError) {
              reject(new Error(chrome.runtime.lastError.message));
              return;
            }
            resolve(results && results[0] ? results[0].result : null);
          });
        });

        const sendTrustedSubmit = async (submitRect, inputRect) => {
          const res = await withFlowDebugger(tab.id, async ({ sendCmd, clickAt }) => {
            if (submitRect && submitRect.x > 0 && submitRect.y > 0) {
              await clickAt(submitRect);
            } else if (inputRect && inputRect.x > 0 && inputRect.y > 0) {
              await clickAt(inputRect);
              for (const type of ['keyDown', 'keyUp']) {
                await sendCmd('Input.dispatchKeyEvent', {
                  type, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, nativeVirtualKeyCode: 13
                });
              }
            }
            return true;
          });
          return res.attached;
        };

        const prep = await execMain(prepareFlowPrompt, [{ prompt: fullPrompt, mode, model, aspect, thinking, count, refImage: refDataUrl }]);
        if (!prep || !prep.success) {
          cleanup();
          sendResponse({
            success: false,
            error: (prep && prep.error) || 'Failed to prepare Flow prompt'
          });
          return;
        }

        const trustedOk = await sendTrustedSubmit(prep.submitRect, prep.inputRect);
        const payload = await execMain(waitForFlowImages, [{
          beforeUrls: prep.beforeUrls || [],
          targetCount: prep.targetCount || count,
          useFallbackClick: !trustedOk
        }]);
        cleanup();
        if (payload && payload.success) {
          sendResponse({ success: true, images: payload.images || [] });
        } else {
          sendResponse({
            success: false,
            error: (payload && payload.error) || 'Flow generation did not return images'
          });
        }
      } catch (err) {
        cleanup();
        sendResponse({ success: false, error: (err && err.message) || 'Flow automation failed' });
      }
    })();
    return true;
  }

  if (message.action === 'syncFlowSettings') {
    const projectUrl = typeof message.projectUrl === 'string' ? message.projectUrl.trim() : '';
    if (!extractFlowProjectId(projectUrl)) {
      sendResponse({ success: false, skipped: true });
      return false;
    }
    const mode = typeof message.mode === 'string' ? message.mode : 'Image';
    const model = typeof message.model === 'string' ? message.model : 'Nano Banana 2.1';
    const aspect = typeof message.aspect === 'string' ? message.aspect : '16:9';
    const thinking = typeof message.thinking === 'string' ? message.thinking : 'High';
    const count = Math.min(4, Math.max(1, Number(message.count) || 4));
    const keepOpen = Boolean(message.keepOpen);

    (async () => {
      try {
        const found = await findOrCreateFlowTab(projectUrl, { createIfMissing: false });
        const match = found && found.tab;
        if (!match || !match.id || match.discarded) {
          sendResponse({ success: false, skipped: true });
          return;
        }
        chrome.scripting.executeScript({
          target: { tabId: match.id },
          world: 'MAIN',
          function: applyFlowSettingsOnPage,
          args: [{ mode, model, aspect, thinking, count, keepOpen }]
        }, (results) => {
          if (chrome.runtime.lastError) {
            sendResponse({ success: false, error: chrome.runtime.lastError.message });
            return;
          }
          const payload = results && results[0] && results[0].result;
          sendResponse(payload || { success: true });
        });
      } catch (_e) {
        sendResponse({ success: false });
      }
    })();
    return true;
  }

  if (message.action === 'syncFlowProject') {
    const projectUrl = typeof message.projectUrl === 'string' ? message.projectUrl.trim() : '';
    if (!extractFlowProjectId(projectUrl)) {
      sendResponse({ success: false, error: 'Invalid Flow Project URL.' });
      return false;
    }
    const preferredWindowId = typeof message.windowId === 'number' ? message.windowId : null;

    (async () => {
      try {
        const flowTab = await ensureFlowTabReady(projectUrl, preferredWindowId, 25000);
        chrome.scripting.executeScript({
          target: { tabId: flowTab.id },
          world: 'MAIN',
          function: scrapeFlowProjectBatches
        }, (results) => {
          if (chrome.runtime.lastError) {
            sendResponse({ success: false, error: chrome.runtime.lastError.message });
            return;
          }
          const payload = results && results[0] && results[0].result;
          if (payload && payload.success) {
            sendResponse({ success: true, batches: payload.batches || [] });
          } else {
            sendResponse({ success: false, error: (payload && payload.error) || 'Failed to sync Flow project' });
          }
        });
      } catch (err) {
        sendResponse({ success: false, error: (err && err.message) || 'Flow project sync error' });
      }
    })();
    return true;
  }

  if (message.action === 'deleteFlowBatch') {
    const projectUrl = typeof message.projectUrl === 'string' ? message.projectUrl.trim() : '';
    const prompt = typeof message.prompt === 'string' ? message.prompt : '';
    const matchIndex = typeof message.matchIndex === 'number' ? message.matchIndex : -1;
    if (!extractFlowProjectId(projectUrl)) {
      sendResponse({ success: false, error: 'Invalid Flow Project URL.' });
      return false;
    }

    (async () => {
      try {
        const found = await findOrCreateFlowTab(projectUrl, { createIfMissing: false });
        const flowTab = found && found.tab;
        if (!flowTab || !flowTab.id) {
          sendResponse({ success: false, error: 'Flow project tab not open' });
          return;
        }

        const prep = await new Promise((resolve, reject) => {
          chrome.scripting.executeScript({
            target: { tabId: flowTab.id },
            world: 'MAIN',
            function: prepareDeleteFlowBatch,
            args: [{ prompt, matchIndex }]
          }, (results) => {
            if (chrome.runtime.lastError) {
              reject(new Error(chrome.runtime.lastError.message));
              return;
            }
            resolve(results && results[0] ? results[0].result : null);
          });
        });

        if (!prep || !prep.success || !prep.rect) {
          sendResponse({ success: false, error: (prep && prep.error) || 'Batch not found in Flow' });
          return;
        }

        const dbg = await withFlowDebugger(flowTab.id, ({ clickAt }) => clickAt(prep.rect));
        if (!dbg.attached) {
          sendResponse({ success: false, error: chrome.debugger ? 'Failed to attach debugger to Flow tab' : 'Debugger API unavailable' });
          return;
        }
        sendResponse({ success: true });
      } catch (err) {
        sendResponse({ success: false, error: (err && err.message) || 'Failed to delete Flow batch' });
      }
    })();
    return true;
  }

  return false;
});

function scrapeImagesFromPage() {
  const images = [];
  const seenUrls = new Set();

  const isFilteredImageUrl = (raw) => {
    if (!raw) return true;
    const src = raw.trim();
    if (!src || src.startsWith('data:') || src.startsWith('blob:')) return true;
    const lower = src.toLowerCase();
    if (/\.svg(\?|#|$)/i.test(lower)) return true;
    return (
      lower.includes('spacer') ||
      lower.includes('blank.') ||
      lower.includes('/placeholders/') ||
      lower.includes('placeholder.') ||
      lower.includes('favicon') ||
      lower.includes('avatar')
    );
  };

  const isAvatarUiNode = (el) => {
    if (!el) return false;
    if (el.closest && el.closest('[class*="avatar" i], [id*="avatar" i], [data-testid*="avatar" i], [data-t*="avatar" i]')) {
      return true;
    }
    const alt = (el.getAttribute && (el.getAttribute('alt') || el.getAttribute('aria-label') || '')).toLowerCase();
    return alt.includes('avatar') || alt === 'profile';
  };

  document.querySelectorAll('img').forEach(img => {
    const src = img.currentSrc || img.src || img.getAttribute('data-src');
    if (src && !isFilteredImageUrl(src) && !isAvatarUiNode(img) && !seenUrls.has(src)) {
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
    if (isAvatarUiNode(el)) return;
    const style = window.getComputedStyle(el);
    const bgImage = style.backgroundImage;
    if (bgImage && bgImage !== 'none' && bgImage.startsWith('url(')) {
      const urlMatch = bgImage.match(/url\(['"]?(.*?)['"]?\)/);
      if (urlMatch && urlMatch[1]) {
        const src = urlMatch[1].trim();
        if (!isFilteredImageUrl(src) && !seenUrls.has(src)) {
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

