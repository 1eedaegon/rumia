import assert from 'node:assert/strict';
import test from 'node:test';
import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import { layoutActivity, progressActivity } from '@1eedaegon/rumia';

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

test('a layout session replaces its tree at the next revision and goes on from it', async t => {
  globalThis.window = {};
  t.after(() => { clearMocks(); delete globalThis.window; });
  const calls = [];
  mockIPC((command, { input }) => {
    if (command.endsWith('|get_capabilities')) return { platform: 'ios' };
    calls.push([command.split('|')[1], input]);
    if (calls.filter(([name]) => name === 'replace_layout').length === 1 && command.endsWith('|replace_layout')) {
      throw new Error('connection lost');
    }
    return { id: 'native-9', snapshot: input.snapshot };
  });
  const gate = { lockScreen: { type: 'text', bind: 'gate', style: 'big' } };
  const plain = { lockScreen: { type: 'text', bind: 'gate' } };
  const big = { big: { size: 30 } };
  const flight = layoutActivity({ key: 'test', layout: { lockScreen: { type: 'text', bind: 'status' } } });
  await assert.rejects(flight.replace({ layout: plain }, { gate: 'B4' }), /start/i);
  await flight.start({ status: 'Boarding' });
  // A replace that failed is sent at the same revision again, as an update is.
  await assert.rejects(flight.replace({ layout: plain }, { gate: 'B4' }), /connection lost/);
  await flight.replace({ layout: plain }, { gate: 'B4' });
  await flight.replace({ layout: gate, styles: big }, { gate: 'B6' });
  // Calls made together go one after the other, a replace among them, each at its own revision.
  await Promise.all([flight.update({ gate: 'B7' }), flight.replace({ layout: plain, styles: undefined }, { gate: 'B8' })]);
  const sent = calls.slice(1).map(([name, input]) => [name, input.snapshot.revision]);
  assert.deepEqual(sent, [['replace_layout', 1], ['replace_layout', 1], ['replace_layout', 2],
    ['update_layout', 3], ['replace_layout', 4]]);
  // An update after a replace brings the values of the tree shown, and no tree.
  assert.deepEqual(calls[4][1], { id: 'native-9', snapshot: { revision: 3, values: { gate: 'B7' } } });
  assert.deepEqual(calls[5][1], { id: 'native-9', layout: plain, snapshot: { revision: 4, values: { gate: 'B8' } } });
  // The layout goes with its values, and styles only where the caller gives them.
  assert.deepEqual(calls[2][1], { id: 'native-9', layout: plain, snapshot: { revision: 1, values: { gate: 'B4' } } });
  assert.deepEqual(calls[3][1], { id: 'native-9', layout: gate, styles: big, snapshot: { revision: 2, values: { gate: 'B6' } } });
  await flight.end();
  await assert.rejects(flight.replace({ layout: plain }, { gate: 'B9' }), /start/i);
  // A template has no layout to replace.
  assert.equal('replace' in progressActivity({ key: 'template', title: 'Parcel' }), false);
});
