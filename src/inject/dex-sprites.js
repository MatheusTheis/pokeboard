// Guarda localmente os sprites que a Pokédex do jogo já desenhou, para as fichas do PokeBoard.
(() => {
  if (window.__pbDexSprites) return;
  window.__pbDexSprites = true;
  let timer = 0, tries = 0;
  const seen = new Map();
  const schedule = (delay = 250) => { clearTimeout(timer); timer = setTimeout(harvest, delay); };
  function harvest() {
    const cells = document.querySelectorAll('.dex-window .dex-cell:not([data-pb-clone])');
    if (!cells.length) return;
    const entries = [];
    let pending = 0;
    for (const cell of cells) {
      const id = parseInt((cell.querySelector('.dex-cell-no')?.textContent || '').replace(/\D/g, ''), 10);
      const cv = cell.querySelector('.dex-sprite canvas');
      if (!id || !cv?.width) continue;
      try {
        const pixels = cv.getContext('2d').getImageData(0, 0, cv.width, cv.height).data;
        let drawn = false;
        for (let i = 3; i < pixels.length; i += 16) if (pixels[i]) { drawn = true; break; }
        if (!drawn) { pending++; continue; }
      } catch { pending++; continue; }
      let url;
      try { url = cv.toDataURL('image/png'); } catch { pending++; continue; }
      const shiny = !!cell.querySelector('.dex-shiny-mark');
      if (seen.get(id)?.url === url && seen.get(id)?.shiny === shiny) continue;
      seen.set(id, { url, shiny });
      entries.push([id, { url, w: cv.width, h: cv.height, shiny, at: Date.now() }]);
    }
    if (entries.length) {
      try {
        const r = indexedDB.open('pokeboard', 1);
        r.onupgradeneeded = () => r.result.createObjectStore('sprites');
        r.onsuccess = () => {
          const db = r.result;
          const tx = db.transaction('sprites', 'readwrite');
          const st = tx.objectStore('sprites');
          for (const [id, sprite] of entries) st.put(sprite, id);
          tx.oncomplete = tx.onerror = () => db.close();
        };
      } catch {}
    }
    if (pending && tries++ < 20) schedule(600);
    else tries = 0;
  }
  new MutationObserver(records => {
    if (records.some(m => [...m.addedNodes].some(n => n.nodeType === 1 && (n.matches?.('.dex-cell, .dex-window') || n.querySelector?.('.dex-cell'))))) schedule();
  }).observe(document.documentElement, { childList: true, subtree: true });
  schedule();
})();
