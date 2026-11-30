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
    if (command.endsWith('|get_capabilities')) return { platform: 'ios' };
    return { id: 'parcel-7', snapshot: input?.snapshot };
  });
  const { id } = await startDelivery();
  await markDelivered();
  await endDelivery();
  assert.deepEqual(calls, [
    ['plugin:live-activity|get_capabilities', undefined],
    ['plugin:live-activity|start', {
      activityKey: 'rumia:parcel', schemaVersion: 1, template: 'progress', fallback: 'notification',
      snapshot: { revision: 0, title: 'Parcel', status: 'On the way', progress: 0.2 },
    }],
    ['plugin:live-activity|update', { id, snapshot: { revision: 1, title: 'Parcel', status: 'Delivered', progress: 1 } }],
    ['plugin:live-activity|end', { id, policy: { kind: 'immediate' } }],
  ]);
});

for (const notifications of ['denied', 'granted']) {
  test(`Android start handles ${notifications} notification permission`, async (t) => {
    globalThis.window = {};
    t.after(() => { clearMocks(); delete globalThis.window; });
    const commands = [];
    mockIPC((command, payload) => {
      commands.push(command.split('|')[1]);
      if (command.endsWith('|get_capabilities')) return { platform: 'android' };
      if (command.endsWith('|request_permissions')) {
        assert.equal(payload.kind, 'notifications');
        return { notifications };
      }
      return { id: 'parcel-7', snapshot: payload.input?.snapshot };
    });
    if (notifications === 'denied') {
      await assert.rejects(startDelivery(), /notification permission/i);
      assert.deepEqual(commands, ['get_capabilities', 'request_permissions']);
    } else {
      assert.equal((await startDelivery()).id, 'parcel-7');
      assert.deepEqual(commands, ['get_capabilities', 'request_permissions', 'start']);
      await endDelivery();
    }
  });
}
