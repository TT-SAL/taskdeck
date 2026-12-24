// node render.js [name|query|dir ...]  → ../<name>.png at 1920x1080, deviceScaleFactor 1
const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const jobs = process.argv.slice(2).map(a => a.split('|'));
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  page.on('console', m => console.log('console:', m.text()));
  for (const [name, q, dir] of jobs) {
    await page.goto('file://' + path.resolve(__dirname, 'leadlight.html') + '?' + (q || ''));
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
    await page.waitForTimeout(250);
    const out = path.resolve(__dirname, dir || '..', name + '.png');
    await page.screenshot({ path: out });
    console.log('wrote', out);
  }
  await browser.close();
})();
