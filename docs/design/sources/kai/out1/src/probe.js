// node probe.js "query" out.json : the mockup's geometry (glass pieces, came, lettering) after it is built
const { chromium } = require('playwright');
const path = require('path'), fs = require('fs');
(async () => {
  const [, , q, out] = process.argv;
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  await page.goto('file://' + path.resolve(__dirname, 'leadlight.html') + '?' + q);
  await page.waitForFunction(() => document.body.dataset.ready === '1');
  const data = await page.evaluate(() => {
    const r = (e) => { const b = e.getBoundingClientRect(); return [b.left, b.top, b.width, b.height].map(v => Math.round(v * 10) / 10); };
    const glass = [...GL.children].map(e => ({ k: e.dataset.k, rgb: e.dataset.rgb, a: e.dataset.a, core: e.dataset.core, r: r(e) }));
    const ink = [...INKL.children].filter(e => e.textContent.trim()).map(e => ({ t: e.textContent.slice(0, 60), r: r(e), font: e.style.font, color: e.style.color, ls: e.style.letterSpacing }));
    return { glass, ink, came: cames, joints };
  });
  fs.writeFileSync(out, JSON.stringify(data));
  console.log('glass', data.glass.length, 'ink', data.ink.length, 'came', data.came.length, 'joints', data.joints.length);
  await browser.close();
})();
