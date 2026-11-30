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
  const shades = new Set();
  for (let y = Math.ceil(height * 0.49); y < height * 0.68; y++) {
    for (let x = Math.ceil(width * 0.55); x < width * 0.83; x++) {
      const i = (y * width + x) * 4;
      assert.ok(Math.max(...data.subarray(i, i + 3)) - Math.min(...data.subarray(i, i + 3)) <= 1);
      shades.add(data[i]);
    }
  }
  assert.ok(Math.max(...shades) - Math.min(...shades) >= 70, 'parcel face retains its dither pattern');
}

async function checkGuides(page, width) {
  await page.keyboard.press('Tab');
  assert.equal(await page.locator(':focus').getAttribute('href'), '#main');
  const header = page.getByRole('navigation', { name: 'Main navigation' });
  await header.getByRole('link', { name: 'Features', exact: true }).click();
  assert.equal(await header.getByRole('link', { name: 'Features' }).getAttribute('aria-current'), 'page');
  await page.locator('article').getByRole('link', { name: 'Appearance' }).click();
  assert.equal(new URL(page.url()).hash, '#styles');
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
  await page.goto(url);
  await page.getByRole('link', { name: 'Get started', exact: true }).click();
  const contents = page.getByRole('navigation', { name: 'Documentation' });
  const frameworks = header.getByRole('group', { name: 'Framework' });
  const selected = () => frameworks.locator('[aria-current="page"]').innerText();
  assert.equal(await selected(), 'Tauri');
  assert.match(await page.locator('article').innerText(), /npm install github:1eedaegon\/rumia/);
  await frameworks.getByRole('link', { name: 'Dioxus' }).click();
  assert.match(await page.locator('article').innerText(), /cargo add/);
  await contents.getByRole('link', { name: 'First activity' }).click();
  assert.match(await page.locator('article').innerText(), /use_progress_activity/);
  await header.getByRole('link', { name: 'Components' }).click();
  await page.locator('article').getByRole('link', { name: 'Text', exact: true }).click();
  assert.match(await page.locator('article pre').innerText(), /text\(Bound::key/);
  await page.reload();
  assert.equal(await selected(), 'Dioxus');
  await frameworks.getByRole('link', { name: 'Tauri' }).focus();
  await page.keyboard.press('Enter');
  assert.equal(await page.locator('h1').innerText(), 'Text');
  assert.match(await page.locator('article pre').innerText(), /<Text bind=/);
  assert.equal(await selected(), 'Tauri');
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
  await page.goBack();
  assert.equal(await selected(), 'Dioxus');
  await page.goto(url);
}

async function checkDeliveryPreview(page, width) {
  const preview = page.getByRole('region', { name: 'Delivery preview' });
  const button = preview.getByRole('button');
  const stage = preview.locator('[aria-current="step"]');
  for (const [step, action, command] of [
    ['On the way', 'Mark delivered', 'startCard()'],
    ['Delivered', 'End activity', 'deliverCard()'],
    ['Dismissed', 'Replay delivery', 'dismissCard()'],
  ]) {
    assert.equal(await stage.innerText(), step);
    assert.equal(await button.innerText(), action);
    assert.ok(await preview.getByText(command, { exact: true }).isVisible());
    const meter = preview.getByRole('progressbar');
    if (step === 'Dismissed') {
      assert.equal(await meter.count(), 0);
      assert.ok(await preview.getByText('Activity ended', { exact: true }).isVisible());
      assert.ok(!(await preview.locator('.courier-card').isVisible()));
      assert.ok(!(await preview.locator('.compact-island').isVisible()));
    } else {
      const delivered = step === 'Delivered';
      assert.equal(await meter.getAttribute('value'), delivered ? '100' : '60');
      assert.equal(await preview.locator('.courier-time').innerText(), delivered ? '14:29' : '14:32');
      assert.equal(await preview.locator('.courier-detail').innerText(), delivered ? 'Left at reception' : 'Seongsu → Yeonnam');
      assert.equal(await preview.locator('.compact-value').innerText(), delivered ? '✓' : '12m');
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
      assert.match(await result.locator('pre').innerText(), /deliverCard/);
      assert.ok(await result.getByRole('img', { name: /^Arrives 14:32/ }).isVisible());
      const figures = result.locator('figure img');
      assert.equal(await figures.count(), 2);
      for (const img of await figures.all()) {
        assert.ok(await img.evaluate(el => el.complete && el.naturalWidth > 0));
      }
      await result.screenshot({ path: resolve(artifacts, `output-${width}.png`) });
    } finally { await page.close(); }
  });
}
