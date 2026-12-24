const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  for (const [q, out] of [['', 'rest-photo'], ['?hover=1', 'popup-photo'], ['?bg=standin', 'rest-standin'], ['?bg=standin&hover=1', 'popup-standin']]) {
    await page.goto('file://' + path.resolve('proof.html') + q);
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
    await page.waitForTimeout(150);
    await page.screenshot({ path: `../${out}.png` });
    console.log('wrote', `${out}.png`);
  }
  await browser.close();
})();
