import assert from 'node:assert/strict';
import test from 'node:test';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { startCard, deliverCard, signCard, dismissCard } from './target/parcel-card.js';

test('a custom parcel card binds the changing values and reuses its generation ID', async (t) => {
  globalThis.window = {};
  t.after(() => { clearMocks(); delete globalThis.window; });
  const calls = [];
  mockIPC((command, { input }) => {
    if (command.endsWith('|get_capabilities')) return { platform: 'ios' };
    calls.push([command.split('|')[1], input]);
    return { id: 'parcel-card-7', snapshot: input.snapshot };
  });
  const { id } = await startCard();
  await deliverCard();
  await signCard();
  await dismissCard();
  assert.deepEqual(calls.map(([name]) => name), ['start_layout', 'update_layout', 'replace_layout', 'end_layout']);
  const [start, update, replace, end] = calls.map(([, input]) => input);
  assert.equal(start.schemaVersion, 2);
  assert.equal(start.layout.lockScreen.type, 'vstack');
  const { lockScreen, island } = start.layout;
  assert.equal(start.styles[lockScreen.style].padding, 16);
  const [heading, detail] = lockScreen.children[0].children[0].children;
  assert.equal(heading.bind, 'headline');
  assert.equal(start.styles[heading.style].size, 30);
  assert.equal(detail.bind, 'detail');
  const stamp = lockScreen.children[0].children.at(-1);
  assert.deepEqual(stamp.children.map(node => node.type), ['image', 'image']);
  assert.deepEqual(stamp.children.map(node => node.source.asset), ['RouteTransit', 'RouteHandoff']);
  assert.equal(stamp.children[0].unless, 'received');
  assert.equal(stamp.children[1].if, 'received');
  assert.equal(lockScreen.children[1].bind, 'done');
  assert.equal(start.layout.background, '#181818');
  assert.equal(island.compactTrailing.bind, 'compact');
  assert.equal(island.minimal.bind, 'done');
  assert.equal(island.expanded.bottom.bind, 'detail');
  assert.deepEqual(start.snapshot.values, {
    headline: 'Arrives 14:32', detail: 'Seongsu → Yeonnam', compact: '12m', done: 0.6, received: false,
  });
  assert.deepEqual(update, { id, snapshot: { revision: 1, values: {
    headline: 'Delivered 14:29', detail: 'Left at reception', compact: '✓', done: 1, received: true,
  } } });
  // The receipt is another tree with keys of its own, sent whole at the revision after the update's.
  assert.equal(replace.id, id);
  assert.deepEqual(replace.snapshot, { revision: 2, values: { signed: 'Signed 14:31', by: 'Reception desk' } });
  assert.deepEqual(replace.layout.lockScreen.children.map(node => node.bind ?? node.value), ['signed', 'by', 'COURIER / R–0417']);
  assert.equal(replace.layout.island.compactLeading.name, 'signature');
  assert.equal(replace.styles.headline.size, 30);
  assert.deepEqual(Object.keys(replace).sort(), ['id', 'layout', 'snapshot', 'styles']);
  assert.deepEqual(end, { id, policy: { kind: 'immediate' } });
});
