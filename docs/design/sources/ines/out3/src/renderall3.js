// node renderall3.js [skins] : rest and popup, on the photo and on the stand-in (1920x1080, device scale 1)
const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  for (const s of (process.argv[2] || 'bevel,candy,carbon').split(',')) {
    for (const [q, suffix] of [['', 'rest'], ['&hover=1', 'popup'], ['&bg=standin', 'standin-rest'], ['&bg=standin&hover=1', 'standin-popup']]) {
      await page.goto('file://' + path.resolve('skin3.html') + `?skin=${s}${q}`);
      await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
      await page.waitForTimeout(150);
      await page.screenshot({ path: `../${s}-${suffix}.png` });
      console.log('wrote', `${s}-${suffix}.png`);
    }
  }
  await browser.close();
})();
