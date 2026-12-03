'use client';

import { useState } from 'react';
import { startDelivery } from './delivery.js';

export default function Dispatch() {
  const [status, setStatus] = useState('waiting');
  return (
    <>
      <button
        onClick={async () => {
          // Outside Tauri's webview, as on the server, this call throws.
          await startDelivery();
          setStatus('on the way');
        }}
      >
        Dispatch
      </button>
      <p>{status}</p>
    </>
  );
}
