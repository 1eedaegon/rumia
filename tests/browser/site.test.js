import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright-core';
import { PNG } from 'pngjs';

const repo = fileURLToPath(new URL('../../', import.meta.url));
const url = process.env.SITE_URL || pathToFileURL(resolve(repo, 'site/index.html')).href;
const artifacts = process.env.CAPTURE_DIR || resolve(repo, 'target/design-review');
let browser;
before(async () => {
  await mkdir(artifacts, { recursive: true });
  browser = await chromium.launch({ executablePath: process.env.CHROME_BIN || undefined });
});
after(async () => browser?.close());

function checkDither(buffer) {
  const { data, width, height } = PNG.sync.read(buffer);
  let light = 0, dark = 0;
  for (let i = 0; i < data.length; i += 4) {
    assert.ok(Math.max(data[i], data[i + 1], data[i + 2]) - Math.min(data[i], data[i + 1], data[i + 2]) <= 1);
    if (data[i] > 180) light++;
    if (data[i] < 55) dark++;
  }
  assert.ok(light > width * height * 0.04 && dark > width * height * 0.4, 'art contains both ink and highlights');
}

async function checkGuides(page, width) {
  await page.keyboard.press('Tab');
  assert.equal(await page.locator(':focus').getAttribute('href'), '#main');
  for (const id of ['tauri','dioxus']) {
    await page.locator(`.hero a[href="#${id}"]`).click();
    assert.equal(new URL(page.url()).hash, '#'+id);
    assert.ok(await page.locator('#'+id).isVisible());
  }
  assert.equal(await page.getByRole('tab').count(), 0);
  assert.equal(await page.getByRole('radio').count(), 0);
  const tauri = page.locator('#tauri');
  const rust = page.locator('#dioxus');
  assert.match(await tauri.innerText(), /requestPermissions/);
  assert.match(await rust.innerText(), /use_live_activity/);
  for (const section of [tauri, rust]) {
    assert.ok(await section.locator('code[data-source]').count() > 0);
    const sample = section.locator('code[data-source]').first();
    assert.ok(await sample.isVisible());
  }
  const layout = page.locator('#tauri-layout');
  assert.match(await layout.innerText(), /<Progress bind="done"/);
  await layout.scrollIntoViewIfNeeded();
  await layout.locator('h3').evaluate(el => el.scrollIntoView({block: 'start'}));
  await page.screenshot({ path: resolve(artifacts, `usage-${width}.png`) });
}

for (const [width, height] of [[320,740], [390,844], [768,1024], [1440,900]]) {
  test(`${width}x${height} introduction, source examples and native output`, async () => {
    const page = await browser.newPage({ viewport: { width, height }, reducedMotion: 'reduce' });
    page.setDefaultTimeout(3500);
    try {
      await page.goto(url);
      await page.evaluate(() => document.fonts.ready);
      const art = page.getByTestId('signal-art');
      await art.waitFor();
      checkDither(await art.screenshot());
      const title = await page.locator('h1').boundingBox();
      const bounds = await art.boundingBox();
      assert.ok(width >= 760 ? title.x + title.width <= bounds.x + 2 : title.y + title.height <= bounds.y);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.screenshot({ path: resolve(artifacts, `hero-${width}x${height}.png`) });
      await checkGuides(page, width);
      const result = page.locator('#preview');
      const figures = result.locator('figure img');
      assert.equal(await figures.count(), 2);
      for (const img of await figures.all()) {
        assert.ok(await img.evaluate(el => el.complete && el.naturalWidth > 0));
      }
      await result.screenshot({ path: resolve(artifacts, `output-${width}.png`) });
    } finally { await page.close(); }
  });
}
