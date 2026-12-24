// node export.js : every SVG part of parts.js to ../assets/<name>.png at 1:1 with alpha, and their records to parts.json
const { chromium } = require('playwright');
const path = require('path'), fs = require('fs');
const { PARTS } = require('./parts.js');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1200, height: 400 }, deviceScaleFactor: 1 });
  await page.goto('file://' + path.resolve(__dirname, 'parts.html'));
  await page.waitForFunction(() => document.body.dataset.ready === '1');
  for (const p of PARTS) {
    await page.evaluate((n) => { for (const d of document.querySelectorAll('.p')) d.style.display = d.id === n ? 'block' : 'none'; }, p.name);
    await page.setViewportSize({ width: Math.max(p.w, 16), height: Math.max(p.h, 16) });
    await page.screenshot({ path: path.resolve(__dirname, '..', 'assets', p.name + '.png'), clip: { x: 0, y: 0, width: p.w, height: p.h }, omitBackground: true });
  }
  fs.writeFileSync(path.resolve(__dirname, 'parts.json'), JSON.stringify(PARTS.map(({ svg, ...r }) => r), null, 1));
  console.log('exported', PARTS.length, 'parts');
  await browser.close();
})();
