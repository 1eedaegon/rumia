import { progressActivity } from '@1eedaegon/rumia';

const parcel = progressActivity({ key: 'rumia:parcel', title: 'Parcel' });

export function startDelivery() {
  return parcel.start('On the way', 0.2);
}

export function markDelivered() {
  return parcel.update('Delivered', 1);
}

export function endDelivery() {
  return parcel.end();
}
