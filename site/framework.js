// The header switch stores the reader's framework. A default (Tauri) URL then follows a stored
// Dioxus choice to the edition the build names in <html data-dioxus>.
(() => {
  const key = 'rumia.framework';
  const dioxus = document.documentElement.dataset.dioxus;
  // Storage throws where site data is blocked: the pages then work as they do without this script.
  try {
    if (dioxus && localStorage.getItem(key) === 'dioxus') location.replace(dioxus + location.hash);
  } catch {}
  addEventListener('click', event => {
    const choice = event.target.closest?.('.framework-switch a')?.dataset.framework;
    if (choice) try { localStorage.setItem(key, choice); } catch {}
  });
})();
