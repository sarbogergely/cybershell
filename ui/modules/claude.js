// Claude-használat: az 5 órás és a heti keret kihasználtsága (a program kérdezi le a
// claude.ai-tól vagy a Claude Code állapotsorából). A keretek rajzolóját a Codex is használja.
(() => {
  const { defineModule, $, T, svg, esc, pad, hhmm } = window.HUB;

  // a visszaállásig hátralévő idő (pl. „2 ó 15 p”)
  const rel = (iso) => {
    if (!iso) return '';
    const ms = new Date(iso).getTime() - Date.now();
    if (!(ms > 0)) return T('soon');
    const m = Math.round(ms / 60000);
    const dd = Math.floor(m / 1440), hh = Math.floor((m % 1440) / 60), mm = m % 60;
    if (dd > 0) return T('relDH', { d: dd, h: hh });
    if (hh > 0) return T('relHM', { h: hh, m: pad(mm) });
    return T('relM', { m: mm });
  };
  // a keretek sávjai: [{ key, label, pct, resetsAt }]
  const limitsHtml = (limits) => limits.map((l) => {
    // ha az ablak azóta újraindult, az érték ismeretlen, amíg újra nem jön adat
    const known = typeof l.pct === 'number';
    const pct = known ? Math.max(0, Math.min(100, Math.round(l.pct))) : 0;
    const lvl = pct >= 85 ? 'hot' : pct >= 60 ? 'warn' : '';
    const label = l.key === 'five_hour' ? T('limit5h') : l.key === 'seven_day' ? T('limitWeek') : esc(l.label.toUpperCase());
    return `
      <div class="lim ${lvl}">
        <div class="lim-head"><span>${label}</span><b>${known ? `${pct}%` : '—'}</b></div>
        <div class="lim-bar"><i style="width:${pct}%"></i></div>
        <div class="lim-reset">${l.resetsAt ? `↻ ${rel(l.resetsAt)}` : '&nbsp;'}</div>
      </div>`;
  }).join('');
  // az adat időbélyege a frissítés gomb mellett (ÓÓ:PP)
  // vízszintes panelen kompakt nézetben a két keret egymás alatt; ha így nem fér ki a szekcióba,
  // egy keret egy sor lesz (a százalék a sáv mellé kerül). Normál nézetben mindig soronként van.
  const fitLimits = (ctx, box) => {
    if (!ctx.horiz || !ctx.el.offsetHeight) return;
    ctx.el.classList.remove('lim-inline');
    if (!ctx.el.classList.contains('compact')) return ctx.fit();
    const over = box.getBoundingClientRect().bottom > ctx.el.getBoundingClientRect().bottom + 0.5;
    ctx.el.classList.toggle('lim-inline', over && !!box.querySelector('.lim'));
    ctx.fit();
  };
  // több fiók (config.json usageAccounts): fiókonként a név, az előfizetés és a két keret
  // tömören; a kijelentkezett fióknál Belépés gomb. A Codex-modul a ChatGPT-fiókokhoz használja.
  const shortLabel = (l) => l.key === 'five_hour' ? T('lim5hShort') : l.key === 'seven_day' ? T('limWeekShort')
    : l.minutes ? T('limitHours', { h: Math.round(l.minutes / 60) }) : esc((l.label || '').toUpperCase());
  const accountsHtml = (accounts) => `<div class="accs">${accounts.map((a) => {
    // a fiók oldalának megnyitása (a fiók saját belépésével); belépés közben nincs értelme
    const open = a.status === 'login' ? '' : `<button class="acc-open" data-acc="${esc(a.id || '')}" title="${esc(T('openTip', { site: a.site || '' }))}">${T('openLink')}</button>`;
    const plan = a.plan ? `<span class="acc-plan">${esc(String(a.plan).toUpperCase())}</span>` : '';
    // Team fióknál az 5 órás keret nullázásának időpontja a Megnyitás mellett, minden nézetben
    // (a keretek alatti hátralévő idő vízszintes panelen és kompakt nézetben nem fér ki)
    const five = a.status === 'ok' && a.plan === 'team' ? (a.limits || []).find((l) => l.key === 'five_hour' && l.resetsAt) : null;
    const fivePct = five && typeof five.pct === 'number' ? five.pct : 0;
    const reset = five ? `<span class="acc-reset ${fivePct >= 85 ? 'hot' : fivePct >= 60 ? 'warn' : ''}" title="${esc(T('reset5hTip', { rel: rel(five.resetsAt) }))}">↻ ${hhmm(new Date(five.resetsAt))}</span>` : '';
    let body;
    if (a.status === 'ok') {
      // sorrend: előbb a heti, alatta az 5 órás keret
      const order = { seven_day: 0, five_hour: 1 };
      const main = (a.limits || []).filter((l) => l.key in order).sort((x, y) => order[x.key] - order[y.key]);
      body = (main.length ? main : (a.limits || []).slice(0, 2)).map((l) => {
        const known = typeof l.pct === 'number';
        const pct = known ? Math.max(0, Math.min(100, Math.round(l.pct))) : 0;
        const lvl = pct >= 85 ? 'hot' : pct >= 60 ? 'warn' : '';
        return `
          <div class="al ${lvl}">
            <div class="al-head"><span>${shortLabel(l)}</span><b>${known ? `${pct}%` : '—'}</b></div>
            <div class="lim-bar"><i style="width:${pct}%"></i></div>
            <div class="lim-reset">${l.resetsAt ? `↻ ${rel(l.resetsAt)}` : '&nbsp;'}</div>
          </div>`;
      }).join('');
    } else if (a.status === 'wait' || a.status === 'offline') {
      body = `<div class="acc-note">${T(a.status === 'wait' ? 'accWait' : 'accOffline')}</div>`;
    } else {
      body = `${a.status === 'error' ? `<div class="acc-note">${T('usageError')}</div>` : ''}
        <button class="ib login acc-btn" data-acc="${esc(a.id || '')}">${T('login')}</button>`;
    }
    // a Megnyitás a fiók neve alatt, a keretek fölött
    return `<div class="acc acc-${esc(a.status || '')}"><div class="acc-name"><span>${esc(a.name || a.site || '')}</span>${plan}</div>
      ${open || reset ? `<div class="acc-row">${open}${reset}</div>` : ''}<div class="acc-lims">${body}</div></div>`;
  }).join('')}</div>`;
  // a fiókok dobozának kirajzolása; a Belépés gombok a megadott parancsot küldik a fiók azonosítójával
  const renderAccounts = (ctx, box, accounts, loginCmd) => {
    box.innerHTML = accountsHtml(accounts);
    box.querySelectorAll('.acc-btn').forEach((b) => b.addEventListener('click', () =>
      ctx.post({ type: 'cmd', name: loginCmd, account: b.dataset.acc })));
    const provider = loginCmd === 'chatgpt-login' ? 'chatgpt' : 'claude';
    box.querySelectorAll('.acc-open').forEach((b) => b.addEventListener('click', () =>
      ctx.demo ? ctx.toast(`Demo: ${b.dataset.acc}`) : ctx.post({ type: 'cmd', name: 'usage-open', provider, account: b.dataset.acc })));
    ctx.el.classList.add('multi');
    ctx.el.classList.remove('lim-inline');
    ctx.fit();
  };
  // a legfrissebb lekérés ideje a fiókok közül
  const latest = (accounts) => Math.max(0, ...accounts.map((a) => (a.status === 'ok' && a.fetchedAt) || 0)) || Date.now();
  // az előnézet (preview.html?accounts) több fiókot mutat
  const demoAccounts = (() => { try { return /[?&]accounts/.test(window.top.location.search); } catch { return false; } })();
  window.HUB.usageLimits = { limitsHtml, hhmm, fitLimits, renderAccounts, latest, demoAccounts };

  defineModule({
    id: 'claude',
    title: 'secClaude',
    name: 'sClaude',
    // kompakt nézet: a nullázás ideje és a frissítés sora nélkül
    compact: 'spark',
    defaultOn: false,
    html: () => `
      <div id="usage"><div class="note">…</div></div>
      <div class="usage-foot">
        <button class="refresh" id="usageRefresh">${svg('reload')}<span id="usageTime">${T('refresh')}</span></button>
        <span class="plan" id="plan"></span>
      </div>`,
    setup(ctx) {
      let usage = null;
      // több fiók, ha a config.json usageAccounts-ban egynél több vagy elnevezett Claude-fiók van
      const multi = () => Array.isArray(usage?.accounts) && (usage.accounts.length > 1 || !!usage.accounts[0]?.name);
      const render = () => {
        const box = $('usage');
        if (!usage) return;
        if (multi()) {
          $('plan').textContent = '';
          renderAccounts(ctx, box, usage.accounts, 'claude-login');
          return;
        }
        ctx.el.classList.remove('multi');
        $('plan').textContent = (usage.plan || '').toUpperCase();
        // a claude.ai még nem válaszolt, vagy épp nem érhető el: nem kell újra belépni
        if (usage.status === 'wait' || usage.status === 'offline') {
          box.innerHTML = `<div class="note ${usage.status}">${T(usage.status === 'wait' ? 'usageWait' : 'usageOffline')}</div>`;
          return;
        }
        if (usage.status !== 'ok') {
          const text = usage.status === 'error' ? `${T('usageError')} ${esc(usage.message || '')}` : T('usageLogin');
          box.innerHTML = `<div class="note ${usage.status}">${text}</div>
            <button class="ib login" id="claudeLogin">${T('login')}</button>`;
          $('claudeLogin').addEventListener('click', () => ctx.post({ type: 'cmd', name: 'claude-login' }));
          return;
        }
        box.innerHTML = limitsHtml(usage.limits);
        fitLimits(ctx, box);
      };
      window.addEventListener('resize', () => fitLimits(ctx, $('usage')));
      $('usageRefresh').addEventListener('click', () => {
        $('usageTime').textContent = `${T('refresh')}…`;
        ctx.post({ type: 'usage-refresh' });
      });
      const message = (msg) => {
        // a config.json claudeUsage értéke az egész funkciót kikapcsolja
        if (msg.type === 'init') ctx.setAvailable(msg.claudeUsage !== false);
        if (msg.type === 'usage') {
          usage = msg;
          // az adat saját időbélyege (állapotsorból érkezve ez lehet régebbi is)
          $('usageTime').textContent = hhmm(new Date(multi() ? latest(msg.accounts)
            : msg.status === 'ok' && msg.fetchedAt ? msg.fetchedAt : Date.now()));
          render();
        }
      };
      return {
        message,
        // a kompakt nézet és a bekapcsolás után újra kell mérni
        sections: () => requestAnimationFrame(() => fitLimits(ctx, $('usage'))),
        // a hátralévő idők félpercenként frissülnek
        tick: (d) => { if (d.getSeconds() % 30 === 0) render(); },
        demo() {
          const inH = (hrs) => new Date(Date.now() + hrs * 3600000).toISOString();
          const acc = (id, name, plan, a, b) => ({ id, name, status: 'ok', plan, fetchedAt: Date.now(), limits: [
            { key: 'five_hour', pct: a, resetsAt: inH(1 + a / 40) }, { key: 'seven_day', pct: b, resetsAt: inH(30 + b) }] });
          if (demoAccounts) {
            const accounts = [acc('fo', 'Főfiók', 'max', 34, 71), acc('csapat', 'Csapat', 'team', 88, 52), acc('magan', 'Magán', 'pro', 12, 64),
              { id: 'ugyfel', name: 'Ügyfél', status: 'login', plan: '' }];
            return message({ type: 'usage', ...accounts[0], accounts });
          }
          message({ type: 'usage', status: 'ok', plan: 'pro', limits: [
            { key: 'five_hour', label: '5 órás', pct: 34, resetsAt: inH(2.3) },
            { key: 'seven_day', label: 'Heti', pct: 71, resetsAt: inH(76) },
          ] });
        },
      };
    },
    strings: {
      hu: {
        reset5hTip: 'Az 5 órás keret ekkor nullázódik (még {rel})',
        openLink: 'MEGNYIT ↗', openTip: 'A {site} megnyitása ebben a fiókban',
        lim5hShort: '5 Ó', limWeekShort: 'HÉT', accWait: 'Kapcsolódás…', accOffline: 'Nem érhető el, újrapróbálom.',
        secClaude: '// CLAUDE', sClaude: 'Claude', refresh: 'FRISSÍT', limit5h: '5 ÓRÁS', limitWeek: 'HETI',
        soon: 'hamarosan', relDH: '{d} n {h} ó', relHM: '{h} ó {m} p', relM: '{m} p',
        usageError: 'Nem elérhető.', usageWait: 'Kapcsolódás a claude.ai-hoz…', usageOffline: 'A claude.ai most nem érhető el, hamarosan újrapróbálom.',
        usageLogin: 'Lépj be a claude.ai-ra a CyberShellben.', login: 'Belépés',
      },
      en: {
        reset5hTip: 'The 5-hour limit resets at this time (in {rel})',
        openLink: 'OPEN ↗', openTip: 'Open {site} in this account',
        lim5hShort: '5H', limWeekShort: 'WEEK', accWait: 'Connecting…', accOffline: 'Unreachable, retrying.',
        secClaude: '// CLAUDE', sClaude: 'Claude', refresh: 'REFRESH', limit5h: '5-HOUR', limitWeek: 'WEEKLY',
        soon: 'soon', relDH: '{d}d {h}h', relHM: '{h}h {m}m', relM: '{m}m',
        usageError: 'Not available.', usageWait: 'Connecting to claude.ai…', usageOffline: 'claude.ai is unreachable right now, retrying soon.',
        usageLogin: 'Sign in to claude.ai in CyberShell.', login: 'Sign in',
      },
      pl: {
        reset5hTip: 'Limit 5-godzinny zeruje się o tej godzinie (za {rel})',
        openLink: 'OTWÓRZ ↗', openTip: 'Otwórz {site} na tym koncie',
        lim5hShort: '5 G', limWeekShort: 'TYDZ.', accWait: 'Łączenie…', accOffline: 'Niedostępne, ponawiam.',
        secClaude: '// CLAUDE', sClaude: 'Claude', refresh: 'ODŚWIEŻ', limit5h: '5 GODZ.', limitWeek: 'TYDZIEŃ',
        soon: 'wkrótce', relDH: '{d}d {h}h', relHM: '{h}h {m}m', relM: '{m}m',
        usageError: 'Niedostępne.', usageWait: 'Łączenie z claude.ai…', usageOffline: 'claude.ai jest teraz niedostępne, wkrótce spróbuję ponownie.',
        usageLogin: 'Zaloguj się do claude.ai w CyberShell.', login: 'Zaloguj',
      },
      de: {
        reset5hTip: 'Das 5-Stunden-Limit wird zu dieser Zeit zurückgesetzt (in {rel})',
        openLink: 'ÖFFNEN ↗', openTip: '{site} in diesem Konto öffnen',
        lim5hShort: '5 STD', limWeekShort: 'WOCHE', accWait: 'Verbinde…', accOffline: 'Nicht erreichbar, neuer Versuch.',
        secClaude: '// CLAUDE', sClaude: 'Claude', refresh: 'AKTUALISIEREN', limit5h: '5 STUNDEN', limitWeek: 'WOCHE',
        soon: 'gleich', relDH: '{d} T. {h} Std.', relHM: '{h} Std. {m} Min.', relM: '{m} Min.',
        usageError: 'Nicht verfügbar.', usageWait: 'Verbindung mit claude.ai…', usageOffline: 'claude.ai ist gerade nicht erreichbar, neuer Versuch in Kürze.',
        usageLogin: 'Melde dich in CyberShell bei claude.ai an.', login: 'Anmelden',
      },
      es: {
        reset5hTip: 'El límite de 5 horas se reinicia a esta hora (en {rel})',
        openLink: 'ABRIR ↗', openTip: 'Abrir {site} en esta cuenta',
        lim5hShort: '5 H', limWeekShort: 'SEM.', accWait: 'Conectando…', accOffline: 'No disponible, reintentando.',
        secClaude: '// CLAUDE', sClaude: 'Claude', refresh: 'ACTUALIZAR', limit5h: '5 HORAS', limitWeek: 'SEMANAL',
        soon: 'pronto', relDH: '{d} d {h} h', relHM: '{h} h {m} min', relM: '{m} min',
        usageError: 'No disponible.', usageWait: 'Conectando con claude.ai…', usageOffline: 'claude.ai no está disponible ahora; se reintentará pronto.',
        usageLogin: 'Inicia sesión en claude.ai dentro de CyberShell.', login: 'Iniciar sesión',
      },
    },
  });
})();
