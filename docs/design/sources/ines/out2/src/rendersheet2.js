const { chromium } = require('playwright');
const path = require('path');
const NAMES = { A: 'varA-gumdrop', B: 'varB-bevel', C: 'varC-bubble' };
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1300 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  for (const v of ['A', 'B', 'C']) {
    await page.goto('file://' + path.resolve('sheet2.html') + '?v=' + v);
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
    await page.waitForTimeout(400);
    await page.screenshot({ path: `../${NAMES[v]}-detail.png` });
    console.log('wrote', `${NAMES[v]}-detail.png`);
  }
  await browser.close();
})();
