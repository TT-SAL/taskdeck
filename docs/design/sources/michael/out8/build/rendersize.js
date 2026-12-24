const { chromium } = require('playwright'); const path = require('path');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: +process.argv[4], height: +process.argv[5] }, deviceScaleFactor: 1 });
  await p.goto('file://' + path.resolve(process.argv[2])); await p.waitForFunction(() => document.body.dataset.ready === '1'); await p.waitForTimeout(200);
  await p.screenshot({ path: process.argv[3] }); console.log('wrote', process.argv[3]); await b.close(); })();
