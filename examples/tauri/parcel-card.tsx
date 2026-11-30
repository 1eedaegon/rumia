/** @jsxImportSource tauri-plugin-live-activity/jsx */
import { Progress, Text, VStack } from 'tauri-plugin-live-activity/jsx';
import { startLayout, updateLayout, endLayout } from 'tauri-plugin-live-activity';
import { ensureNotifications } from './delivery.js';

const lockScreen = (
  <VStack alignment="leading" spacing={8}>
    <Text>Parcel</Text>
    <Text bind="status" />
    <Progress bind="done" />
  </VStack>
);

export async function startCard() {
  await ensureNotifications();
  return startLayout({
    activityKey: 'rumia:parcel-card',
    schemaVersion: 2,
    fallback: 'notification',
    layout: { lockScreen },
    snapshot: { revision: 0, values: { status: 'On the way', done: 0.2 } },
  });
}

export function deliverCard(id: string) {
  return updateLayout({ id, snapshot: { revision: 1, values: { status: 'Delivered', done: 1 } } });
}

export function dismissCard(id: string) {
  return endLayout({ id, policy: { kind: 'immediate' } });
}
