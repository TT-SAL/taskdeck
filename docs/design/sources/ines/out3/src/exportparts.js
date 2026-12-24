// node exportparts.js : every skin part to assets/<skin>/<name>.png, and a manifest.json per skin
const { chromium } = require('playwright');
const path = require('path');
const fs = require('fs');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1200, height: 1200 }, deviceScaleFactor: 1 });
  page.on('pageerror', e => console.log('pageerror:', e.message));
  for (const skin of ['bevel', 'candy', 'carbon']) {
    await page.goto('file://' + path.resolve('parts.html') + '?skin=' + skin);
    await page.waitForFunction(() => document.body.dataset.ready === '1', null, { timeout: 20000 });
    const parts = await page.evaluate((s) => PARTS[s].map(p => ({ name: p.name, w: p.w, h: p.h, kind: p.kind, insets: p.insets || null, grid: p.grid || null, note: p.note })), skin);
    const dir = path.resolve('../assets', skin);
    fs.mkdirSync(dir, { recursive: true });
    for (const p of parts) {
      const box = await page.$(`[data-part="${p.name}"]`);
      await box.screenshot({ path: path.join(dir, `${p.name}.png`), omitBackground: true });
    }
    fs.writeFileSync(path.join(dir, 'manifest.json'), JSON.stringify({ skin, insets_order: 'top, right, bottom, left (px)', parts }, null, 1));
    console.log(skin, parts.length, 'parts');
  }
  await browser.close();
})();
