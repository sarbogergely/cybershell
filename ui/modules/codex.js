// Codex-használat: az 5 órás és a heti keret (a program a Codex munkamenet-naplóiból olvassa).
// Alapból rejtett. A keretek rajzolója a Claude modulé (modules/claude.js).
(() => {
  const { defineModule, $, T, svg } = window.HUB;

  defineModule({
    id: 'codex',
    title: 'secCodex',
    name: 'sCodex',
    compact: 'code',
    defaultOn: false,
    html: () => `
      <div id="codexUsage"><div class="note">…</div></div>
      <div class="usage-foot">
        <button class="refresh" id="codexRefresh">${svg('reload')}<span id="codexTime">${T('refresh')}</span></button>
        <span class="plan" id="codexPlan"></span>
      </div>`,
    setup(ctx) {
      const { limitsHtml, hhmm, fitLimits, renderAccounts, latest, demoAccounts } = window.HUB.usageLimits;
      let codex = null;
      // a config.json usageAccounts ChatGPT-fiókjai (chatgpt.com-ról); ha vannak, ezek látszanak
      let web = null;
      const render = () => {
        if (web && web.length) {
          $('codexPlan').textContent = '';
          renderAccounts(ctx, $('codexUsage'), web, 'chatgpt-login');
          return;
        }
        ctx.el.classList.remove('multi');
        if (!codex) return;
        $('codexPlan').textContent = (codex.plan || '').toUpperCase();
        if (codex.status !== 'ok') {
          $('codexUsage').innerHTML = `<div class="note">${T('codexNone')}</div>`;
          return;
        }
        $('codexUsage').innerHTML = limitsHtml(codex.limits.map((l) => ({
          ...l, label: l.key ? l.key : T('limitHours', { h: Math.round((l.minutes || 0) / 60) }),
        })));
        fitLimits(ctx, $('codexUsage'));
      };
      window.addEventListener('resize', () => fitLimits(ctx, $('codexUsage')));
      const message = (msg) => {
        if (msg.type === 'codexweb') {
          web = Array.isArray(msg.accounts) ? msg.accounts : null;
          if (web && web.length) $('codexTime').textContent = hhmm(new Date(latest(web)));
          render();
          return;
        }
        if (msg.type !== 'codex') return;
        // ha ChatGPT-fiókok is vannak, azok látszanak; a naplóból olvasott adatot csak eltesszük
        if (web && web.length) { codex = msg; return; }
        codex = msg;
        $('codexTime').textContent = msg.at ? hhmm(new Date(msg.at)) : T('refresh');
        render();
        ctx.fit();
      };
      $('codexRefresh').addEventListener('click', () => {
        $('codexTime').textContent = `${T('refresh')}…`;
        if (ctx.demo && demoAccounts) {
          const inH = (h) => Date.now() + h * 3600e3;
          return setTimeout(() => message({ type: 'codexweb', accounts: [
            { id: 'gpt', name: 'ChatGPT', status: 'ok', plan: 'plus', fetchedAt: Date.now(), limits: [
              { key: 'five_hour', minutes: 300, pct: 23, resetsAt: inH(2.6) },
              { key: 'seven_day', minutes: 10080, pct: 41, resetsAt: inH(77) }] }] }), 300);
        }
        if (ctx.demo) {
          return setTimeout(() => message({ type: 'codex', status: 'ok', plan: 'plus', at: Date.now(), limits: [
            { key: 'five_hour', minutes: 300, pct: 23, resetsAt: Date.now() + 2.6 * 3600e3 },
            { key: 'seven_day', minutes: 10080, pct: 41, resetsAt: Date.now() + 3.2 * 86400e3 }] }), 300);
        }
        ctx.post({ type: 'codex-refresh' });
      });
      return {
        message,
        sections: () => requestAnimationFrame(() => fitLimits(ctx, $('codexUsage'))),
        tick: (d) => { if (d.getSeconds() % 30 === 0) render(); },
        demo: () => $('codexRefresh').click(),
      };
    },
    strings: {
      hu: { secCodex: '// CODEX', sCodex: 'Codex', limitHours: '{h} ÓRÁS', codexNone: 'Nincs Codex-adat. A Codex első használata után jelenik meg.' },
      en: { secCodex: '// CODEX', sCodex: 'Codex', limitHours: '{h}-HOUR', codexNone: 'No Codex data yet. It appears after you first use Codex.' },
      pl: { secCodex: '// CODEX', sCodex: 'Codex', limitHours: '{h} GODZ.', codexNone: 'Brak danych Codex. Pojawią się po pierwszym użyciu Codex.' },
      de: { secCodex: '// CODEX', sCodex: 'Codex', limitHours: '{h} STUNDEN', codexNone: 'Noch keine Codex-Daten. Sie erscheinen, nachdem du Codex zum ersten Mal benutzt hast.' },
      es: { secCodex: '// CODEX', sCodex: 'Codex', limitHours: '{h} HORAS', codexNone: 'Aún no hay datos de Codex. Aparecen después de usar Codex por primera vez.' },
    },
  });
})();
