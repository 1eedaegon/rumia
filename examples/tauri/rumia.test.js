import assert from 'node:assert/strict';
import test from 'node:test';
import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import { progressActivity } from '@1eedaegon/rumia';

test('Rumia serializes updates and retries the revision after a native failure', async t => {
  globalThis.window = {};
  t.after(() => { clearMocks(); delete globalThis.window; });
  const revisions = [];
  mockIPC((command, { input }) => {
    if (command.endsWith('|get_capabilities')) return { platform: 'ios' };
    if (command.endsWith('|update')) {
      revisions.push(input.snapshot.revision);
      if (revisions.length === 1) throw new Error('connection lost');
    }
    return { id: 'native-4', snapshot: input.snapshot };
  });
  const parcel = progressActivity({ key: 'test', title: 'Parcel' });
  await assert.rejects(parcel.end(), /start/i);
  await parcel.start('Packed', 0.1);
  await assert.rejects(parcel.start('Duplicate', 0.1), /active/i);
  await assert.rejects(parcel.update('On the way', 0.3), /connection lost/);
  await Promise.all([parcel.update('On the way', 0.3), parcel.update('Delivered', 1)]);
  assert.deepEqual(revisions, [1, 1, 2]);
  await parcel.end();
  await assert.rejects(parcel.update('Late', 1), /start/i);
});
