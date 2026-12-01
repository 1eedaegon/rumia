import assert from 'node:assert/strict';
import test from 'node:test';

test('a server imports the delivery module, and a call waits for the webview', async () => {
  // No webview here, as where a framework renders pages on a server.
  assert.equal(globalThis.window, undefined);
  // Importing the module makes the handle and calls nothing.
  const { startDelivery } = await import('./delivery.js');
  // A call needs Tauri's webview: keep it in an event handler or an effect that runs in the app.
  await assert.rejects(startDelivery(), ReferenceError);
});
