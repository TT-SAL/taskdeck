const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  const jobs = (process.argv[2] || '1,2,3,4').split(',').map(v => [`?v=${v}`, `v${v}-rest`]);
  if (process.argv[3]) jobs.push([`?v=${process.argv[3]}&hover=1`, `v${process.argv[3]}-popup`]);
  for (const [q, out] of jobs) {
    await page.goto('file://' + path.resolve('v.html') + q);
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
    await page.waitForTimeout(150);
    await page.screenshot({ path: `../${out}.png` });
    console.log('wrote', `${out}.png`);
  }
  await browser.close();
})();
