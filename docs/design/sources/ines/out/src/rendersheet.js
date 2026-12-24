const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1290 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  for (const d of ['1', '2', '3']) {
    await page.goto('file://' + path.resolve('sheet.html') + '?dir=' + d);
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 15000 });
    await page.waitForTimeout(400);
    await page.screenshot({ path: `../dir${d}-detail.png` });
    console.log('wrote', `dir${d}-detail.png`);
  }
  await browser.close();
})();
