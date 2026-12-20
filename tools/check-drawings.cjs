// SPDX-License-Identifier: GPL-3.0-or-later
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const path = require('node:path');
const script = path.resolve(__dirname, '../chromium/shell/ui/article.js');

(async () => {
  const browser = await chromium.launch({channel: 'chrome'});
  try {
    const page = await browser.newPage({viewport:{width:1264,height:1568}});
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    await page.route('**/*', r => r.fulfill({contentType:'text/html',body:'<body><p>Test</p></body>'}));
    for (const url of ['https://accounts.google.com/example', 'https://example.org/login',
        'https://claude.ai/', 'https://claude.ai/chat/test']) {
      await page.goto(url);
      await page.evaluate(require('node:fs').readFileSync(script,'utf8'));
      assert.equal(await page.evaluate(() => kosurfArticle(true)), false);
    }
    await page.goto('https://claude.ai/public/artifacts/sample');
    await page.addScriptTag({path:script});
    assert.equal(await page.evaluate(() => kosurfArticle(true)),true);
    await page.evaluate(() => document.body.insertAdjacentHTML('beforeend','<div id="challenge-running"></div>'));
    await page.waitForFunction(() => !document.documentElement.hasAttribute('data-kosurf-article'));
    assert.equal(await page.evaluate(() => kosurfArticle(true)),false);
    await page.goto('https://example.org/story');
    await page.setContent(`<article><h1>Drawing</h1>
      <canvas id="moving" width="480" height="240"></canvas>
      <canvas id="still" width="400" height="200"></canvas>
      <figure id="late" style="height:100px">Delayed chart</figure>
      <script>
        const ctx = moving.getContext('2d');
        let x = 0;
        function draw() {
          ctx.clearRect(0,0,480,240);
          ctx.fillRect(x++ % 420, 50, 60, 60);
          requestAnimationFrame(draw);
        }
        draw();
        setTimeout(() => late.animate([{opacity:1},{opacity:0.2}],
            {duration:2000,iterations:Infinity}), 600);
      </script></article>`);
    await page.addScriptTag({path:script});
    await page.evaluate(() => kosurfArticle(true));
    const view = page.locator('canvas[data-kosurf-article~=preview]');
    await view.waitFor({timeout:10000});
    assert.equal(await view.count(),1);
    assert.equal(await page.locator('[aria-label="Diagram motion"]').count(),2);
    const snapshot = () => view.evaluate(el => el.toDataURL());
    const before = await snapshot();
    await page.getByText('Next',{exact:true}).first().click();
    assert.notEqual(await snapshot(),before);
    await page.setViewportSize({width:1680,height:1152});
    await page.waitForTimeout(200);
    assert.deepEqual(await view.boundingBox(), await page.locator('#moving').boundingBox());
    await page.evaluate(() => document.body.insertAdjacentHTML('beforeend','<input type=password>'));
    await view.waitFor({state:'detached',timeout:2000});
    assert.equal(await page.locator('[data-kosurf-article]').count(),0);
    assert.deepEqual(errors,[]);
    console.log('Authentication, canvas and delayed JS animation checks passed');
  } finally { await browser.close(); }
})();
