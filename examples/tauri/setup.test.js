import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

test('Rumia previews host installation in a fresh Tauri project without writing its manifest', t => {
  const root = mkdtempSync(join(tmpdir(), 'rumia-setup-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const host = join(root, 'src-tauri');
  mkdirSync(join(host, 'src'), { recursive: true });
  writeFileSync(join(host, 'tauri.conf.json'), '{}');
  writeFileSync(join(host, 'src/lib.rs'), '');
  const manifest = '[package]\nname="rumia-test-host"\nversion="0.1.0"\nedition="2024"\n';
  writeFileSync(join(host, 'Cargo.toml'), manifest);
  const cli = fileURLToPath(new URL('node_modules/@1eedaegon/rumia/bindings/tauri/cli.js', import.meta.url));
  const assetArgs = ['RouteTransit', 'RouteHandoff'].flatMap(name => [
    '--asset', fileURLToPath(new URL(`../mobile/ios/Courier.xcassets/${name}.imageset/${name}.svg`, import.meta.url)),
  ]);
  const invalid = spawnSync(process.execPath, [cli, 'setup', '--dry-run', '--asset', 'missing.svg'], { cwd: root, encoding: 'utf8' });
  assert.notEqual(invalid.status, 0);
  assert.match(invalid.stderr, /missing.svg/);
  const run = spawnSync(process.execPath, [cli, 'setup', '--dry-run', ...assetArgs], { cwd: root, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, /would add/i);
  assert.equal(readFileSync(join(host, 'Cargo.toml'), 'utf8'), manifest);
  // The adapter's own flag for a Mac, which keeps setup from running `tauri ios init`.
  const skipped = spawnSync(process.execPath, [cli, 'setup', '--dry-run', '--no-ios-init'], { cwd: root, encoding: 'utf8' });
  assert.equal(skipped.status, 0, skipped.stderr);
  const help = spawnSync(process.execPath, [cli, '--help'], { encoding: 'utf8' });
  assert.match(help.stdout, /--no-ios-init/);
});

test('Rumia moves the adapter of a host that an earlier version set up', async t => {
  const root = mkdtempSync(join(tmpdir(), 'rumia-setup-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const host = join(root, 'src-tauri');
  mkdirSync(join(host, 'src'), { recursive: true });
  writeFileSync(join(host, 'tauri.conf.json'), '{}');
  writeFileSync(join(host, 'src/lib.rs'), '');
  const cli = fileURLToPath(new URL('node_modules/@1eedaegon/rumia/bindings/tauri/cli.js', import.meta.url));
  const { version } = await import('tauri-plugin-live-activity/setup');
  const hostWith = requirement => '[package]\nname="rumia-test-host"\nversion="0.1.0"\nedition="2024"\n'
    + `[dependencies]\ntauri-plugin-live-activity = ${requirement}\n`;
  // The pin that setup wrote for an earlier package: the crate goes with the package, or a call of the new
  // package finds no command in the old crate.
  const earlier = hostWith('"=1.2.0"');
  writeFileSync(join(host, 'Cargo.toml'), earlier);
  const run = spawnSync(process.execPath, [cli, 'setup', '--dry-run'], { cwd: root, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, new RegExp(`would move the native adapter tauri-plugin-live-activity from 1\\.2\\.0 to ${version.replaceAll('.', '\\.')}`));
  assert.equal(readFileSync(join(host, 'Cargo.toml'), 'utf8'), earlier);
  // With features of the application's own, it is still setup's pin.
  writeFileSync(join(host, 'Cargo.toml'), hostWith('{ version = "=1.2.1", features = [] }'));
  const featured = spawnSync(process.execPath, [cli, 'setup', '--dry-run'], { cwd: root, encoding: 'utf8' });
  assert.match(featured.stdout, /would move the native adapter tauri-plugin-live-activity from 1\.2\.1 to /);
});

test('Rumia sets a host up with an adapter that launches on iOS 16 and 17', async () => {
  // The adapter's crate is pinned at the version of its package. Up to 1.2.0 that crate could resolve to an engine
  // whose application, built with Xcode 26, did not launch on iOS 16 and 17 and whose widget drew nothing on iOS 17.
  const { version } = await import('tauri-plugin-live-activity/setup');
  const [major, minor, patch] = version.split('.').map(Number);
  assert.ok(major > 1 || (major === 1 && (minor > 2 || (minor === 2 && patch >= 1))), version);
});

test('Rumia sets a host up with an adapter that reads JSON past its advisories', async () => {
  // The adapter's crate reads the JSON a page sends. Up to 1.3.0 it asked for any serde_json 1, so a host could
  // resolve below 1.0.157 (RUSTSEC-2026-0649, -0650, -0659). 1.3.1 asks for 1.0.157.
  const { version } = await import('tauri-plugin-live-activity/setup');
  const [major, minor, patch] = version.split('.').map(Number);
  assert.ok(major > 1 || (major === 1 && (minor > 3 || (minor === 3 && patch >= 1))), version);
});

test('Rumia sets a host up with an adapter that reports a replace by push', async () => {
  // From 1.4.0 the adapter's device reports a push that replaces a layout as `replace` where it has `pushReplace`,
  // and its Android side posts a service's notification again when Android dropped the post after a burst.
  const { version } = await import('tauri-plugin-live-activity/setup');
  const [major, minor] = version.split('.').map(Number);
  assert.ok(major > 1 || (major === 1 && minor >= 4), version);
});

test('Rumia sets a host up with an adapter that a host on API 36 builds with', async () => {
  // Up to 1.4.0 the adapter's Android library asked a host to compile against API 37, which the Android Gradle
  // plugin 9 wrote into it by default: a host on API 36 stopped at the check of the library's metadata. 1.4.1 asks
  // for 36, and lets R8 in such a host leave the API 37 classes that the library names behind version checks.
  const { version } = await import('tauri-plugin-live-activity/setup');
  const [major, minor, patch] = version.split('.').map(Number);
  assert.ok(major > 1 || (major === 1 && (minor > 4 || (minor === 4 && patch >= 1))), version);
});

test('Rumia sets a host up with an adapter whose setup writes a widget that compiles', async () => {
  // Up to 1.4.1 the adapter's setup wrote a LiveActivityCustomViews.swift whose views were an empty `[ ]`, which Swift
  // refuses for a dictionary: a new application's iOS build failed right after setup. 1.4.2 writes `[:]`, and replaces
  // the earlier file where nobody changed it.
  const { version } = await import('tauri-plugin-live-activity/setup');
  const [major, minor, patch] = version.split('.').map(Number);
  assert.ok(major > 1 || (major === 1 && (minor > 4 || (minor === 4 && patch >= 2))), version);
});
