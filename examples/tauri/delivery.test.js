import assert from 'node:assert/strict';
import test from 'node:test';
import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import { startDelivery, markDelivered, endDelivery } from './delivery.js';

test('passes the delivery lifecycle through the published Tauri IPC client', async (t) => {
  globalThis.window = {};
  t.after(() => { clearMocks(); delete globalThis.window; });
  const calls = [];
  mockIPC((command, { input }) => {
    calls.push([command, input]);
    return { id: 'parcel-7' };
  });
  const { id } = await startDelivery();
  await markDelivered(id);
  await endDelivery(id);
  assert.deepEqual(calls, [
    ['plugin:live-activity|start', {
      activityKey: 'rumia:parcel', schemaVersion: 1, template: 'progress', fallback: 'notification',
      snapshot: { revision: 0, title: 'Parcel', status: 'On the way', progress: 0.2 },
    }],
    ['plugin:live-activity|update', { id, snapshot: { revision: 1, title: 'Parcel', status: 'Delivered', progress: 1 } }],
    ['plugin:live-activity|end', { id, policy: { kind: 'immediate' } }],
  ]);
});
