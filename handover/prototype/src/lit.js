/* Baked light (A32). Blender renders the soft light of the chrome (bake/bake.py; every layer is listed in lit.json);
   this file only places it. Under the windows: their contact shadow on the picture and the active window's glow.
   Over them: occlusion inside each frame, glints on the rim, a clear coat on the title bars, one light in the room on the glass.
   Every layer is a grey mask tinted in CSS, so colours, the glow level and the night look stay live.
   F9 cycles baked, baked strong and the drawn look, to compare. */
let LIT = 1;                                   /* 0 drawn, 1 baked, 2 baked strong */
const LITEL = {};
$('#lit-u').insertAdjacentHTML('afterbegin', '<i class="l-pic"></i>');
function litEl(key, under, cls) {
  let e = LITEL[key];
  if (!e) { e = document.createElement('i'); (under ? $('#lit-u') : $('#lit-o')).appendChild(e); LITEL[key] = e; }
  if (e.className != cls) e.className = cls;
  return e;
}
/* position on the stage: offsets add up through positioned parents, each parent's border included */
function stagePos(el) {
  let x = 0, y = 0;
  for (let e = el; e && e.id != 'stage'; e = e.offsetParent) { x += e.offsetLeft; y += e.offsetTop; const p = e.offsetParent; if (p && p.id != 'stage') { x += p.clientLeft; y += p.clientTop; } }
  return [x, y];
}
function litPut(e, x, y, w, h) {
  const s = e.style;
  if (!(w > 0 && h > 0)) { s.display = 'none'; return; }
  s.display = ''; s.left = x + 'px'; s.top = y + 'px'; s.width = w + 'px'; s.height = h + 'px';
}
function syncLit() {
  $('#stage').classList.toggle('lit', !!LIT); $('#stage').classList.toggle('lit2', LIT == 2);
  if (!LIT && LOOK != 'mission') return;
  const W = [];
  const LV = { 'w-clock': 1, 'w-next': 1, 'w-marks': 2, 'w-cmd': 2, 'w-load': 2, 'w-tasks': 2, 'w-notes': 3, past: 2, today: 1, tom: 2, days: 2, weeks: 3 };      /* the console's hierarchy */
  document.querySelectorAll('#hud > .win, #side > .win').forEach(w => { const tb = w.querySelector(':scope > .tb'); W.push({ el: w, tb, t: tb ? 20 : 0, zone: w.closest('#side') ? 'zr' : 'zh', lv: LV[w.id] || 2, key: w.id }); });
  const wts = document.querySelectorAll('#rows > .wt');
  document.querySelectorAll('#rows > .wfr').forEach((f, i) => W.push({ el: f, tb: wts[i], t: 16, zone: 'zr', lv: LV[WINS[i]] || 2, key: WINS[i] }));
  W.forEach((w, i) => {
    const [x, y] = stagePos(w.el), bw = w.el.offsetWidth, bh = w.el.offsetHeight, on = bw > 8 && bh > 8, act = w.el.classList.contains('act');
    const put = (k, under, cls, X, Y, Wd, Ht) => { const e = litEl(k + i, under, cls + ' ' + w.zone); litPut(e, X, Y, on ? Wd : 0, Ht); return e; };
    /* frame box = border box grown by the sprite's 1-px outset; the masks' slice sizes are in lit.json */
    put('sh', 1, 'l-sh', x - 29, y - 29, bw + 58, bh + 58);
    put('bl', 1, 'l-bl', x - 49, y - 49, act ? bw + 98 : 0, bh + 98);
    const pn = put('pn', 1, 'l-pn t' + w.t, x - 3, y - 3, bw + 6, bh + 6); pn.style.backgroundPosition = `${-(x - 3)}px ${-(y - 3)}px, ${-(x - 3)}px ${-(y - 3)}px`;
    put('ps', 1, 'l-ps t' + w.t, x - 3, y - 3, bw + 6, bh + 6);
    put('pl', 1, 'l-pl t' + w.t, x - 3, y - 3, bw + 6, bh + 6);
    put('sp', 1, 'l-sp t' + w.t + ' lv' + w.lv + (w.key == 'w-clock' ? ' amb' : ''), x - 3, y - 3, bw + 6, bh + 6);      /* the screen's light on its cut edge */
    put('ao', 0, 'l-ao t' + w.t, x + 3, y + 3, bw - 6, bh - 6);
    put('rim', 0, 'l-rim', x - 11, y - 11, bw + 22, bh + 22);
    put('ng', 0, 'l-ng' + (act ? ' act' : ''), x - 29, y - 29, bw + 58, bh + 58);
    if (w.t && w.tb) {
      const [tx, ty] = stagePos(w.tb), x0 = Math.max(tx, x + 3), x1 = Math.min(tx + w.tb.offsetWidth, x + bw - 3);
      put('gl', 0, 'l-gl t' + w.t + (act ? ' act' : ''), x0, ty, x1 - x0, w.tb.offsetHeight);
    }
    const by = y + 3 + w.t, sn = put('sn', 0, 'l-sn', x + 3, by, bw - 6, bh - 6 - w.t);
    sn.style.webkitMaskPosition = `${-(x + 3)}px ${-by}px`;
    put('cr', 0, 'l-cr', x + 3, by, bw - 6, bh - 6 - w.t);
    put('rc', 0, 'l-rc t' + w.t, x + 3, by, bw - 6, bh - 6 - w.t);
    put('vg', 0, 'l-vg', x + 3, by, bw - 6, bh - 6 - w.t);                                       /* backlight falloff in the corners */
    const rf = put('rf', 0, 'l-rf', x + 3, by, bw - 6, bh - 6 - w.t); rf.style.webkitMaskPosition = `${-(x + 3)}px ${-by}px`;   /* the room in the cover glass */
    put('bk', 0, 'l-bk lv' + w.lv, x + 3, by, bw - 6, bh - 6 - w.t);                            /* the backlight of a primary screen */
  });
}
function toggleLit() {
  if (LOOK == 'mission') { LIT = 1; flash = 'Mission\u2019s light is part of its build: one ceiling light, and the instruments\u2019 own glow'; canUndo = false; return refresh(); }
  LIT = (LIT + 1) % 3; flash = ['Drawn look \u00b7 F9 for baked light', 'Baked light \u00b7 F9 for stronger', 'Baked light, strong \u00b7 F9 for the drawn look'][LIT]; canUndo = false; refresh(); }
