import { start, update, end } from 'tauri-plugin-live-activity';

export function startDelivery() {
  return start({
    activityKey: 'rumia:parcel',
    schemaVersion: 1,
    template: 'progress',
    fallback: 'notification',
    snapshot: { revision: 0, title: 'Parcel', status: 'On the way', progress: 0.2 },
  });
}

export function markDelivered(id) {
  return update({ id, snapshot: { revision: 1, title: 'Parcel', status: 'Delivered', progress: 1 } });
}

export function endDelivery(id) {
  return end({ id, policy: { kind: 'immediate' } });
}
