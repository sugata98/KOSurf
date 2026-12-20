// SPDX-License-Identifier: GPL-3.0-or-later
// Run with Playwright and Chrome: node tools/check-article.cjs /path/to/original.html
// The local migration article is supplied separately.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const path = require('node:path');
const ui = path.resolve(__dirname, '../chromium/shell/ui');

async function check(page) {
  await page.route(/^https?:/, route => route.abort());
  await page.goto(pathToFileURL(process.argv[2]).href);
  await page.addScriptTag({ path: path.join(ui, 'article.js') });
  const players = page.locator('[aria-label="Diagram motion"]');
  for (const width of [1264, 1680]) {
    await page.setViewportSize({ width, height: width === 1264 ? 1568 : 1152 });
    await page.evaluate(() => { kosurfArticle(true); kosurfArticle(true); });
    assert.equal(await players.count(), 5);
    assert.ok(await page.locator('.stage').evaluateAll(nodes =>
      nodes.every(node => node.offsetWidth >= 1000)));
    const first = players.first();
    await first.locator('.play').click();
    await first.getByText('4 / 4').waitFor({ timeout: 10000 });
    assert.equal(await first.locator('.play').innerText(), 'Replay');
    await page.locator('#ph1').click();
    assert.equal(await players.nth(2).locator('span').innerText(), '2 / 4');
    await players.nth(2).getByText('Next').click();
    assert.equal(await page.locator('#ph2').getAttribute('aria-pressed'), 'true');
    await page.evaluate(() => kosurfArticle(false));
    assert.equal(await players.count(), 0);
    assert.equal(await page.locator('#tokens animateMotion').count(), 10);
  }
}

(async () => {
  const browser = await chromium.launch({ channel: 'chrome' });
  try { await check(await browser.newPage()); }
  finally { await browser.close(); }
})();
