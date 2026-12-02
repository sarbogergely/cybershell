(() => {
  const { part, side, horiz, root, post, demo } = window.HUB;

  // ───────────── vékony keretek (felső, alsó) ─────────────
  function buildStrip() {
    // fent és lent vízszintes, oldalt (ha a panelek fent/lent vannak) függőleges keret
    const pos = ['top', 'bottom', 'left', 'right'].includes(side) ? side : part;
    root.className = `strip ${horiz ? pos : `v${pos}`}`;
    const deco = {
      top: ['ticks', 'line', 'sweep', 'notch', 'chip c1', 'chip c2', 'chip c3'],
      bottom: ['ticks', 'line', 'sweep', 'notch', 'hazard-s', 'chip c1', 'chip c3'],
    }[pos === 'top' || pos === 'left' ? 'top' : 'bottom'];
    root.innerHTML = deco.map((c) => `<div class="${c}"></div>`).join('');
    // jobb gomb a kereten: a gép adatai a kattintás helyén; ha az egér elhagyja a keretet (és
    // nem az ablakra megy), az ablak bezárul
    let open = false;
    document.addEventListener('contextmenu', (e) => {
      if (demo) return;
      open = true;
      post({ type: 'sys-info', x: Math.round(e.clientX), y: Math.round(e.clientY) });
    });
    document.documentElement.addEventListener('mouseleave', () => {
      if (!open) return;
      open = false;
      post({ type: 'peek-leave' });
    });
    return null;
  }

  window.HUB.parts.strip = buildStrip;
})();
