// node zoom.js "query" x y w h scale out.png — render leadlight.html at deviceScaleFactor=scale and clip a region
const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const [, , q, x, y, w, h, s, out] = process.argv;
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: +s });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  await page.goto('file://' + path.resolve(__dirname, 'leadlight.html') + '?' + q);
  await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
  await page.waitForTimeout(250);
  await page.screenshot({ path: out, clip: { x: +x, y: +y, width: +w, height: +h } });
  console.log('wrote', out);
  await browser.close();
})();
