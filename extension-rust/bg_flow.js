async function applyFlowSettingsOnPage(cfg) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const targetCount = Math.min(4, Math.max(1, Number(cfg && cfg.count) || 4));
  const mode = (cfg && cfg.mode) || 'Image';
  const model = (cfg && cfg.model) || 'Nano Banana 2.1';
  const aspect = (cfg && cfg.aspect) || '16:9';
  const thinking = (cfg && cfg.thinking) || 'High';
  const keepPopoverOpen = Boolean(cfg && cfg.keepOpen);

  const dispatchClick = (el) => {
    if (!el) return;
    const opts = { bubbles: true, cancelable: true, view: window };
    try { el.dispatchEvent(new PointerEvent('pointerdown', opts)); } catch (_e) {}
    try { el.dispatchEvent(new MouseEvent('mousedown', opts)); } catch (_e) {}
    try { el.dispatchEvent(new PointerEvent('pointerup', opts)); } catch (_e) {}
    try { el.dispatchEvent(new MouseEvent('mouseup', opts)); } catch (_e) {}
    el.click();
  };

  const clickMatching = (selector, needle) => {
    const lower = needle.toLowerCase();
    const els = Array.from(document.querySelectorAll(selector));
    const exact = els.find((el) => {
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) return false;
      const txt = (el.innerText || el.textContent || el.getAttribute('aria-label') || '').trim().toLowerCase();
      return txt === lower;
    });
    if (exact) {
      dispatchClick(exact);
      return true;
    }
    const partial = els.find((el) => {
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) return false;
      const txt = (el.innerText || el.textContent || el.getAttribute('aria-label') || '').trim().toLowerCase();
      return txt.includes(lower);
    });
    if (partial) {
      dispatchClick(partial);
      return true;
    }
    return false;
  };

  const settingsBtn = document.querySelector('button[aria-label="Settings trigger"]') ||
    Array.from(document.querySelectorAll('button, [role="button"]')).find((el) => {
      const t = (el.innerText || el.textContent || '').trim();
      return /nano banana|x[1-4]\b/i.test(t) && el.getBoundingClientRect().width > 0;
    });

  if (!settingsBtn) {
    return { success: false, error: 'Flow settings trigger not found on page.' };
  }

  const isOpen = () => Boolean(
    document.querySelector('button[aria-label="Select model family"], button[aria-label^="Aspect ratio:"]')
  );

  if (!isOpen()) {
    dispatchClick(settingsBtn);
    for (let i = 0; i < 10 && !isOpen(); i++) {
      await sleep(80);
    }
  }

  if (isOpen()) {
    clickMatching('button[role="radio"]', mode);
    await sleep(80);

    const aspectTrigger = document.querySelector('button[aria-label^="Aspect ratio:"]');
    if (aspectTrigger && !(aspectTrigger.getAttribute('aria-label') || '').includes(aspect)) {
      dispatchClick(aspectTrigger);
      await sleep(220);
      clickMatching('[role="menuitemradio"], [role="option"], [role="menuitem"]', aspect);
      await sleep(160);
    }

    const modelTrigger = document.querySelector('button[aria-label="Select model family"]');
    if (modelTrigger && !(modelTrigger.innerText || '').toLowerCase().includes(model.toLowerCase())) {
      dispatchClick(modelTrigger);
      await sleep(220);
      clickMatching('[role="menuitem"], [role="menuitemradio"], [role="option"]', model);
      await sleep(160);
    }

    clickMatching('button[role="radio"]', thinking);
    await sleep(80);
    clickMatching('button[role="radio"]', `x${targetCount}`);
    await sleep(120);

    if (!keepPopoverOpen && isOpen()) {
      dispatchClick(settingsBtn);
      await sleep(180);
      if (isOpen()) {
        document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
        await sleep(150);
      }
    }
  }

  return { success: true };
}

async function prepareFlowPrompt(cfg) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const targetCount = Math.min(4, Math.max(1, Number(cfg && cfg.count) || 4));
  const promptText = (cfg && cfg.prompt) || '';
  const mode = (cfg && cfg.mode) || 'Image';
  const model = (cfg && cfg.model) || 'Nano Banana 2.1';
  const aspect = (cfg && cfg.aspect) || '16:9';
  const thinking = (cfg && cfg.thinking) || 'High';
  const refImage = (cfg && cfg.refImage) || '';

  if (window.location.href.includes('accounts.google.com')) {
    return { success: false, error: 'Google login required in Flow tab. Sign in and retry.' };
  }

  const bodyText = (document.body && document.body.innerText) || '';
  if (/out of credits|insufficient credits|no credits remaining/i.test(bodyText)) {
    return { success: false, error: 'Flow reports no credits remaining.' };
  }

  const dispatchClick = (el) => {
    if (!el) return;
    const opts = { bubbles: true, cancelable: true, view: window };
    try { el.dispatchEvent(new PointerEvent('pointerdown', opts)); } catch (_e) {}
    try { el.dispatchEvent(new MouseEvent('mousedown', opts)); } catch (_e) {}
    try { el.dispatchEvent(new PointerEvent('pointerup', opts)); } catch (_e) {}
    try { el.dispatchEvent(new MouseEvent('mouseup', opts)); } catch (_e) {}
    el.click();
  };

  const findPromptInput = () => {
    const selectors = [
      '[role="textbox"][contenteditable="true"]',
      '[contenteditable="true"][aria-label*="prompt" i]',
      '[contenteditable="true"][data-placeholder*="What do you want to create" i]',
      'textarea[placeholder*="What do you want to create" i]',
      '[contenteditable="true"]',
      'textarea'
    ];
    for (const sel of selectors) {
      const els = Array.from(document.querySelectorAll(sel));
      const visible = els.find((el) => {
        const r = el.getBoundingClientRect();
        return r.width > 80 && r.height > 16;
      });
      if (visible) return visible;
    }
    return null;
  };

  let inputEl = findPromptInput();
  for (let i = 0; i < 30 && !inputEl; i++) {
    await sleep(500);
    inputEl = findPromptInput();
  }
  if (!inputEl) {
    if (window.location.href.includes('accounts.google.com') || /sign in/i.test(bodyText.slice(0, 500))) {
      return { success: false, error: 'Google login required in Flow tab.' };
    }
    return { success: false, error: 'Could not find Flow prompt input on page.' };
  }

  const clickMatching = (selector, needle) => {
    const lower = needle.toLowerCase();
    const els = Array.from(document.querySelectorAll(selector));
    const exact = els.find((el) => {
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) return false;
      const txt = (el.innerText || el.textContent || el.getAttribute('aria-label') || '').trim().toLowerCase();
      return txt === lower;
    });
    if (exact) { dispatchClick(exact); return true; }
    const partial = els.find((el) => {
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) return false;
      const txt = (el.innerText || el.textContent || el.getAttribute('aria-label') || '').trim().toLowerCase();
      return txt.includes(lower);
    });
    if (partial) { dispatchClick(partial); return true; }
    return false;
  };

  const settingsBtn = document.querySelector('button[aria-label="Settings trigger"]') ||
    Array.from(document.querySelectorAll('button, [role="button"]')).find((el) => {
      const t = (el.innerText || el.textContent || '').trim();
      return /nano banana|x[1-4]\b/i.test(t) && el.getBoundingClientRect().width > 0;
    });
  const isPopoverOpen = () => Boolean(
    document.querySelector('button[aria-label="Select model family"], button[aria-label^="Aspect ratio:"]')
  );

  const pillText = settingsBtn ? (settingsBtn.innerText || '').toLowerCase() : '';
  const pillMatches = settingsBtn &&
    pillText.includes(model.toLowerCase()) &&
    pillText.includes(`x${targetCount}`) &&
    !isPopoverOpen();

  if (settingsBtn && !pillMatches) {
    if (!isPopoverOpen()) {
      dispatchClick(settingsBtn);
      for (let i = 0; i < 10 && !isPopoverOpen(); i++) await sleep(80);
    }
    if (isPopoverOpen()) {
      clickMatching('button[role="radio"]', mode);
      await sleep(80);
      const aspectTrigger = document.querySelector('button[aria-label^="Aspect ratio:"]');
      if (aspectTrigger && !(aspectTrigger.getAttribute('aria-label') || '').includes(aspect)) {
        dispatchClick(aspectTrigger);
        await sleep(220);
        clickMatching('[role="menuitemradio"], [role="option"], [role="menuitem"]', aspect);
        await sleep(160);
      }
      const modelTrigger = document.querySelector('button[aria-label="Select model family"]');
      if (modelTrigger && !(modelTrigger.innerText || '').toLowerCase().includes(model.toLowerCase())) {
        dispatchClick(modelTrigger);
        await sleep(220);
        clickMatching('[role="menuitem"], [role="menuitemradio"], [role="option"]', model);
        await sleep(160);
      }
      clickMatching('button[role="radio"]', thinking);
      await sleep(80);
      clickMatching('button[role="radio"]', `x${targetCount}`);
      await sleep(120);
      if (isPopoverOpen()) {
        dispatchClick(settingsBtn);
        await sleep(320);
        if (isPopoverOpen()) {
          document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
          await sleep(240);
        }
      }
    }
  }

  // Attach reference image if provided
  if (refImage) {
    try {
      const resp = await fetch(refImage);
      if (!resp.ok) {
        return { success: false, error: 'Failed to read reference image data.' };
      }
      const blob = await resp.blob();
      const ext = (blob.type || 'image/jpeg').split('/')[1] || 'jpg';
      const file = new File([blob], `caelum-ref.${ext}`, { type: blob.type || 'image/jpeg' });

      let fileInput = document.querySelector('input[type="file"]');
      if (!fileInput) {
        const addBtn = document.querySelector('button[aria-label="Add ingredients to the prompt box"]');
        if (addBtn) {
          dispatchClick(addBtn);
          for (let i = 0; i < 15 && !fileInput; i++) {
            await sleep(120);
            fileInput = document.querySelector('input[type="file"]');
          }
        }
      }

      if (!fileInput) {
        return { success: false, error: 'Flow reference image uploader not found.' };
      }

      const composerWrap = inputEl.closest('form, [role="region"]') || inputEl.parentElement?.parentElement || document;
      const countComposerImgs = () => composerWrap.querySelectorAll('img').length;
      const beforeComposerCount = countComposerImgs();

      const dt = new DataTransfer();
      dt.items.add(file);
      fileInput.files = dt.files;
      fileInput.dispatchEvent(new Event('change', { bubbles: true }));
      fileInput.dispatchEvent(new Event('input', { bubbles: true }));

      for (let i = 0; i < 40; i++) {
        await sleep(200);
        if (countComposerImgs() > beforeComposerCount) {
          await sleep(450);
          break;
        }
      }

      if (document.querySelector('button.sidebar-upload-btn')) {
        document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
        await sleep(220);
      }
    } catch (_e) {
      return { success: false, error: 'Failed to attach reference image in Flow.' };
    }
  }

  // Snapshot existing images AFTER ref image attachment so ref thumbnail isn't treated as output
  const beforeUrls = [];
  const beforeSeen = new Set();
  document.querySelectorAll('img').forEach((img) => {
    [img.currentSrc, img.src].forEach((u) => {
      if (u && !beforeSeen.has(u)) {
        beforeSeen.add(u);
        beforeUrls.push(u);
      }
    });
  });

  // Focus & inject prompt into Slate/contenteditable or textarea
  inputEl.focus();
  if (inputEl.tagName === 'TEXTAREA' || inputEl.tagName === 'INPUT') {
    if (inputEl._valueTracker) inputEl._valueTracker.setValue('');
    const proto = inputEl.tagName === 'TEXTAREA'
      ? window.HTMLTextAreaElement.prototype
      : window.HTMLInputElement.prototype;
    const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;
    if (setter) setter.call(inputEl, promptText);
    else inputEl.value = promptText;
    inputEl.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText', data: promptText }));
    inputEl.dispatchEvent(new Event('change', { bubbles: true }));
  } else {
    try {
      const sel = window.getSelection();
      const range = document.createRange();
      range.selectNodeContents(inputEl);
      sel.removeAllRanges();
      sel.addRange(range);
      document.execCommand('delete', false, null);
      document.execCommand('insertText', false, promptText);
    } catch (_e) {
      inputEl.textContent = promptText;
    }
    inputEl.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText', data: promptText }));
  }

  await sleep(260);

  const submitBtn = document.querySelector(
    'button[aria-label="Start generation"]:not([disabled]), button[aria-label*="Generate" i]:not([disabled]), button[type="submit"]:not([disabled])'
  );
  let submitRect = null;
  if (submitBtn) {
    const r = submitBtn.getBoundingClientRect();
    if (r.width > 0 && r.height > 0) {
      submitRect = { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) };
    }
  }
  const tbRect = inputEl.getBoundingClientRect();
  const inputRect = { x: Math.round(tbRect.left + tbRect.width / 2), y: Math.round(tbRect.top + tbRect.height / 2) };

  return {
    success: true,
    beforeUrls,
    targetCount,
    submitRect,
    inputRect
  };
}

async function waitForFlowImages(cfg) {
  const beforeUrls = new Set((cfg && cfg.beforeUrls) || []);
  const targetCount = Math.min(4, Math.max(1, Number(cfg && cfg.targetCount) || 4));
  const useFallbackClick = Boolean(cfg && cfg.useFallbackClick);

  if (useFallbackClick) {
    const inputEl = document.querySelector('[role="textbox"][contenteditable="true"], textarea');
    if (inputEl) {
      inputEl.focus();
      const enterOpts = { key: 'Enter', code: 'Enter', keyCode: 13, which: 13, bubbles: true, cancelable: true };
      inputEl.dispatchEvent(new KeyboardEvent('keydown', enterOpts));
      inputEl.dispatchEvent(new KeyboardEvent('keypress', enterOpts));
      inputEl.dispatchEvent(new KeyboardEvent('keyup', enterOpts));
    }
    const submitBtn = document.querySelector('button[aria-label="Start generation"]:not([disabled])');
    if (submitBtn) {
      submitBtn.click();
    }
  }

  const isGeneratedImg = (img) => {
    const src = img.currentSrc || img.src || '';
    if (!src || beforeUrls.has(src)) return false;
    if (!/^(https:\/\/|blob:|data:image\/)/i.test(src)) return false;
    if (src.includes('lh3.googleusercontent.com/a/') || src.includes('gstatic.com')) return false;
    if (img.closest('header, nav, [role="navigation"], [role="banner"], [role="menu"], [role="dialog"]')) return false;
    if (/avatar|profile|logo|icon/i.test(img.alt || '')) return false;
    return img.complete && img.naturalWidth >= 200 && img.naturalHeight >= 200;
  };

  const imgToDataUrl = async (img) => {
    const src = img.currentSrc || img.src || '';
    try {
      const canvas = document.createElement('canvas');
      const maxDim = 1024;
      const scale = Math.min(1, maxDim / Math.max(img.naturalWidth || 1, img.naturalHeight || 1));
      canvas.width = Math.max(1, Math.round((img.naturalWidth || 512) * scale));
      canvas.height = Math.max(1, Math.round((img.naturalHeight || 512) * scale));
      const ctx = canvas.getContext('2d');
      if (ctx) {
        ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
        const url = canvas.toDataURL('image/jpeg', 0.88);
        if (url && url.startsWith('data:image/')) return url;
      }
    } catch (_e) {}
    try {
      const resp = await fetch(src, { credentials: 'include' });
      if (resp.ok) {
        const blob = await resp.blob();
        return await new Promise((res) => {
          const reader = new FileReader();
          reader.onloadend = () => res(typeof reader.result === 'string' ? reader.result : src);
          reader.onerror = () => res(src);
          reader.readAsDataURL(blob);
        });
      }
    } catch (_e2) {}
    return src;
  };

  const collectNewImages = () => {
    const found = [];
    const seen = new Set();
    document.querySelectorAll('img').forEach((img) => {
      if (!isGeneratedImg(img)) return;
      const src = img.currentSrc || img.src;
      if (!seen.has(src)) {
        seen.add(src);
        found.push(img);
      }
    });
    return found;
  };

  return await new Promise((resolve) => {
    const deadlineMs = 120000;
    let settled = false;
    let settleTimer = null;
    let pollTimer = null;
    let deadlineTimer = null;
    let observer = null;

    const finish = async (res) => {
      if (settled) return;
      settled = true;
      if (settleTimer) clearTimeout(settleTimer);
      if (pollTimer) clearInterval(pollTimer);
      if (deadlineTimer) clearTimeout(deadlineTimer);
      if (observer) observer.disconnect();
      if (res && res.success && Array.isArray(res.imgNodes)) {
        const converted = await Promise.all(res.imgNodes.map((node) => imgToDataUrl(node)));
        resolve({ success: true, images: converted });
      } else {
        resolve(res);
      }
    };

    const check = () => {
      const imgs = collectNewImages();
      if (imgs.length >= targetCount) {
        finish({ success: true, imgNodes: imgs.slice(0, targetCount) });
        return;
      }
      const alertNode = document.querySelector('[role="alert"], [aria-live="assertive"]');
      if (alertNode) {
        const alertText = (alertNode.innerText || '').trim();
        if (/\b(out of credits|insufficient credits|policy|violat|blocked|failed to generate|something went wrong)\b/i.test(alertText)) {
          finish({ success: false, error: alertText.slice(0, 140) });
          return;
        }
      }
      if (imgs.length > 0 && !settleTimer) {
        settleTimer = setTimeout(() => {
          const latest = collectNewImages();
          if (latest.length > 0) {
            finish({ success: true, imgNodes: latest.slice(0, targetCount) });
          }
        }, 8000);
      }
    };

    observer = new MutationObserver(() => check());
    observer.observe(document.body, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ['src', 'srcset']
    });
    pollTimer = setInterval(check, 900);
    deadlineTimer = setTimeout(() => {
      const imgs = collectNewImages();
      if (imgs.length > 0) {
        finish({ success: true, imgNodes: imgs.slice(0, targetCount) });
      } else {
        finish({ success: false, error: 'Timed out waiting for Flow images (120s).' });
      }
    }, deadlineMs);
  });
}

async function scrapeFlowProjectBatches() {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  if (window.location.href.includes('accounts.google.com')) {
    return { success: false, error: 'Google login required in Flow tab. Sign in and retry.' };
  }

  for (let i = 0; i < 25; i++) {
    if (document.querySelector('button[aria-label="Trash batch"]')) {
      break;
    }
    if (i >= 6 && document.querySelector('[role="textbox"][contenteditable="true"]')) {
      await sleep(800);
      break;
    }
    await sleep(400);
  }

  const isBatchImg = (img) => {
    const src = img.currentSrc || img.src || '';
    if (!src || !/^(https:\/\/|blob:|data:image\/)/i.test(src)) return false;
    if (src.includes('lh3.googleusercontent.com/a/') || src.includes('gstatic.com')) return false;
    if (img.closest('header, nav, [role="navigation"], [role="banner"], [role="menu"], [role="dialog"]')) return false;
    if (/avatar|profile|logo|icon/i.test(img.alt || '')) return false;
    return true;
  };

  const imgToDataUrl = async (img) => {
    const src = img.currentSrc || img.src || '';
    try {
      if (!img.complete || img.naturalWidth < 80) {
        await new Promise((res) => {
          const t = setTimeout(res, 2000);
          img.addEventListener('load', () => { clearTimeout(t); res(); }, { once: true });
          img.addEventListener('error', () => { clearTimeout(t); res(); }, { once: true });
        });
      }
      if (img.naturalWidth >= 80 && img.naturalHeight >= 80) {
        const canvas = document.createElement('canvas');
        const maxDim = 768;
        const scale = Math.min(1, maxDim / Math.max(img.naturalWidth || 1, img.naturalHeight || 1));
        canvas.width = Math.max(1, Math.round(img.naturalWidth * scale));
        canvas.height = Math.max(1, Math.round(img.naturalHeight * scale));
        const ctx = canvas.getContext('2d');
        if (ctx) {
          ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
          const url = canvas.toDataURL('image/jpeg', 0.82);
          if (url && url.startsWith('data:image/')) return url;
        }
      }
    } catch (_e) {}
    try {
      const resp = await fetch(src, { credentials: 'include' });
      if (resp.ok) {
        const blob = await resp.blob();
        return await new Promise((res) => {
          const reader = new FileReader();
          reader.onloadend = () => res(typeof reader.result === 'string' ? reader.result : src);
          reader.onerror = () => res(src);
          reader.readAsDataURL(blob);
        });
      }
    } catch (_e2) {}
    return src;
  };

  const findScrollContainer = () => {
    const sample = document.querySelector('button[aria-label="Trash batch"]');
    let cur = sample ? sample.parentElement : null;
    while (cur && cur !== document.body) {
      const st = window.getComputedStyle(cur);
      if ((st.overflowY === 'auto' || st.overflowY === 'scroll') && cur.scrollHeight > cur.clientHeight + 40) {
        return cur;
      }
      cur = cur.parentElement;
    }
    return document.scrollingElement || document.documentElement;
  };

  const collected = new Map();

  const collectVisibleBatches = async () => {
    const trashBtns = Array.from(document.querySelectorAll('button[aria-label="Trash batch"]'));
    for (const btn of trashBtns) {
      let container = btn.parentElement;
      for (let i = 0; i < 8 && container; i++) {
        const imgs = Array.from(container.querySelectorAll('img')).filter(isBatchImg);
        if (imgs.length > 0) break;
        container = container.parentElement;
      }
      if (!container) continue;
      const imgNodes = Array.from(container.querySelectorAll('img')).filter(isBatchImg);
      if (imgNodes.length === 0) continue;

      const rawUrls = imgNodes.map((im) => im.currentSrc || im.src || '').filter(Boolean);
      const key = rawUrls[0];
      if (!key || collected.has(key)) continue;

      const promptEl = container.querySelector(
        '[aria-label][role="button"], button[aria-label]:not([aria-label="Favorite"]):not([aria-label="Reuse prompt"]):not([aria-label="More options"]):not([aria-label="Download batch"]):not([aria-label="Trash batch"])'
      );
      const prompt = (promptEl && promptEl.getAttribute('aria-label'))
        ? promptEl.getAttribute('aria-label').trim()
        : 'Flow generation';

      const firstImg = imgNodes[0];
      let aspect = '16:9';
      if (firstImg && firstImg.naturalWidth && firstImg.naturalHeight) {
        const r = firstImg.naturalWidth / firstImg.naturalHeight;
        if (r < 0.72) aspect = '9:16';
        else if (r < 0.9) aspect = '3:4';
        else if (r <= 1.12) aspect = '1:1';
        else if (r <= 1.45) aspect = '4:3';
        else if (r >= 2.0) aspect = '21:9';
      }

      const dataUrls = await Promise.all(imgNodes.slice(0, 4).map((node) => imgToDataUrl(node)));
      collected.set(key, {
        id: `flow_sync_${collected.size}_${Date.now()}`,
        prompt,
        negative_prompt: '',
        model: 'Flow',
        aspect,
        thinking: 'Synced',
        count: dataUrls.length,
        images: dataUrls,
        ref_thumb: null
      });
    }
  };

  const scroller = findScrollContainer();
  const prevTop = scroller ? scroller.scrollTop : 0;
  if (scroller) {
    scroller.scrollTop = 0;
    await sleep(300);
    const maxScroll = Math.max(0, scroller.scrollHeight - scroller.clientHeight);
    const step = Math.max(320, Math.round((scroller.clientHeight || 600) * 0.75));
    for (let y = 0; y <= maxScroll + step && collected.size < 40; y += step) {
      await collectVisibleBatches();
      if (y >= maxScroll) break;
      scroller.scrollTop = Math.min(maxScroll, y + step);
      await sleep(350);
    }
    scroller.scrollTop = prevTop;
  } else {
    await collectVisibleBatches();
  }

  return { success: true, batches: Array.from(collected.values()) };
}

async function prepareDeleteFlowBatch(cfg) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const rawPrompt = ((cfg && cfg.prompt) || '').trim().toLowerCase();
  const targetPrompt = rawPrompt.split('\n\navoid:')[0].trim();

  const findScrollContainer = () => {
    const sample = document.querySelector('button[aria-label="Trash batch"]');
    let cur = sample ? sample.parentElement : null;
    while (cur && cur !== document.body) {
      const st = window.getComputedStyle(cur);
      if ((st.overflowY === 'auto' || st.overflowY === 'scroll') && cur.scrollHeight > cur.clientHeight + 40) {
        return cur;
      }
      cur = cur.parentElement;
    }
    return document.scrollingElement || document.documentElement;
  };

  const findMatchingBtn = () => {
    const trashBtns = Array.from(document.querySelectorAll('button[aria-label="Trash batch"]'));
    if (!targetPrompt) return null;
    for (const btn of trashBtns) {
      let container = btn.parentElement;
      for (let i = 0; i < 8 && container; i++) {
        if (container.querySelectorAll('img').length > 0) break;
        container = container.parentElement;
      }
      if (!container) continue;
      const promptEl = container.querySelector(
        '[aria-label][role="button"], button[aria-label]:not([aria-label="Favorite"]):not([aria-label="Reuse prompt"]):not([aria-label="More options"]):not([aria-label="Download batch"]):not([aria-label="Trash batch"])'
      );
      const label = ((promptEl && promptEl.getAttribute('aria-label')) || '').trim().toLowerCase();
      if (label === targetPrompt || (label && (targetPrompt.includes(label) || label.includes(targetPrompt)))) {
        return btn;
      }
    }
    return null;
  };

  let targetBtn = findMatchingBtn();
  if (!targetBtn) {
    const scroller = findScrollContainer();
    if (scroller) {
      scroller.scrollTop = 0;
      await sleep(250);
      const maxScroll = Math.max(0, scroller.scrollHeight - scroller.clientHeight);
      const step = Math.max(320, Math.round((scroller.clientHeight || 600) * 0.75));
      for (let y = 0; y <= maxScroll + step; y += step) {
        targetBtn = findMatchingBtn();
        if (targetBtn || y >= maxScroll) break;
        scroller.scrollTop = Math.min(maxScroll, y + step);
        await sleep(320);
      }
    }
  }

  if (!targetBtn) {
    return { success: false, error: 'Matching batch not found in Flow project.' };
  }

  targetBtn.scrollIntoView({ block: 'center', inline: 'center' });
  await sleep(180);
  const r = targetBtn.getBoundingClientRect();
  if (r.width === 0 || r.height === 0) {
    return { success: false, error: 'Trash button is not visible.' };
  }
  return {
    success: true,
    rect: { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) }
  };
}
