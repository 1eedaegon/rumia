import assert from 'node:assert/strict';
import test from 'node:test';
import { createElement } from 'react';
import { renderToString } from 'react-dom/server';
import Dispatch from './target/dispatch.js';
import { startDelivery } from './delivery.js';

test('a server renders the component, and a call waits for the webview', async () => {
  assert.equal(globalThis.window, undefined);
  assert.equal(renderToString(createElement(Dispatch)), '<button>Dispatch</button><p>waiting</p>');
  await assert.rejects(startDelivery(), ReferenceError);
});
