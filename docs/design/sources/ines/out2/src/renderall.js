// node renderall.js : every screen of round 2 (1920x1080, device scale 1)
const { chromium } = require('playwright');
const path = require('path');
const NAMES = { A: 'varA-gumdrop', B: 'varB-bevel', C: 'varC-bubble' };
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  for (const v of (process.argv[2] || 'ABC').split('')) {
    for (const [q, suffix] of [['', 'rest'], ['&hover=1', 'popup'], ['&bg=standin', 'standin'], ['&bg=standin&hover=1', 'standin-popup']]) {
      await page.goto('file://' + path.resolve('win.html') + `?v=${v}${q}`);
      await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
      await page.waitForTimeout(200);
      await page.screenshot({ path: `../${NAMES[v]}-${suffix}.png` });
      console.log('wrote', `${NAMES[v]}-${suffix}.png`);
    }
  }
  await browser.close();
})();
