(function () {
  'use strict';

  let messageCallback = null;
  let storageSyncCallback = null;
  const pendingMessages = [];

  if (typeof chrome !== 'undefined' && chrome.storage && chrome.storage.onChanged) {
    chrome.storage.onChanged.addListener((changes, areaName) => {
      if (areaName !== 'local' || !changes) return;
      const delta = {};
      Object.keys(changes).forEach((k) => {
        delta[k] = changes[k].newValue;
      });
      if (storageSyncCallback) {
        try {
          storageSyncCallback(JSON.stringify(delta));
        } catch (err) {
          console.error('[extBridge] storageSync callback error:', err);
        }
      }
    });
  }

  if (typeof chrome !== 'undefined' && chrome.runtime && chrome.runtime.onMessage) {
    chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
      if (message && (message.action === 'contextMenuScrape' || message.action === 'fillMagicPrompt')) {
        const serialized = JSON.stringify(message);
        if (messageCallback) {
          try {
            messageCallback(serialized);
          } catch (err) {
            console.error('[extBridge] message callback error:', err);
          }
        } else {
          pendingMessages.push(serialized);
        }
        if (sendResponse) sendResponse({ ok: true });
      }
      return false;
    });
  }

  window.__extBridge = {
    scrapeImages: function () {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        chrome.runtime.sendMessage({ action: 'scrapeImages' }, (res) => {
          if (chrome.runtime.lastError) {
            reject(chrome.runtime.lastError.message);
            return;
          }
          if (res && res.success) {
            resolve(JSON.stringify(res.images || []));
          } else {
            reject((res && res.error) || 'Failed to scrape images');
          }
        });
      });
    },

    onStorageSync: function (cb) {
      storageSyncCallback = cb;
    },

    fetchImageBase64: function (url) {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        chrome.runtime.sendMessage({ action: 'fetchImage', url: url }, (res) => {
          if (chrome.runtime.lastError) {
            reject(chrome.runtime.lastError.message);
            return;
          }
          if (res && res.success && res.base64) {
            resolve(res.base64);
          } else {
            reject((res && res.error) || 'Failed to fetch image');
          }
        });
      });
    },

    scrapeTrends: function (optionsJson) {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        let opts = {};
        if (optionsJson) {
          try {
            opts = JSON.parse(optionsJson);
          } catch (_e) {
            opts = {};
          }
        }
        const dispatch = (windowId) => {
          chrome.runtime.sendMessage({
            action: 'scrapeTrends',
            platform: opts.platform || 'adobe_stock',
            region: opts.region || 'global',
            assetType: opts.assetType || 'all',
            sortBy: opts.sortBy || 'downloads',
            limit: Number(opts.limit) || 25,
            keyword: typeof opts.keyword === 'string' ? opts.keyword.trim() : '',
            keepOpen: Boolean(opts.keepOpen),
            background: Boolean(opts.background),
            windowId: typeof windowId === 'number' ? windowId : null
          }, (res) => {
            if (chrome.runtime.lastError) {
              reject(chrome.runtime.lastError.message);
              return;
            }
            if (res && res.success) {
              resolve(JSON.stringify(res.data || []));
            } else {
              reject((res && res.error) || 'Failed to scrape trends');
            }
          });
        };
        if (chrome.windows && chrome.windows.getCurrent) {
          chrome.windows.getCurrent((win) => {
            if (chrome.runtime.lastError) {
              dispatch(null);
              return;
            }
            dispatch(win && typeof win.id === 'number' ? win.id : null);
          });
        } else {
          dispatch(null);
        }
      });
    },

    storageGet: function (keysJson) {
      return new Promise((resolve) => {
        const keys = JSON.parse(keysJson || 'null');
        if (typeof chrome !== 'undefined' && chrome.storage && chrome.storage.local) {
          chrome.storage.local.get(keys, (items) => {
            if (chrome.runtime.lastError) {
              resolve('{}');
              return;
            }
            resolve(JSON.stringify(items || {}));
          });
        } else {
          const out = {};
          if (Array.isArray(keys)) {
            keys.forEach((k) => {
              const v = localStorage.getItem(k);
              if (v !== null) {
                try { out[k] = JSON.parse(v); } catch { out[k] = v; }
              }
            });
          }
          resolve(JSON.stringify(out));
        }
      });
    },

    closeTrendsTabs: function () {
      return new Promise((resolve) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          resolve(false);
          return;
        }
        chrome.runtime.sendMessage({ action: 'closeTrendsTabs' }, () => {
          if (chrome.runtime.lastError) {
            resolve(false);
            return;
          }
          resolve(true);
        });
      });
    },

    storageSet: function (objJson) {
      return new Promise((resolve, reject) => {
        const obj = JSON.parse(objJson || '{}');
        if (typeof chrome !== 'undefined' && chrome.storage && chrome.storage.local) {
          chrome.storage.local.set(obj, () => {
            if (chrome.runtime.lastError) {
              reject(chrome.runtime.lastError.message);
            } else {
              resolve(true);
            }
          });
        } else {
          try {
            Object.keys(obj).forEach((k) => {
              localStorage.setItem(k, JSON.stringify(obj[k]));
            });
            resolve(true);
          } catch (e) {
            reject(e.message || 'localStorage quota exceeded');
          }
        }
      });
    },

    copyText: async function (text) {
      try {
        await navigator.clipboard.writeText(text);
        return true;
      } catch (_e) {
        const ta = document.createElement('textarea');
        ta.value = text;
        ta.style.position = 'fixed';
        ta.style.opacity = '0';
        document.body.appendChild(ta);
        ta.select();
        const ok = document.execCommand('copy');
        document.body.removeChild(ta);
        return ok;
      }
    },

    onExtMessage: function (cb) {
      messageCallback = cb;
      while (pendingMessages.length > 0 && messageCallback) {
        const msg = pendingMessages.shift();
        try {
          messageCallback(msg);
        } catch (err) {
          console.error('[extBridge] flush error:', err);
        }
      }
    },

    getAppVersion: function () {
      if (typeof chrome !== 'undefined' && chrome.runtime && chrome.runtime.getManifest) {
        return chrome.runtime.getManifest().version || '0.0.0';
      }
      return '0.0.0';
    },

    getExtensionId: function () {
      if (typeof chrome !== 'undefined' && chrome.runtime && chrome.runtime.id) {
        return chrome.runtime.id;
      }
      return '';
    },

    checkNativeUpdater: function () {
      return new Promise((resolve) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          resolve(false);
          return;
        }
        chrome.runtime.sendMessage({ action: 'pingNativeUpdater' }, (res) => {
          if (chrome.runtime.lastError || !res) {
            resolve(false);
            return;
          }
          resolve(Boolean(res.available));
        });
      });
    },

    getPlatformOs: function () {
      return new Promise((resolve) => {
        if (typeof chrome !== 'undefined' && chrome.runtime && chrome.runtime.getPlatformInfo) {
          chrome.runtime.getPlatformInfo((info) => {
            if (chrome.runtime.lastError || !info || !info.os) {
              resolve('linux');
            } else {
              resolve(info.os);
            }
          });
          return;
        }
        const ua = (navigator.userAgent || '').toLowerCase();
        if (ua.includes('mac')) resolve('mac');
        else if (ua.includes('win')) resolve('win');
        else resolve('linux');
      });
    },

    checkUpdates: async function () {
      const currentVersion =
        typeof chrome !== 'undefined' && chrome.runtime && chrome.runtime.getManifest
          ? chrome.runtime.getManifest().version || '0.0.0'
          : '0.0.0';
      const os = await window.__extBridge.getPlatformOs();
      try {
        const res = await fetch('https://api.github.com/repos/arstate/caelum/releases/latest', {
          headers: { Accept: 'application/vnd.github+json' }
        });
        if (res.status === 404) {
          return JSON.stringify({
            success: false,
            currentVersion,
            os,
            error: 'No GitHub release published yet for arstate/caelum.'
          });
        }
        if (!res.ok) {
          return JSON.stringify({
            success: false,
            currentVersion,
            os,
            error: 'GitHub API HTTP ' + res.status
          });
        }
        const data = await res.json();
        const assets = Array.isArray(data.assets) ? data.assets : [];
        const zipAssets = assets.filter((a) =>
          a && typeof a.name === 'string' && a.name.toLowerCase().endsWith('.zip') && a.browser_download_url
        );
        const osSuffix = os === 'mac' ? '-macos.zip' : os === 'win' ? '-windows.zip' : '-linux.zip';
        const osAsset =
          zipAssets.find((a) => a.name.toLowerCase().endsWith(osSuffix)) ||
          zipAssets.find((a) => {
            const n = a.name.toLowerCase();
            return !n.endsWith('-macos.zip') && !n.endsWith('-windows.zip') && !n.endsWith('-linux.zip');
          }) ||
          zipAssets[0];
        const downloadUrl = (osAsset && osAsset.browser_download_url) || data.zipball_url || '';
        return JSON.stringify({
          success: true,
          currentVersion,
          os,
          tagName: data.tag_name || '',
          body: data.body || '',
          downloadUrl,
          htmlUrl: data.html_url || ''
        });
      } catch (err) {
        return JSON.stringify({
          success: false,
          currentVersion,
          os,
          error: (err && err.message) || 'Failed to check updates'
        });
      }
    },

    applyNativeUpdate: function (downloadUrl) {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        chrome.runtime.sendMessage({ action: 'applyNativeUpdate', downloadUrl: downloadUrl || '' }, (res) => {
          if (chrome.runtime.lastError) {
            reject(chrome.runtime.lastError.message);
            return;
          }
          resolve(JSON.stringify(res || { success: false, error: 'Empty response' }));
        });
      });
    },

    openExtensionsPage: function () {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        chrome.runtime.sendMessage({ action: 'openExtensionsPage' }, (res) => {
          if (chrome.runtime.lastError) {
            reject(chrome.runtime.lastError.message);
            return;
          }
          resolve(JSON.stringify(res || { success: true }));
        });
      });
    },

    generateFlowImage: function (payloadJson) {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        let payload = {};
        try {
          payload = JSON.parse(payloadJson || '{}');
        } catch (_e) {
          reject('Invalid Flow payload JSON');
          return;
        }
        const dispatch = (windowId) => {
          chrome.runtime.sendMessage({
            action: 'generateFlowImage',
            projectUrl: payload.projectUrl || '',
            prompt: payload.prompt || '',
            negativePrompt: payload.negativePrompt || '',
            mode: payload.mode || 'Image',
            model: payload.model || 'Nano Banana 2.1',
            aspect: payload.aspect || '16:9',
            thinking: payload.thinking || 'High',
            count: Number(payload.count) || 4,
            refImage: payload.refImage || '',
            windowId: typeof windowId === 'number' ? windowId : null
          }, (res) => {
            if (chrome.runtime.lastError) {
              reject(chrome.runtime.lastError.message);
              return;
            }
            if (res && res.success) {
              resolve(JSON.stringify(res));
            } else {
              reject((res && res.error) || 'Flow generation failed');
            }
          });
        };
        if (chrome.windows && chrome.windows.getCurrent) {
          chrome.windows.getCurrent((win) => {
            if (chrome.runtime.lastError) {
              dispatch(null);
              return;
            }
            dispatch(win && typeof win.id === 'number' ? win.id : null);
          });
        } else {
          dispatch(null);
        }
      });
    },

    syncFlowSettings: function (payloadJson) {
      return new Promise((resolve) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          resolve(false);
          return;
        }
        let payload = {};
        try {
          payload = JSON.parse(payloadJson || '{}');
        } catch (_e) {
          resolve(false);
          return;
        }
        chrome.runtime.sendMessage({
          action: 'syncFlowSettings',
          projectUrl: payload.projectUrl || '',
          mode: payload.mode || 'Image',
          model: payload.model || 'Nano Banana 2.1',
          aspect: payload.aspect || '16:9',
          thinking: payload.thinking || 'High',
          count: Number(payload.count) || 4,
          keepOpen: Boolean(payload.keepOpen)
        }, (res) => {
          if (chrome.runtime.lastError) {
            resolve(false);
            return;
          }
          resolve(Boolean(res && res.success));
        });
      });
    },

    syncFlowProject: function (projectUrl) {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        const dispatch = (windowId) => {
          chrome.runtime.sendMessage({
            action: 'syncFlowProject',
            projectUrl: projectUrl || '',
            windowId
          }, (res) => {
            if (chrome.runtime.lastError) {
              reject(chrome.runtime.lastError.message);
              return;
            }
            if (res && res.success) {
              resolve(JSON.stringify(res));
            } else {
              reject((res && res.error) || 'Flow project sync failed');
            }
          });
        };
        if (chrome.windows && chrome.windows.getCurrent) {
          chrome.windows.getCurrent((win) => {
            dispatch(!chrome.runtime.lastError && win && typeof win.id === 'number' ? win.id : null);
          });
        } else {
          dispatch(null);
        }
      });
    },

    deleteFlowBatch: function (payloadJson) {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        let payload = {};
        try {
          payload = JSON.parse(payloadJson || '{}');
        } catch (_e) {
          reject('Invalid delete payload');
          return;
        }
        chrome.runtime.sendMessage({
          action: 'deleteFlowBatch',
          projectUrl: payload.projectUrl || '',
          prompt: payload.prompt || '',
          matchIndex: typeof payload.matchIndex === 'number' ? payload.matchIndex : -1
        }, (res) => {
          if (chrome.runtime.lastError) {
            reject(chrome.runtime.lastError.message);
            return;
          }
          if (res && res.success) {
            resolve(JSON.stringify(res));
          } else {
            reject((res && res.error) || 'Flow delete failed');
          }
        });
      });
    },

    openExternalUrl: function (url) {
      return new Promise((resolve, reject) => {
        if (typeof chrome === 'undefined' || !chrome.runtime) {
          reject('Chrome runtime unavailable');
          return;
        }
        chrome.runtime.sendMessage({ action: 'openExternalUrl', url: url || '' }, (res) => {
          if (chrome.runtime.lastError) {
            reject(chrome.runtime.lastError.message);
            return;
          }
          resolve(Boolean(res && res.success));
        });
      });
    },

          openFullscreenTab: function () {
      return new Promise((resolve) => {
        if (typeof chrome !== 'undefined' && chrome.tabs && chrome.runtime && chrome.runtime.getURL) {
          const url = chrome.runtime.getURL('sidepanel.html');
          chrome.tabs.create({ url }, () => {
            resolve(!chrome.runtime.lastError);
          });
          return;
        }
        if (typeof window !== 'undefined' && window.open) {
          window.open(window.location.href, '_blank');
          resolve(true);
          return;
        }
        resolve(false);
      });
    },

    downloadFile: function (url, filename) {
      return new Promise((resolve) => {
        if (typeof chrome !== 'undefined' && chrome.downloads && chrome.downloads.download) {
          chrome.downloads.download(
            {
              url: url,
              filename: filename || 'Caelum_Exports/export.png',
              conflictAction: 'uniquify'
            },
            (downloadId) => {
              if (chrome.runtime && chrome.runtime.lastError) {
                resolve(JSON.stringify({ success: false, error: chrome.runtime.lastError.message }));
              } else {
                resolve(JSON.stringify({ success: true, id: downloadId }));
              }
            }
          );
          return;
        }
        try {
          const a = document.createElement('a');
          a.href = url;
          a.download = (filename || 'export.png').split('/').pop();
          document.body.appendChild(a);
          a.click();
          a.remove();
          resolve(JSON.stringify({ success: true, fallback: true }));
        } catch (err) {
          resolve(JSON.stringify({ success: false, error: String(err) }));
        }
      });
    },

    closeCurrentTab: function () {
      return new Promise((resolve) => {
        if (typeof chrome !== 'undefined' && chrome.tabs && chrome.tabs.getCurrent) {
          chrome.tabs.getCurrent((tab) => {
            if (!chrome.runtime.lastError && tab && typeof tab.id === 'number') {
              chrome.tabs.remove(tab.id, () => {
                resolve(!chrome.runtime.lastError);
              });
            } else {
              if (typeof window !== 'undefined' && window.close) {
                window.close();
              }
              resolve(true);
            }
          });
          return;
        }
        if (typeof window !== 'undefined' && window.close) {
          window.close();
        }
        resolve(true);
      });
    }
  };
})();
