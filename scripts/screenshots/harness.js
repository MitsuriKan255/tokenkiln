// Capture settings for the app UI, read from the address:
// ?theme=light|dark sets the app theme, &settings=1 opens the settings panel, &ver=1.2.3 is the version it shows.
(() => {
  const q = new URLSearchParams(location.search);
  // Draw the final state at once: no count-up, no transitions.
  const mm = matchMedia.bind(window);
  window.matchMedia = m => /reduced-motion/.test(m)
    ? { matches: true, media: m, onchange: null, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} }
    : mm(m);
  document.head.insertAdjacentHTML('beforeend', '<style>*,*::before,*::after{transition:none!important;animation:none!important}</style>');
  localStorage.clear();
  localStorage.setItem('tk.settings', JSON.stringify({ theme: q.get('theme') || 'system', open: '30d' }));
  if (!q.get('settings')) return;
  addEventListener('load', () => {
    setTimeout(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: ',', metaKey: true, ctrlKey: true, bubbles: true })), 900);
    // Outside Tauri the app cannot read its own version, so it shows 0.0.0.
    setTimeout(() => {
      const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      let n;
      while ((n = w.nextNode())) if (n.nodeValue.includes('0.0.0')) n.nodeValue = n.nodeValue.replace('0.0.0', q.get('ver') || '0.0.0');
    }, 1300);
  });
})();
