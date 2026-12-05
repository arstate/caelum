// Content Script for Caelum — Prompt Studio
chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
  if (message && message.action === 'ping') {
    sendResponse({ status: 'ready' });
  }
});
