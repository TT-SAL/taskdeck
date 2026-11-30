// Tests of PAGE_GUARD's step 3 (android/page/guard.js; bridge.md §9.6, BRIDGE-DOC-001), run with
//   node --test android/page/test/*.test.mjs
// Node 22, no packages. The guard runs in an empty context with a small stand-in DOM: just what the
// guard touches, so that the observer's callback can be fed added nodes. The emulator's appearance
// check (ScreensTest) proves the same on a real WebView.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const guard = readFileSync(join(here, '..', 'guard.js'), 'utf8');

// An element of the stand-in DOM: a tag, attributes, children, a parent.
class El {
  constructor(name, attrs = {}, children = []) {
    this.nodeType = 1;
    this.localName = name;
    this.attrs = attrs;
    this.children = [];
    this.parent = null;
    for (const c of children) this.append(c);
  }
  append(c) { c.parent = this; this.children.push(c); return this; }
  hasAttribute(a) { return Object.prototype.hasOwnProperty.call(this.attrs, a); }
  remove() {
    if (!this.parent) return;
    this.parent.children = this.parent.children.filter((c) => c !== this);
    this.parent = null;
  }
  // Only the selector the guard builds: a list of tag names, and meta[http-equiv].
  matches(selector) {
    return selector.split(',').some((s) => s === 'meta[http-equiv]'
      ? this.localName === 'meta' && this.hasAttribute('http-equiv')
      : this.localName === s);
  }
  descendants() { return this.children.flatMap((c) => [c, ...c.descendants()]); }
  querySelector(selector) { return this.descendants().find((d) => d.matches(selector)) ?? null; }
  querySelectorAll(selector) { return this.descendants().filter((d) => d.matches(selector)); }
}

function runGuard() {
  let callback = null;
  class Document {}
  Document.prototype.createElement = () => {};
  Document.prototype.createElementNS = () => {};
  class Navigator {}
  const window = {};
  const context = {
    window, Document, Navigator, document: {},
    DOMException: class extends Error {},
    MutationObserver: class { constructor(cb) { callback = cb; } observe() {} },
  };
  vm.runInNewContext(guard, context);
  assert.ok(callback, 'the guard registers a MutationObserver');
  return (nodes) => callback([{ addedNodes: nodes }]);
}

test('r-1: a head that holds the CSP meta keeps its style; only the meta goes', () => {
  const added = runGuard();
  const meta = new El('meta', { 'http-equiv': 'Content-Security-Policy', content: "default-src 'none'" });
  const style = new El('style');
  const head = new El('head', {}, [new El('meta', { charset: 'utf-8' }), meta, style]);
  const html = new El('html', {}, [head]);
  added([head]);
  assert.equal(head.parent, html, 'the head stays in the document');
  assert.ok(head.children.includes(style), 'the style stays in the head');
  assert.ok(!head.children.includes(meta), 'the http-equiv meta is removed');
  assert.equal(head.children.length, 2, 'the charset meta stays');
});

test('a node added at run time loses every banned element and http-equiv meta it holds, and keeps the rest', () => {
  const added = runGuard();
  const body = new El('body');
  const text = new El('p');
  const frame = new El('iframe');
  const deep = new El('meta', { 'http-equiv': 'refresh', content: '0;url=https://example.invalid/' });
  const link = new El('link', { rel: 'prefetch' });
  const div = new El('div', {}, [text, frame, new El('span', {}, [deep, link])]);
  body.append(div);
  added([div]);
  assert.equal(div.parent, body, 'the container stays');
  assert.deepEqual(div.querySelectorAll('iframe,link,meta[http-equiv]'), [], 'nothing banned survives');
  assert.ok(div.children.includes(text), 'the harmless child stays');
});

test('a banned element added by itself is removed', () => {
  const added = runGuard();
  const body = new El('body');
  for (const name of ['iframe', 'object', 'embed', 'link', 'base', 'frame', 'portal']) {
    const el = new El(name);
    body.append(el);
    added([el]);
    assert.equal(el.parent, null, `${name} is removed`);
  }
  const meta = new El('meta', { 'http-equiv': 'refresh' });
  body.append(meta);
  added([meta]);
  assert.equal(meta.parent, null, 'a meta with http-equiv is removed');
  assert.deepEqual(body.children, []);
});
