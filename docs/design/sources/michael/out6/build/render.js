// node render.js page.html out.png  (1920x1080, deviceScaleFactor 1)
const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  const pairs = process.argv.slice(2);
  for (let i = 0; i < pairs.length; i += 2) {
    await page.goto('file://' + path.resolve(pairs[i]));
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 15000 });
    await page.waitForTimeout(150);
    await page.screenshot({ path: pairs[i + 1] });
    console.log('wrote', pairs[i + 1]);
  }
  await browser.close();
})();
