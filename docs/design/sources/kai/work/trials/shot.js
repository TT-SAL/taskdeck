// node shot.js page.html out.png [w h]  — 1920x1080, deviceScaleFactor 1
const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const [, , page_, out, w, h] = process.argv;
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: +(w || 1920), height: +(h || 1080) }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  page.on('console', m => { if (m.type() === 'error' || m.type() === 'warning' || m.type()==='log') console.log('console:', m.text()); });
  await page.goto(page_.startsWith('file:') ? page_ : 'file://' + path.resolve(page_));
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(300);
  await page.screenshot({ path: out });
  console.log('wrote', out);
  await browser.close();
})();
