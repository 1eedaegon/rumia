/** @jsxImportSource @1eedaegon/rumia/jsx */
import { layoutActivity, type Layout } from '@1eedaegon/rumia';
import { HStack, Image, Progress, SFSymbol, Spacer, Text, VStack, ZStack } from '@1eedaegon/rumia/jsx';

const styles = {
  card: { padding: 16 },
  headline: { size: 30, weight: 'semibold', monospacedDigit: true, color: 'white', lineLimit: 1, minimumScaleFactor: 0.65 },
  detail: { font: 'subheadline', color: '#D8D8D8' },
  metadata: { font: 'caption', design: 'monospaced', color: '#BDBDBD' },
  map: { frame: { width: 64, height: 46 } },
  track: { tint: 'white' },
} as const;

function RouteMap() {
  return (
    <ZStack style="map" accessibility={{ hidden: true }}>
      <Image asset="RouteTransit" resizable contentMode="fit" unless="received" />
      <Image asset="RouteHandoff" resizable contentMode="fit" if="received" />
    </ZStack>
  );
}

const card = layoutActivity({
  key: 'rumia:parcel-card',
  styles,
  layout: {
    background: '#181818',
    lockScreen: (
      <VStack alignment="leading" spacing={10} style="card">
        <HStack spacing={8}>
          <VStack alignment="leading" spacing={2}>
            <Text bind="headline" style="headline" />
            <Text bind="detail" style="detail" />
          </VStack>
          <Spacer />
          <RouteMap />
        </HStack>
        <Progress bind="done" style="track" />
        <HStack>
          <Text style="metadata">COURIER / R–0417</Text>
          <Spacer />
          <Text bind="compact" style="metadata" />
        </HStack>
      </VStack>
    ),
    island: {
      expanded: {
        leading: <SFSymbol name="shippingbox.fill" />,
        trailing: <Text bind="headline" />,
        bottom: <Text bind="detail" />,
      },
      compactLeading: <SFSymbol name="shippingbox.fill" />,
      compactTrailing: <Text bind="compact" />,
      minimal: <Progress kind="circular" bind="done" />,
    },
  },
});

const receipt: Layout = {
  background: '#181818',
  lockScreen: (
    <VStack alignment="leading" spacing={6} style="card">
      <Text bind="signed" style="headline" />
      <Text bind="by" style="detail" />
      <Text style="metadata">COURIER / R–0417</Text>
    </VStack>
  ),
  island: {
    expanded: { bottom: <Text bind="signed" /> },
    compactLeading: <SFSymbol name="signature" />,
    compactTrailing: <Text>✓</Text>,
    minimal: <SFSymbol name="signature" />,
  },
};

export function startCard() {
  return card.start({
    headline: 'Arrives 14:32', detail: 'Seongsu → Yeonnam', compact: '12m', done: 0.6, received: false,
  });
}

export function deliverCard() {
  return card.update({
    headline: 'Delivered 14:29', detail: 'Left at reception', compact: '✓', done: 1, received: true,
  });
}

export function dismissCard() {
  return card.end();
}

export function signCard() {
  return card.replace({ layout: receipt, styles }, { signed: 'Signed 14:31', by: 'Reception desk' });
}
