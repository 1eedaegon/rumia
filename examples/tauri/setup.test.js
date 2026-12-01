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
