import assert from 'node:assert/strict';
import test from 'node:test';

test('a server imports the delivery module, and a call waits for the webview', async () => {
  assert.equal(globalThis.window, undefined);
  const { startDelivery } = await import('./delivery.js');
  // A call needs Tauri's webview.
  await assert.rejects(startDelivery(), ReferenceError);
});
