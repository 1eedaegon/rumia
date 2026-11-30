import { start, update, end, getCapabilities, requestPermissions } from 'tauri-plugin-live-activity';

export async function ensureNotifications() {
  const { platform } = await getCapabilities();
  if (platform === 'android') {
    const permission = await requestPermissions('notifications');
    if (permission.notifications !== 'granted') {
      throw new Error('Enable notification permission to show the delivery.');
    }
  }
}

export async function startDelivery() {
  await ensureNotifications();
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
