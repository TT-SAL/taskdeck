const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  page.on('console', m => console.log('console:', m.type(), m.text()));
  page.on('pageerror', e => console.log('pageerror:', e.message));
  page.on('requestfailed', r => console.log('reqfail:', r.url()));
  await page.goto('file://' + path.resolve(process.argv[2]));
  await page.waitForTimeout(2500);
  console.log('ready =', await page.evaluate(() => document.body.dataset.ready));
  if (process.argv[3]) await page.screenshot({ path: process.argv[3] });
  await browser.close();
})();
