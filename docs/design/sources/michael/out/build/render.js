// Renders the concept mockups to PNG at exactly 1920x1080, device scale factor 1.
// Usage: node render.js   (from any directory)
const path = require('path');
const { chromium } = require('playwright');

const OUT = path.resolve(__dirname, '..');
const jobs = [
  ['concept-a.html', '', 'concept-a.png'],
  ['concept-a.html', '?idle', 'concept-a-idle.png'],
  ['concept-b.html', '', 'concept-b.png'],
  ['concept-b.html', '?idle', 'concept-b-idle.png'],
];

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  page.on('console', (m) => console.log('  [page]', m.type(), m.text()));
  page.on('pageerror', (e) => console.log('  [page error]', e.message));
  for (const [html, query, png] of jobs) {
    const url = 'file://' + path.join(OUT, html) + query;
    await page.goto(url);
    await page.waitForSelector('body[data-ready="1"]', { timeout: 15000 });
    await page.evaluate(() => Promise.all([...document.images].map((i) => (i.complete ? 0 : new Promise((r) => { i.onload = r; i.onerror = r; })))));
    await page.waitForTimeout(150);
    await page.screenshot({ path: path.join(OUT, png), clip: { x: 0, y: 0, width: 1920, height: 1080 } });
    console.log('wrote', png);
  }
  await browser.close();
})();
