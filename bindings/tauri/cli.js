#!/usr/bin/env node
import { existsSync, realpathSync } from 'node:fs';
import { resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { parseArgs } from 'node:util';
// The adapter's setup entry: its command, its version for the crate, and its check of the widget's files.
import { main, version, widgetFileError } from 'tauri-plugin-live-activity/setup';

const adapter = 'tauri-plugin-live-activity';
const usage = 'Usage: rumia setup [--dry-run] [--no-ios-init] [--asset <file>]... (from a Tauri mobile app root)';

function cargo(args, capture = false) {
  const result = spawnSync('cargo', args, { encoding: 'utf8', stdio: capture ? 'pipe' : 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(result.stderr?.trim() || 'Cargo could not configure the native host.');
  return result.stdout;
}

async function setup(args) {
  if (args.length === 1 && ['--help', '-h'].includes(args[0])) {
    process.stdout.write(usage + '\n');
    return;
  }
  if (args[0] !== 'setup') throw new Error(usage);
  const { values } = parseArgs({ args: args.slice(1), options: {
    'dry-run': { type: 'boolean' }, 'no-ios-init': { type: 'boolean' },
    asset: { type: 'string', multiple: true, default: [] },
  } });
  // Before anything changes: a file the adapter would refuse stops the setup here, with the adapter's message.
  if (values.asset.length) {
    const refused = widgetFileError(process.cwd(), { assets: values.asset });
    if (refused) throw new Error(refused);
  }
  const manifest = resolve('src-tauri/Cargo.toml');
  if (!existsSync(manifest) || !existsSync('src-tauri/tauri.conf.json')) throw new Error(usage);
  const metadata = JSON.parse(cargo(['metadata', '--no-deps', '--format-version', '1', '--manifest-path', manifest], true));
  const host = metadata.packages.find(pkg => realpathSync(pkg.manifest_path) === realpathSync(manifest));
  if (!host) throw new Error('Cargo could not find the Tauri host package.');
  const dependency = host.dependencies.find(dep => dep.name === adapter && dep.kind === null && !dep.target);
  if (!dependency) {
    if (values['dry-run']) {
      process.stdout.write(`Rumia would add the native adapter ${adapter} ${version} and configure the generated project.\n`);
      return;
    }
    cargo(['add', adapter + '@=' + version, '--manifest-path', manifest]);
  }
  const options = values.asset.flatMap(file => ['--asset', file]);
  if (values['dry-run']) options.push('--dry-run');
  if (values['no-ios-init']) options.push('--no-ios-init');
  process.exitCode = main(['setup', ...options]);
  if (!process.exitCode && dependency?.rename) {
    const crate = (dependency?.rename || adapter).replaceAll('-', '_');
    process.stdout.write(`Register .plugin(${crate}::init()) on the existing Tauri builder.\n`);
  }
}

try {
  await setup(process.argv.slice(2));
} catch (error) {
  process.stderr.write(`Rumia: ${error.message}\n`);
  process.exitCode = 1;
}
