import {
  start, update, end, startLayout, updateLayout, replaceLayout, endLayout,
  getCapabilities, requestPermissions,
} from 'tauri-plugin-live-activity';

async function allowNotifications() {
  if ((await getCapabilities()).platform !== 'android') return;
  const permission = await requestPermissions('notifications');
  if (permission.notifications !== 'granted') {
    throw new Error('Enable notification permission to show the activity.');
  }
}

function session(open, change, close, replace) {
  let current;
  let pending = Promise.resolve();
  function enqueue(operation) {
    const result = pending.then(operation);
    pending = result.then(() => undefined, () => undefined);
    return result;
  }
  function active() {
    if (!current) throw new Error('Start the activity first.');
    return current;
  }
  // Sends content at the revision after the one shown. A failure keeps the revision for the next try.
  const next = send => (...content) => enqueue(async () => {
    const { id, revision } = active();
    const record = await send(id, revision + 1, ...content);
    current = { id, revision: record.snapshot.revision };
    return record;
  });
  return {
    start: (...values) => enqueue(async () => {
      if (current) throw new Error('This activity is already active.');
      await allowNotifications();
      const record = await open(...values);
      current = { id: record.id, revision: record.snapshot.revision };
      return record;
    }),
    update: next(change),
    ...(replace ? { replace: next(replace) } : {}),
    end: () => enqueue(async () => {
      const record = await close({ id: active().id, policy: { kind: 'immediate' } });
      current = undefined;
      return record;
    }),
  };
}

export function progressActivity({ key, title }) {
  const snapshot = (revision, status, progress) => ({ revision, title, status, progress });
  return session(
    (status, progress) => start({ activityKey: key, schemaVersion: 1, template: 'progress',
      fallback: 'notification', snapshot: snapshot(0, status, progress) }),
    (id, revision, status, progress) => update({ id, snapshot: snapshot(revision, status, progress) }),
    end,
  );
}

export function layoutActivity({ key, layout, styles }) {
  return session(
    values => startLayout({ activityKey: key, schemaVersion: 2, layout,
      ...(styles === undefined ? {} : { styles }),
      fallback: 'notification', snapshot: { revision: 0, values } }),
    (id, revision, values) => updateLayout({ id, snapshot: { revision, values } }),
    endLayout,
    (id, revision, shown, values) => replaceLayout({ id, layout: shown.layout,
      ...(shown.styles === undefined ? {} : { styles: shown.styles }),
      snapshot: { revision, values } }),
  );
}
