/** @jsxImportSource @1eedaegon/rumia/jsx */
import { layoutActivity } from '@1eedaegon/rumia';
import { HStack, Path, Progress, SFSymbol, Spacer, Text, VStack, ZStack } from '@1eedaegon/rumia/jsx';

const card = layoutActivity({
  key: 'rumia:parcel-card',
  styles: {
    card: { padding: 16 },
    headline: { size: 30, weight: 'semibold', monospacedDigit: true, color: 'white', lineLimit: 1, minimumScaleFactor: 0.65 },
    detail: { font: 'subheadline', color: '#D8D8D8' },
    metadata: { font: 'caption', design: 'monospaced', color: '#BDBDBD' },
    blocks: { color: '#464646' },
    ink: { color: 'white' },
    map: { frame: { width: 64, height: 46 } },
    track: { tint: 'white' },
  },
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
          <ZStack style="map" accessibility={{ hidden: true }}>
            <Path d="M2 3h13v8H2z M20 3h16v8H20z M41 3h20v8H41z M2 16h9v12H2z M16 16h14v7H16z M35 16h12v7H35z M52 16h9v13H52z M2 33h14v11H2z M21 29h10v15H21z M36 29h11v15H36z M52 34h9v10H52z" box={[64,46]} style="blocks" />
            <Path d="M5 30H14L19 25H32L39 14H54 M50 10L55 14L50 18" box={[64,46]} stroke={2.5} style="ink" unless="received" />
            <Path d="M19 23L28 32L47 13" box={[64,46]} stroke={4} style="ink" if="received" />
          </ZStack>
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
