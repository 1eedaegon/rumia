import assert from 'node:assert/strict';
import test from 'node:test';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { startCard, deliverCard, dismissCard } from './target/parcel-card.js';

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
  await dismissCard();
  assert.deepEqual(calls.map(([name]) => name), ['start_layout', 'update_layout', 'end_layout']);
  const [start, update, end] = calls.map(([, input]) => input);
  assert.equal(start.schemaVersion, 2);
  assert.equal(start.layout.lockScreen.type, 'vstack');
  assert.deepEqual(start.layout.lockScreen.children, [
    { type: 'text', value: 'Parcel' },
    { type: 'text', bind: 'status' },
    { type: 'progress', bind: 'done' },
  ]);
  assert.equal(start.snapshot.values.status, 'On the way');
  assert.equal(start.snapshot.values.done, 0.2);
  assert.deepEqual(update, { id, snapshot: { revision: 1, values: { status: 'Delivered', done: 1 } } });
  assert.deepEqual(end, { id, policy: { kind: 'immediate' } });
});
