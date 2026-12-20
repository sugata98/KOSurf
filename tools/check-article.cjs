// SPDX-License-Identifier: GPL-3.0-or-later
// Run with Playwright and Chrome: node tools/check-article.cjs [local-article.html]
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const path = require('node:path');
const ui = path.resolve(__dirname, '../chromium/shell/ui');

async function check(page) {
  await page.route(/^https?:/, route => route.abort());
  await page.clock.install();
  if (process.argv[2]) {
    await page.goto(pathToFileURL(process.argv[2]).href);
  } else {
    await page.setContent(`<style>@keyframes move {to { transform: translateX(80px) }}</style>
      <article><h1>Sample</h1>
      <svg width="400" height="300"><rect width="40" height="40"
        style="animation:move 3s forwards"/></svg>
      <svg width="400" height="300"><circle r="10" cy="40">
        <animate attributeName="cx" values="50;300;50" dur="4s" repeatCount="indefinite"/>
      </circle></svg></article>`);
  }
  await page.addScriptTag({ path: path.join(ui, 'article.js') });
  const players = page.locator('[aria-label="Diagram motion"]');
  for (const width of [1264, 1680]) {
    await page.setViewportSize({ width, height: width === 1264 ? 1568 : 1152 });
    await page.evaluate(() => { kosurfArticle(true); kosurfArticle(true); });
    const n = await players.count();
    console.log(width, n, 'players');
    if (!process.argv[2]) assert.equal(n, 2);
    assert.ok(n > 0);
    const first = players.first();
    await first.locator('.play').evaluate(b => b.click());
    await page.clock.runFor(5650);
    assert.equal(await first.locator('.play').innerText(), 'Pause');
    await page.clock.runFor(800);
    assert.equal(await first.locator('span').innerText(), '1 / 8');
    await page.clock.runFor(5700);
    assert.equal(await first.locator('.play').innerText(), 'Replay');
    assert.equal(await first.locator('span').innerText(), '8 / 8');
    await page.evaluate(() => kosurfArticle(false));
    assert.equal(await players.count(), 0);
  }
}

(async () => {
  const browser = await chromium.launch({ channel: 'chrome' });
  try { await check(await browser.newPage()); }
  finally { await browser.close(); }
})();
