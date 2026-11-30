// This illustration follows the three calls in the delivery example.
(() => {
  const preview = document.querySelector('.delivery-preview');
  const button = preview.querySelector('button');
  const steps = [...preview.querySelectorAll('.delivery-stages li')];
  const meter = preview.querySelector('progress');
  const frames = [
    { stage: 'start', progress: 20, call: "parcel.start('On the way', 0.2)", action: 'Mark delivered' },
    { stage: 'update', progress: 100, call: "parcel.update('Delivered', 1)", action: 'End activity' },
    { stage: 'end', call: 'parcel.end()', action: 'Replay delivery' },
  ];
  let index = 0;
  button.hidden = false;
  button.addEventListener('click', () => {
    steps[index].removeAttribute('aria-current');
    index = (index + 1) % frames.length;
    const frame = frames[index];
    preview.dataset.stage = frame.stage;
    steps[index].setAttribute('aria-current', 'step');
    if (frame.progress !== undefined) {
      meter.value = frame.progress;
      preview.querySelector('.progress-value').textContent = frame.progress + '%';
    }
    preview.querySelector('.preview-action code').textContent = frame.call;
    button.textContent = frame.action;
    preview.querySelector('[role="status"]').textContent = frame.progress === undefined
      ? 'Activity ended. Parcel dismissed.'
      : steps[index].textContent + ', ' + frame.progress + '%.';
  });
})();
