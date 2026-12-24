const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1360 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  for (const s of ['bevel', 'candy', 'carbon']) {
    await page.goto('file://' + path.resolve('sheet3.html') + '?skin=' + s);
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
    await page.waitForTimeout(500);
    await page.screenshot({ path: `../${s}-detail.png` });
    console.log('wrote', `${s}-detail.png`);
  }
  await browser.close();
})();
