/** @jsxImportSource @1eedaegon/rumia/jsx */
import { layoutActivity } from '@1eedaegon/rumia';
import { Progress, Text, VStack } from '@1eedaegon/rumia/jsx';

const card = layoutActivity({
  key: 'rumia:parcel-card',
  layout: {
    lockScreen: (
      <VStack alignment="leading" spacing={8}>
        <Text>Parcel</Text>
        <Text bind="status" />
        <Progress bind="done" />
      </VStack>
    ),
  },
});

export function startCard() {
  return card.start({ status: 'On the way', done: 0.2 });
}

export function deliverCard() {
  return card.update({ status: 'Delivered', done: 1 });
}

export function dismissCard() {
  return card.end();
}
