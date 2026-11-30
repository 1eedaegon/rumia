#!/usr/bin/env node
import { existsSync, realpathSync } from 'node:fs';
import { resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';

const require = createRequire(import.meta.url);
const adapter = 'tauri-plugin-live-activity';
const config = require(adapter + '/package.json');
const usage = 'Usage: rumia setup [--dry-run] [--asset <file>]... (from a Tauri mobile app root)';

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
    'dry-run': { type: 'boolean' }, asset: { type: 'string', multiple: true, default: [] },
  } });
  const url = pathToFileURL(require.resolve(adapter + '/package.json'));
  if (values.asset.length) {
    const { widgetFiles } = await import(new URL('cli/widget-files.mjs', url));
    widgetFiles(process.cwd(), { assets: values.asset });
  }
  const manifest = resolve('src-tauri/Cargo.toml');
  if (!existsSync(manifest) || !existsSync('src-tauri/tauri.conf.json')) throw new Error(usage);
  const metadata = JSON.parse(cargo(['metadata', '--no-deps', '--format-version', '1', '--manifest-path', manifest], true));
  const host = metadata.packages.find(pkg => realpathSync(pkg.manifest_path) === realpathSync(manifest));
  if (!host) throw new Error('Cargo could not find the Tauri host package.');
  const dependency = host.dependencies.find(dep => dep.name === adapter && dep.kind === null && !dep.target);
  if (!dependency) {
    if (values['dry-run']) {
      process.stdout.write(`Rumia would add the native adapter ${adapter} ${config.version} and configure the generated project.\n`);
      return;
    }
    cargo(['add', adapter + '@=' + config.version, '--manifest-path', manifest]);
  }
  const { main } = await import(new URL('cli/main.mjs', url));
  const options = values.asset.flatMap(file => ['--asset', file]);
  if (values['dry-run']) options.push('--dry-run');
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
