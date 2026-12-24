// node exportwxmore.js : the 20 extra skies to assets/bevel/wx38-more.png and wx26-more.png, and their order in manifest.json
const { chromium } = require('playwright');
const path = require('path');
const fs = require('fs');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1200, height: 200 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  await page.goto('file://' + path.resolve('wxmore.html'));
  await page.waitForFunction(() => document.body.dataset.ready === '1');
  const order = await page.evaluate(() => window.ORDER);
  const dir = path.resolve('../assets/bevel');
  await (await page.$('#r38')).screenshot({ path: path.join(dir, 'wx38-more.png'), omitBackground: true });
  await (await page.$('#r26')).screenshot({ path: path.join(dir, 'wx26-more.png'), omitBackground: true });
  const mf = path.join(dir, 'manifest.json');
  const m = JSON.parse(fs.readFileSync(mf, 'utf8'));
  const first = ['01d', '01n', '02d', '02n', '03d', '04', '46', '03n'];
  m.parts = m.parts.filter(p => !p.name.endsWith('-more'));
  m.parts.forEach(p => { if (p.name === 'wx38' || p.name === 'wx26') p.order = first; });
  for (const sz of [38, 26]) m.parts.push({ name: `wx${sz}-more`, w: sz * order.length, h: sz, kind: 'sprite', insets: null, grid: [sz, sz], order,
    note: `the other 20 yr symbols at ${sz} px, one row, in the order listed (light: white cloud, short marks; normal: longer marks; heavy: dark cloud, thick marks)` });
  m.order = { wx38: first, wx26: first, 'wx38-more': order, 'wx26-more': order };
  fs.writeFileSync(mf, JSON.stringify(m, null, 1));
  console.log('wrote wx38-more.png, wx26-more.png;', order.length, 'codes:', order.join(' '));
  await browser.close();
})();
