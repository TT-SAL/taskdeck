// Runs the prototype's own code in Node, without a browser, so its planner can be asked questions.
//   const { load } = require('./harness'); const x = load('2026-12-18T13:13'); x("BLOCKS.length"); x.key('g');
// x(code) evaluates code inside the prototype; x.key(name) presses a key. Nothing is written to disk.
const fs = require('fs'), path = require('path'), vm = require('vm');
const SRC = path.join(__dirname, '..', 'prototype', 'src');
let doc;
function el(tag) {
  return { tagName: tag, style: new Proxy({ setProperty() {} }, { get: (t, k) => k in t ? t[k] : '', set: (t, k, v) => (t[k] = v, true) }), dataset: {}, children: [], value: '', textContent: '', innerHTML: '', className: '', scrollTop: 0, offsetTop: 0, offsetHeight: 0, offsetWidth: 0, clientHeight: 500, clientWidth: 300,
    classList: { s: new Set(), add(x) { this.s.add(x); }, remove(x) { this.s.delete(x); }, toggle(x, on) { on === undefined ? (this.s.has(x) ? this.s.delete(x) : this.s.add(x)) : on ? this.s.add(x) : this.s.delete(x); }, contains(x) { return this.s.has(x); } },
    addEventListener() {}, removeEventListener() {}, appendChild(c) { this.children.push(c); return c; }, insertBefore(c) { this.children.unshift(c); return c; }, focus() { doc.activeElement = this; }, blur() { if (doc.activeElement === this) doc.activeElement = null; }, select() {}, setSelectionRange() {},
    insertAdjacentHTML() {}, setAttribute() {}, getAttribute() { return null; }, removeAttribute() {}, click() {}, remove() {}, querySelector() { return null; }, querySelectorAll() { return []; }, closest() { return null; }, getBoundingClientRect() { return { left: 0, top: 0, width: 1920, height: 1080 }; }, setPointerCapture() {},
    getContext() { return { font: '', measureText: s => ({ width: String(s).length * 6 }) }; }, get firstElementChild() { return null; }, get lastChild() { return this.children[this.children.length - 1] || el('x'); } };
}
function load(now) {
  const byId = {}, get = s => byId[s] || (byId[s] = el(s)), store = {}, L = {};
  doc = { activeElement: null, hidden: false, fonts: null, createElement: el, querySelector: get, querySelectorAll: () => [], styleSheets: [], getElementById: i => get('#' + i), addEventListener() {}, body: el('body'), documentElement: el('html') };
  const ctx = { console, document: doc, location: { search: now ? '?now=' + now : '' }, URLSearchParams, Date, Math, JSON, Set, Map, Array, Object, String, Number, Proxy, parseInt, parseFloat, isNaN, isFinite, Infinity, RegExp, Intl, setTimeout: () => 0, clearTimeout() {}, setInterval: () => 0, innerWidth: 1920, innerHeight: 1080, getComputedStyle: () => ({ getPropertyValue: () => '' }), performance, requestAnimationFrame: () => 0, Blob: function () {}, URL: { createObjectURL: () => '' }, FileReader: function () {}, Image: function () { return el('img'); },
    localStorage: { getItem: k => k in store ? store[k] : null, setItem: (k, v) => { store[k] = String(v); }, removeItem: k => { delete store[k]; } }, addEventListener: (t, f) => { (L[t] = L[t] || []).push(f); }, matchMedia: () => ({ matches: false, addEventListener() {} }) };
  ctx.window = ctx; ctx.globalThis = ctx; vm.createContext(ctx);
  const files = [...fs.readFileSync(path.join(SRC, 'index.html'), 'utf8').matchAll(/<script src="([^"]+)"/g)].map(m => m[1]);
  new vm.Script(files.map(f => fs.readFileSync(path.join(SRC, f), 'utf8')).join('\n;\n') + '\n;globalThis.__x = s => eval(s);', { filename: 'prototype.js' }).runInContext(ctx);
  const x = ctx.__x; x.key = (k, o = {}) => { const e = Object.assign({ key: k, preventDefault() {}, stopImmediatePropagation() {}, target: { closest: () => null }, type: 'keydown', metaKey: false, ctrlKey: false, altKey: false, shiftKey: false }, o); for (const f of L.keydown || []) f(e); };
  return x;
}
module.exports = { load };
