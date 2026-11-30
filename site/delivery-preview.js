// The two active frames mirror the runnable custom layout in examples/tauri/parcel-card.tsx.
(() => {
  const preview = document.querySelector('.delivery-preview');
  const button = preview.querySelector('button');
  const steps = [...preview.querySelectorAll('.delivery-stages li')];
  const frames = [
    { stage: 'start', label: 'Arrives', time: '14:32', detail: 'Seongsu → Yeonnam',
      compact: '12m', progress: 60, call: 'startCard()', action: 'Mark delivered' },
    { stage: 'update', label: 'Delivered', time: '14:29', detail: 'Left at reception',
      compact: '✓', progress: 100, call: 'deliverCard()', action: 'End activity' },
    { stage: 'end', call: 'dismissCard()', action: 'Replay delivery' },
  ];

  function render(index) {
    const frame = frames[index];
    preview.dataset.stage = frame.stage;
    steps.forEach((step, i) => {
      if (i === index) step.setAttribute('aria-current', 'step');
      else step.removeAttribute('aria-current');
    });
    if (frame.stage !== 'end') {
      preview.querySelector('.courier-label').textContent = frame.label;
      preview.querySelector('.courier-time').textContent = frame.time;
      preview.querySelector('.courier-detail').textContent = frame.detail;
      preview.querySelector('.compact-value').textContent = frame.compact;
      preview.querySelector('progress').value = frame.progress;
      preview.querySelector('.progress-value').textContent = frame.progress + '%';
    }
    preview.querySelector('.preview-action code').textContent = frame.call;
    button.textContent = frame.action;
    preview.querySelector('[role="status"]').textContent = frame.stage === 'end'
      ? 'Activity ended.' : frame.label + ' ' + frame.time + '. ' + frame.detail + '.';
  }

  let index = 0;
  button.hidden = false;
  button.addEventListener('click', () => {
    index = (index + 1) % frames.length;
    render(index);
  });
})();
