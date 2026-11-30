import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright-core';
import { PNG } from 'pngjs';

const repo = fileURLToPath(new URL('../../', import.meta.url));
const url = process.env.SITE_URL || pathToFileURL(resolve(repo, 'target/pages/index.html')).href;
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
  await page.getByRole('link', { name: 'Get started', exact: true }).click();
  const contents = page.getByRole('navigation', { name: 'Documentation' });
  for (const [name, sample] of [
    ['Installation', /npm install github:1eedaegon\/rumia/],
    ['First activity', /parcel.start/],
    ['Dioxus', /use_progress_activity/],
    ['Tauri', /progressActivity/],
    ['Custom layouts', /use_layout_activity/],
    ['API reference', /revision/],
  ]) {
    await contents.getByRole('link', { name, exact: true }).click();
    assert.match(await page.locator('article').innerText(), sample);
    assert.equal(await page.locator('h1').count(), 1);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
    assert.equal(await contents.getByRole('link', {name, exact: true}).getAttribute('aria-current'), 'page');
    if (name === 'Dioxus') await page.screenshot({ path: resolve(artifacts, `usage-${width}.png`) });
  }
  await page.goto(url);
}

async function checkDeliveryPreview(page, width) {
  const preview = page.getByRole('region', { name: 'Delivery preview' });
  const button = preview.getByRole('button');
  const stage = preview.locator('[aria-current="step"]');
  for (const [step, action, command] of [
    ['On the way', 'Mark delivered', "parcel.start('On the way', 0.2)"],
    ['Delivered', 'End activity', "parcel.update('Delivered', 1)"],
    ['Dismissed', 'Replay delivery', 'parcel.end()'],
  ]) {
    assert.equal(await stage.innerText(), step);
    assert.equal(await button.innerText(), action);
    assert.ok(await preview.getByText(command, { exact: true }).isVisible());
    const meter = preview.getByRole('progressbar');
    if (step === 'Dismissed') {
      assert.equal(await meter.count(), 0);
      assert.ok(await preview.getByText('Activity ended', { exact: true }).isVisible());
      assert.ok(!(await preview.locator('.parcel').isVisible()));
    } else {
      assert.equal(await meter.getAttribute('value'), step === 'Delivered' ? '100' : '20');
      assert.equal(await preview.locator('.delivery-check').isVisible(), step === 'Delivered');
    }
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
    await preview.screenshot({ path: resolve(artifacts, `parcel-${step.replaceAll(' ', '-')}-${width}.png`) });
    await button.focus();
    await page.keyboard.press('Enter');
  }
  assert.equal(await stage.innerText(), 'On the way');
}

for (const [width, height] of [[320,740], [390,844], [768,1024], [1440,900]]) {
  test(`${width}x${height} introduction, source examples and native output`, async () => {
    const page = await browser.newPage({ viewport: { width, height }, reducedMotion: 'reduce' });
    page.setDefaultTimeout(3500);
    try {
      await page.goto(url);
      await page.evaluate(() => document.fonts.ready);
      const art = page.locator('.hero .parcel');
      await art.waitFor();
      checkDither(await art.screenshot());
      const title = await page.locator('h1').boundingBox();
      const bounds = await art.boundingBox();
      assert.ok(width >= 760 ? title.x + title.width <= bounds.x + 2 : title.y + title.height <= bounds.y);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.screenshot({ path: resolve(artifacts, `hero-${width}x${height}.png`) });
      await checkGuides(page, width);
      await checkDeliveryPreview(page, width);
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
