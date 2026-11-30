// PAGE_GUARD (bridge.md §9.6, BRIDGE-DOC-001, BRIDGE-DOC-002): registered by the shell with
// addDocumentStartJavaScript for https://appassets.androidplatform.net before the first loadUrl, it
// runs in every frame of the asset origin before any of the frame's own script. Packaged as the
// asset page/guard.js; the asset handler never serves it.
(() => {
  'use strict';
  const define = Object.defineProperty;
  const own = Object.getOwnPropertyDescriptor;

  // 1. Frames are inert.
  for (const name of ['HTMLIFrameElement', 'HTMLFrameElement', 'HTMLObjectElement', 'HTMLEmbedElement']) {
    const C = window[name];
    if (typeof C !== 'function' || !C.prototype) continue;
    const proto = C.prototype;
    for (const prop of ['contentWindow', 'contentDocument']) {
      try { define(proto, prop, { get: () => null, enumerable: true, configurable: false }); } catch (_) {}
    }
    if (name === 'HTMLObjectElement' || name === 'HTMLEmbedElement') {
      try {
        define(proto, 'getSVGDocument', { value: function getSVGDocument() { return null; }, writable: false, configurable: false });
      } catch (_) {}
    }
  }

  // 2. Elements that open a frame, a link or a base are refused.
  const BANNED = new Set(['iframe', 'frame', 'frameset', 'object', 'embed', 'portal', 'fencedframe', 'link', 'base']);
  const localName = (qualified) => {
    const s = String(qualified).toLowerCase();
    const colon = s.indexOf(':');
    return colon >= 0 ? s.slice(colon + 1) : s;
  };
  const refuse = () => { throw new DOMException('Not allowed.', 'NotSupportedError'); };
  const D = Document.prototype;
  const createElement = D.createElement;
  const createElementNS = D.createElementNS;
  define(D, 'createElement', {
    value: function (name, options) {
      if (BANNED.has(String(name).toLowerCase())) refuse();
      return createElement.call(this, name, options);
    },
    writable: false,
    configurable: false,
  });
  define(D, 'createElementNS', {
    value: function (ns, qualified, options) {
      if (BANNED.has(localName(qualified))) refuse();
      return createElementNS.call(this, ns, qualified, options);
    },
    writable: false,
    configurable: false,
  });

  // 3. Such elements, and a meta with http-equiv, are removed as soon as they are added.
  const SELECTOR = Array.from(BANNED).join(',') + ',meta[http-equiv]';
  const unwanted = (el) => BANNED.has(el.localName) || (el.localName === 'meta' && el.hasAttribute('http-equiv'));
  new MutationObserver((records) => {
    for (const record of records) {
      for (const node of record.addedNodes) {
        if (node.nodeType !== 1) continue;
        // The offending elements go, never the node that holds them: the page's own <head> holds the
        // CSP meta of §9.4, and removing the head would take its <style> with it (r-1). A CSP meta
        // removed after it was parsed keeps its policy, and the header sends the same policy.
        if (unwanted(node)) node.remove();
        else for (const el of node.querySelectorAll(SELECTOR)) el.remove();
      }
    }
  }).observe(document, { childList: true, subtree: true });

  // 4. Channels out are removed.
  const missed = [];
  const channels = Object.getOwnPropertyNames(window).filter((n) => /^(webkit|moz)?RTC/.test(n)).concat([
    'fetch', 'XMLHttpRequest', 'WebSocket', 'WebSocketStream', 'WebTransport', 'EventSource', 'Worker',
    'SharedWorker', 'ServiceWorker', 'ServiceWorkerContainer', 'PresentationRequest', 'caches', 'indexedDB',
    'openDatabase', 'open',
  ]);
  for (const name of channels) {
    const d = own(window, name);
    if (d && !d.configurable) { missed.push(name); continue; }
    try {
      define(window, name, { value: undefined, writable: false, configurable: false });
    } catch (_) {
      missed.push(name);
    }
  }
  const N = Navigator.prototype;
  for (const name of [
    'sendBeacon', 'serviceWorker', 'geolocation', 'vibrate', 'share', 'canShare', 'clipboard', 'credentials',
    'mediaDevices', 'bluetooth', 'usb', 'serial', 'hid', 'presentation', 'registerProtocolHandler',
  ]) {
    const d = own(N, name);
    if (d && !d.configurable) { missed.push('navigator.' + name); continue; }
    try {
      define(N, name, { get: () => undefined, enumerable: true, configurable: false });
    } catch (_) {
      missed.push('navigator.' + name);
    }
  }
  // What step 4 could not remove: the exfiltration harness reads it, and empty is the pass (§10.3).
  define(window, '__tdGuardMissed', { value: missed, writable: false, configurable: false });

  // 5. window.TaskDeckBridge, crypto, trustedTypes, requestAnimationFrame, Image and the DOM are left as they are.
})();
