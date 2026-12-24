// node render.js "name|query" ... -> ../<name>.png (1920x1080, deviceScaleFactor 1)
const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: +(process.env.DPR || 1) });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  for (const a of process.argv.slice(2)) {
    const [name, q, clip] = a.split('|');
    await page.goto('file://' + path.resolve(__dirname, 'cal.html') + '?' + q);
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
    await page.waitForTimeout(300);
    const opt = { path: path.resolve(__dirname, '..', name + '.png') };
    if (clip) { const [x, y, w, h] = clip.split(',').map(Number); opt.clip = { x, y, width: w, height: h }; }
    await page.screenshot(opt);
    console.log('wrote', name);
  }
  await browser.close();
})();
