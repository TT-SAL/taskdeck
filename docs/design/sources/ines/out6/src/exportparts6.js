// node exportparts6.js : the new parts to ../assets/bevel-new/, and manifest-additions.json
const { chromium } = require('playwright');
const path = require('path');
const fs = require('fs');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1000, height: 600 }, deviceScaleFactor: 1 });
  await page.goto('file://' + path.resolve('parts6.html'));
  await page.waitForFunction(() => document.body.dataset.ready === '1');
  const parts = await page.evaluate(() => NEW.map(p => ({ name: p.name, w: p.w, h: p.h, kind: p.kind, insets: p.insets || null, grid: p.grid || null, note: p.note })));
  const dir = path.resolve('../assets/bevel-new'); fs.mkdirSync(dir, { recursive: true });
  for (const p of parts) await (await page.$(`[data-part="${p.name}"]`)).screenshot({ path: path.join(dir, `${p.name}.png`), omitBackground: true });
  fs.writeFileSync(path.join(dir, 'manifest-additions.json'), JSON.stringify({ skin: 'bevel', add_to: 'out3/assets/bevel/manifest.json → parts', insets_order: 'top, right, bottom, left (px)',
    slot_columns: ['sev0', 'sev1', 'sev2', 'sev3', 'sev4', 'event', 'team', 'club', 'holidays'], parts }, null, 1));
  // the working copy the mockups draw from: built parts + new parts
  for (const p of parts) fs.copyFileSync(path.join(dir, `${p.name}.png`), path.resolve('../assets/bevel', `${p.name}.png`));
  console.log(parts.length, 'new parts');
  await browser.close();
})();
