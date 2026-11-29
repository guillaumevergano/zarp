// zarp-app.com : la démo (réplique de la fenêtre de Zarp) et les petites interactions de la page.
// L'interface de la démo reste en anglais comme l'app ; seules les conversations suivent la langue.
(() => {
  'use strict';

  const $ = (sel, from = document) => from.querySelector(sel);
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const icon = (name, cls = '') => `<svg class="i ${cls}" aria-hidden="true"><use href="#i-${name}"/></svg>`;
  const lang = (document.documentElement.lang || 'en').slice(0, 2);
  const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)');
  // Sous cette largeur le panneau passe au-dessus du terminal : les projets y démarrent repliés.
  const narrow = matchMedia('(max-width: 640px)');
  const platform = ((navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || navigator.userAgent || '').toLowerCase();
  const isWindows = /win/.test(platform);

  // ───────── Page ─────────

  // Le système du visiteur passe en premier dans les téléchargements.
  document.querySelectorAll('[data-os-order]').forEach((box) => {
    const own = box.querySelector(`[data-os="${isWindows ? 'windows' : 'mac'}"]`);
    if (own) box.insertBefore(own, box.firstElementChild);
    if (!own) return; // pas de carte pour ce système (page publiée sans DMG)
    box.querySelectorAll('.button').forEach((b) => b.classList.toggle('button-secondary', !own.contains(b)));
  });

  // Exemples de contributions.
  const tabs = document.querySelectorAll('.repo-tabs button');
  tabs.forEach((tab) => tab.addEventListener('click', () => {
    tabs.forEach((t) => t.setAttribute('aria-pressed', String(t === tab)));
    ['file', 'title', 'change', 'benefit'].forEach((k) => { $('#repo-' + k).textContent = tab.dataset[k]; });
  }));

  // Exemple de consommation : le coût et le contexte montent une fois à l'écran.
  const usage = $('#usage-example');
  if (usage) {
    let frame = 0;
    const draw = (p) => {
      const ctx = Math.round(4 + 15 * p);
      $('#usage-cost').textContent = '$' + (0.42 + 2.72 * p).toFixed(2);
      $('#usage-ctx').textContent = ctx + '%';
      $('#usage-meter').setAttribute('aria-valuenow', String(ctx));
      $('#usage-meter-fill').style.width = ctx + '%';
    };
    const play = () => {
      cancelAnimationFrame(frame);
      if (reduceMotion.matches) { draw(1); return; }
      const start = performance.now();
      const step = (now) => {
        const p = Math.min(1, (now - start) / 5000);
        draw(p);
        if (p < 1) frame = requestAnimationFrame(step);
      };
      frame = requestAnimationFrame(step);
    };
    $('#usage-replay').addEventListener('click', play);
    if ('IntersectionObserver' in window) {
      const seen = new IntersectionObserver((entries) => {
        if (entries.some((e) => e.isIntersecting)) { play(); seen.disconnect(); }
      }, { threshold: 0.4 });
      seen.observe(usage);
    }
  }

  // ───────── Démo ─────────

  const root = $('#demo');
  if (!root) return;

  const TEXT = {
    en: {
      placeholder: 'Try "add a dark mode"',
      s1_u: 'Add a search by product name, with tests.',
      s1_a1: 'I\'ll look at how the catalogue is loaded, then add the search.',
      s1_a2: 'Search is live on the product list: it matches names, ignores case and is covered by 14 tests.',
      s2_u: 'Card payments fail when the amount has decimals. Fix it.',
      s2_a1: 'Found it: the amount is rounded before it is converted to cents. I\'m fixing the conversion.',
      s2_a2: 'Fixed. 19.99 is now charged as 1999 cents, and the payment tests pass.',
      s3_u: 'Let people share a trip with a link.',
      s3_a1: 'I\'ll add a share token to trips, a public page and a copy-link button.',
      s3_a2: 'Every trip now has a share link. The public page is read-only.',
      s4_u: 'Add an RSS feed.',
      s4_a1: 'I\'ll add a route that builds the feed from the published posts.',
      s4_a2: 'The feed is at /feed.xml, with the 12 latest posts.',
      reply_a1: 'On it. I\'m reading the project first.',
      reply_a2: 'That\'s where the demo stops: nothing ran here. In Zarp, your own agent would be doing this work right now.',
      toast_url: 'In Zarp, this opens {url} in your browser.',
      toast_wt: 'New worktree, new branch: this agent works apart from the others.',
    },
    fr: {
      placeholder: 'Essayez « ajoute un mode sombre »',
      s1_u: 'Ajoute une recherche par nom de produit, avec les tests.',
      s1_a1: 'Je regarde comment le catalogue est chargé, puis j\'ajoute la recherche.',
      s1_a2: 'La recherche est en place sur la liste des produits : elle cherche dans les noms, ignore la casse et 14 tests la couvrent.',
      s2_u: 'Le paiement par carte échoue quand le montant a des décimales. Corrige ça.',
      s2_a1: 'Trouvé : le montant est arrondi avant d\'être converti en centimes. Je corrige la conversion.',
      s2_a2: 'Corrigé. 19,99 est maintenant débité 1999 centimes, et les tests de paiement passent.',
      s3_u: 'Permets de partager un voyage avec un lien.',
      s3_a1: 'J\'ajoute un jeton de partage aux voyages, une page publique et un bouton pour copier le lien.',
      s3_a2: 'Chaque voyage a maintenant son lien de partage. La page publique est en lecture seule.',
      s4_u: 'Ajoute un flux RSS.',
      s4_a1: 'J\'ajoute une route qui construit le flux à partir des articles publiés.',
      s4_a2: 'Le flux est sur /feed.xml, avec les 12 derniers articles.',
      reply_a1: 'C\'est parti. Je lis d\'abord le projet.',
      reply_a2: 'La démo s\'arrête là : rien n\'a tourné ici. Dans Zarp, votre agent ferait ce travail en ce moment.',
      toast_url: 'Dans Zarp, ceci ouvre {url} dans votre navigateur.',
      toast_wt: 'Nouveau worktree, nouvelle branche : cet agent travaille à l\'écart des autres.',
    },
    es: {
      placeholder: 'Prueba «añade un modo oscuro»',
      s1_u: 'Añade una búsqueda por nombre de producto, con tests.',
      s1_a1: 'Miro cómo se carga el catálogo y después añado la búsqueda.',
      s1_a2: 'La búsqueda ya funciona en la lista de productos: busca en los nombres, ignora mayúsculas y tiene 14 tests.',
      s2_u: 'El pago con tarjeta falla cuando el importe tiene decimales. Arréglalo.',
      s2_a1: 'Encontrado: el importe se redondea antes de convertirse a céntimos. Corrijo la conversión.',
      s2_a2: 'Arreglado. 19,99 ahora se cobra como 1999 céntimos, y los tests de pago pasan.',
      s3_u: 'Permite compartir un viaje con un enlace.',
      s3_a1: 'Añado un token para compartir los viajes, una página pública y un botón para copiar el enlace.',
      s3_a2: 'Cada viaje tiene ahora su enlace para compartir. La página pública es de solo lectura.',
      s4_u: 'Añade un feed RSS.',
      s4_a1: 'Añado una ruta que genera el feed a partir de los artículos publicados.',
      s4_a2: 'El feed está en /feed.xml, con los 12 últimos artículos.',
      reply_a1: 'Vamos. Primero leo el proyecto.',
      reply_a2: 'La demo termina aquí: no se ha ejecutado nada. En Zarp, tu agente estaría haciendo este trabajo ahora mismo.',
      toast_url: 'En Zarp, esto abre {url} en tu navegador.',
      toast_wt: 'Nuevo worktree, nueva rama: este agente trabaja aparte de los demás.',
    },
  };
  const T = TEXT[lang] || TEXT.en;

  const CLAUDE_CMD = 'claude --dangerously-skip-permissions';
  const CLAUDE_KEYS = isWindows ? 'Ctrl+Shift+↵' : '⌘⇧↵';
  const STATE = {
    needs: ['Needs you', '#ff0082'], working: ['Working', '#b59cff'], done: ['Done', '#3fbf8a'],
    pending: ['Inactive', '#8e8e93'],
  };
  // L'ordre des lignes dans chaque section du panneau.
  const RANK = { needs: 0, working: 1, done: 2, pending: 3, shell: 4, launcher: 5 };
  const STEP_MS = { u: 0, a: 3800, t: 3200, d: 600, ask: 2600, end: 2200 };
  // Sans visiteur aux commandes, la démo repart du début une fois toutes les sessions au repos.
  const LOOP_AFTER_MS = 14000;

  const scripts = {
    storefront: () => [
      { k: 'u', text: T.s1_u },
      { k: 'a', text: T.s1_a1 },
      { k: 't', tool: 'Read', arg: 'src/catalog/products.ts', out: 'Read 96 lines' },
      { k: 't', tool: 'Write', arg: 'src/search/searchProducts.ts', out: 'Wrote 5 lines' },
      { k: 'd', rows: [
        ['add', '1 + export function searchProducts(products: Product[], query: string) {'],
        ['add', '2 +   const q = query.trim().toLowerCase();'],
        ['add', '3 +   if (!q) return products;'],
        ['add', '4 +   return products.filter((p) => p.name.toLowerCase().includes(q));'],
        ['add', '5 + }'],
      ] },
      { k: 't', tool: 'Update', arg: 'src/components/SearchBar.tsx', out: 'Added 31 lines' },
      { k: 't', tool: 'Bash', arg: 'npm test -- search', out: '✓ 14 tests passed (2.1s)' },
      { k: 'a', text: T.s1_a2 },
      { k: 'end' },
    ],
    checkout: () => [
      { k: 'u', text: T.s2_u },
      { k: 'a', text: T.s2_a1 },
      { k: 't', tool: 'Read', arg: 'src/payments/amount.ts', out: 'Read 41 lines' },
      { k: 't', tool: 'Update', arg: 'src/payments/amount.ts', out: 'Updated 1 line' },
      { k: 'd', rows: [
        ['ctx', '11   export function toCents(amount: number) {'],
        ['del', '12 -   return Math.round(amount) * 100;'],
        ['add', '12 +   return Math.round(amount * 100);'],
        ['ctx', '13   }'],
      ] },
      { k: 'ask', cmd: 'npm run test:payments', out: '✓ 9 tests passed (1.4s)' },
      { k: 'a', text: T.s2_a2 },
      { k: 'end' },
    ],
    travel: () => [
      { k: 'u', text: T.s3_u },
      { k: 'a', text: T.s3_a1 },
      { k: 't', tool: 'Read', arg: 'prisma/schema.prisma', out: 'Read 58 lines' },
      { k: 't', tool: 'Update', arg: 'prisma/schema.prisma', out: 'Added 1 line' },
      { k: 'd', rows: [['ctx', '23     title      String'], ['add', '24 +   shareToken String? @unique'], ['ctx', '25     days       Day[]']] },
      { k: 't', tool: 'Bash', arg: 'npx prisma migrate dev --name share-token', out: 'Applied migration 20261129_share_token' },
      { k: 't', tool: 'Write', arg: 'app/trips/shared/[token]/page.tsx', out: 'Wrote 47 lines' },
      { k: 't', tool: 'Update', arg: 'app/trips/[id]/ShareButton.tsx', out: 'Added 22 lines' },
      { k: 't', tool: 'Bash', arg: 'npm run lint && npm test', out: '✓ 31 tests passed (4.8s)' },
      { k: 'a', text: T.s3_a2 },
      { k: 'end' },
    ],
    blog: () => [
      { k: 'u', text: T.s4_u },
      { k: 'a', text: T.s4_a1 },
      { k: 't', tool: 'Write', arg: 'app/feed.xml/route.ts', out: 'Wrote 38 lines' },
      { k: 't', tool: 'Bash', arg: 'curl -sI localhost:3000/feed.xml', out: 'HTTP/1.1 200 OK · application/rss+xml' },
      { k: 'a', text: T.s4_a2 },
      { k: 'end' },
    ],
    reply: () => [
      { k: 'a', text: T.reply_a1 },
      { k: 't', tool: 'Read', arg: 'README.md', out: 'Read 52 lines' },
      { k: 't', tool: 'Bash', arg: 'git log --oneline -5', out: '5 commits' },
      { k: 'a', text: T.reply_a2 },
      { k: 'end' },
    ],
  };

  const recents = [
    ['online-store', '~/dev/online-store', 'now'], ['travel-planner', '~/dev/travel-planner', '12m'],
    ['blog', '~/dev/blog', '3h'], ['recipe-app', '~/dev/recipe-app', '5h'],
    ['weather-widget', '~/dev/weather-widget', '2d'], ['portfolio', '~/dev/portfolio', '4d'],
    ['budget-tracker', '~/dev/budget-tracker', '1w'], ['todo-list', '~/dev/todo-list', '3w'],
  ].map(([name, path, age]) => ({ name, path, age }));

  let projects, sessions, cur, nextId, usage5, usageWeek, launchSel;
  let touched = false;
  let idleMs = 0;
  let userPaused = reduceMotion.matches;
  let visible = true;
  let toastTimer = 0;

  function claudeSession(over) {
    return Object.assign({
      id: 's' + nextId++, kind: 'claude', branch: 'main', model: 'Fable 5.2', mode: 'bypass', cmd: CLAUDE_CMD, pinned: false,
      status: 'pending', script: [], pos: 0, due: 0, lines: [], ask: null, ctx: 0, cost: 0,
      workMs: 0, sinceMs: 0, unread: false, draft: '',
    }, over);
  }

  function seed() {
    nextId = 1;
    idleMs = 0;
    usage5 = 49;
    usageWeek = 28;
    launchSel = 0;
    projects = [
      { emoji: '🛒', name: 'Online Store', path: '~/dev/online-store', url: 'localhost:3000', collapsed: narrow.matches, apps: [
        { emoji: '🛍️', name: 'storefront' }, { emoji: '💳', name: 'checkout-api' }, { emoji: '📱', name: 'mobile-app' },
      ] },
      { emoji: '✈️', name: 'Travel Planner', path: '~/dev/travel-planner', url: 'localhost:5173', collapsed: true, apps: [
        { emoji: '🗺️', name: 'web' }, { emoji: '⚙️', name: 'api' },
      ] },
    ];
    const storefront = claudeSession({
      name: 'storefront', path: '~/dev/online-store/storefront', branch: 'feat/search', pinned: true,
      status: 'working', script: scripts.storefront(), ctx: 11, cost: 1.42, workMs: 38000, sinceMs: 38000,
    });
    const checkout = claudeSession({
      name: 'checkout-api', path: '~/dev/online-store/checkout-api', branch: 'fix/card-amount', model: 'Opus 5.5',
      mode: 'accept', cmd: 'claude', pinned: true, status: 'working', script: scripts.checkout(), ctx: 27, cost: 3.86,
      workMs: 21000, sinceMs: 21000,
    });
    const travel = claudeSession({
      name: 'travel-planner', path: '~/dev/travel-planner', branch: 'feat/share-trip', model: 'Sonnet 5.5',
      status: 'working', script: scripts.travel(), ctx: 6, cost: 0.31, workMs: 9000, sinceMs: 9000,
    });
    const blog = claudeSession({
      name: 'blog', path: '~/dev/blog', model: 'Haiku 5.5', status: 'working', script: scripts.blog(),
      ctx: 17, cost: 0.22, workMs: 76000,
    });
    const recipe = {
      id: 's' + nextId++, kind: 'shell', name: 'recipe-app', path: '~/dev/recipe-app', branch: 'main', pinned: false,
      status: 'shell', cmd: 'git status', sinceMs: 0, draft: '',
      lines: ['<div class="zw-out">On branch main\nYour branch is up to date with \'origin/main\'.\n\nnothing to commit, working tree clean</div>'],
    };
    sessions = [storefront, checkout, travel, blog, recipe];
    cur = storefront;
    prime(storefront, 3);
    prime(checkout, 2);
    prime(travel, 1);
    prime(blog, blog.script.length);
    blog.unread = false;
    blog.sinceMs = 126000;
  }

  // ───────── Avancement des sessions ─────────

  function prime(s, steps) {
    for (let i = 0; i < steps && s.pos < s.script.length; i++) advance(s, true);
  }

  function advance(s, quiet) {
    const step = s.script[s.pos++];
    if (!step) return;
    if (step.k === 'u') {
      s.lines.push(`<div class="zw-user"><span class="chev">❯</span>${esc(step.text)}</div>`);
    } else if (step.k === 'a') {
      s.lines.push(`<div class="zw-line"><span>⏺</span><span>${esc(step.text)}</span></div>`);
    } else if (step.k === 't') {
      s.lines.push(toolLine(step.tool, step.arg) + `<div class="zw-sub">⎿  ${esc(step.out)}</div>`);
    } else if (step.k === 'd') {
      s.lines.push(step.rows.map(([cls, row]) => `<div class="zw-diff ${cls}">${esc(row)}</div>`).join(''));
    } else if (step.k === 'ask') {
      s.lines.push(toolLine('Bash', step.cmd));
      s.ask = step;
      setStatus(s, 'needs');
    } else if (step.k === 'end') {
      setStatus(s, 'done');
      s.unread = s !== cur;
    }
    if (!quiet && step.k !== 'd' && step.k !== 'end' && step.k !== 'u') {
      s.ctx += 1;
      s.cost += step.k === 't' ? 0.11 : 0.07;
    }
    const next = s.script[s.pos];
    if (next) s.due = STEP_MS[next.k] + ((s.pos * 370) % 900);
  }

  const toolLine = (tool, arg) => `<div class="zw-line"><span class="ok">⏺</span><span><b>${esc(tool)}</b>(${esc(arg)})</span></div>`;

  function setStatus(s, status) {
    if (s.status === status) return;
    s.status = status;
    s.sinceMs = 0;
    if (status === 'working') s.workMs = 0;
  }

  function tick(dt) {
    let changed = false;
    let working = 0;
    sessions.forEach((s) => {
      s.sinceMs += dt;
      if (s.status !== 'working') return;
      working++;
      s.workMs += dt;
      s.due -= dt;
      if (s.due > 0) return;
      const before = s.status;
      advance(s);
      if (s === cur) renderBody();
      if (s.status !== before) changed = true;
    });
    if (working) {
      const five = Math.floor(usage5);
      usage5 = Math.min(96, usage5 + working * dt / 22000);
      usageWeek = Math.min(96, usageWeek + working * dt / 90000);
      if (Math.floor(usage5) !== five) renderUsage();
    }
    idleMs = working ? 0 : idleMs + dt;
    if (!touched && idleMs >= LOOP_AFTER_MS) { seed(); renderAll(); return; }
    if (changed) { renderSide(); renderInput(); }
    renderHead();
    renderThink();
  }

  // ───────── Rendu ─────────

  root.innerHTML = `
    <aside class="zw-side" aria-label="Projects and sessions">
      <div class="zw-lights"><span></span><span></span><span></span>${icon('panel')}</div>
      <div class="zw-brand"><img src="/assets/zarp-icon-180.png" alt="" width="32" height="32"><div><strong>Zarp</strong><span class="zw-count"></span></div></div>
      <div class="zw-list"></div>
      <div class="zw-foot">
        <button type="button" class="zw-add" aria-label="New session">${icon('plus')}</button>
        <div class="zw-usage" tabindex="0"></div>
        <div class="zw-card" role="tooltip"></div>
      </div>
    </aside>
    <section class="zw-term" aria-label="Terminal">
      <div class="zw-head"></div>
      <div class="zw-body" aria-live="off"></div>
      <div class="zw-launch" hidden></div>
      <div class="zw-inputwrap">
        <div class="zw-input">
          <span>❯</span>
          <input type="text" autocomplete="off" autocapitalize="off" spellcheck="false" aria-label="Message to the agent" placeholder="${esc(T.placeholder)}">
          <button type="button" class="zw-icon zw-stop" aria-label="Stop the agent" title="Stop (esc)" hidden>${icon('stop', 'fill')}</button>
          <button type="button" class="zw-icon zw-trash" aria-label="Clear the message" title="Clear">${icon('trash')}</button>
        </div>
        <div class="zw-mode"></div>
      </div>
      <div class="zw-toast" role="status" hidden></div>
    </section>`;

  const el = {
    list: $('.zw-list', root), count: $('.zw-count', root), usage: $('.zw-usage', root), card: $('.zw-card', root),
    head: $('.zw-head', root), body: $('.zw-body', root), launch: $('.zw-launch', root),
    inputwrap: $('.zw-inputwrap', root), input: $('.zw-input input', root), stop: $('.zw-stop', root),
    mode: $('.zw-mode', root), toast: $('.zw-toast', root),
  };

  function statusIcon(s) {
    if (s.status === 'working') return '<span class="zw-ring working"></span>';
    if (s.status === 'needs') return '<span class="zw-needs"></span>';
    if (s.status === 'done') return icon('check', 'zw-tick' + (s.unread ? ' unread' : ''));
    if (s.status === 'pending') return '<span class="zw-ring"></span>';
    return '';
  }

  function sessionRow(s) {
    const label = STATE[s.status] ? `, ${STATE[s.status][0]}` : '';
    return `<div class="zw-row${s === cur ? ' is-selected' : ''}" role="button" tabindex="0" data-s="${s.id}" aria-label="${esc(s.name)}${label}">
      <span class="zw-name">${esc(s.name)}</span><span class="zw-st">${statusIcon(s)}</span></div>`;
  }

  function renderSide() {
    const isOpen = (path) => sessions.some((s) => s.path === path);
    let html = `<div class="zw-sec">Projects <span>${projects.length}</span></div>`;
    projects.forEach((p, i) => {
      const hover = `<span class="zw-hover">
        <span class="zw-chip" role="button" tabindex="0" data-wt="${i}" title="New worktree with Claude" aria-label="New worktree with Claude">${icon('branch')}</span>
        <span class="zw-chip" role="button" tabindex="0" data-url="${i}" title="Open ${p.url}" aria-label="Open ${p.url}">${icon('play', 'fill')}</span></span>`;
      html += `<div class="zw-row${isOpen(p.path) ? ' is-open' : ''}" role="button" tabindex="0" data-proj="${i}">
        <span class="zw-chip" role="button" tabindex="0" data-fold="${i}" aria-expanded="${!p.collapsed}" aria-label="${p.collapsed ? 'Expand' : 'Collapse'} ${p.name}">${icon(p.collapsed ? 'chevron-right' : 'chevron-down')}</span>
        <span class="zw-emoji">${p.emoji}</span><span class="zw-name">${p.name}</span>${hover}${isOpen(p.path) ? '<span class="zw-open-dot"></span>' : ''}</div>`;
      if (!p.collapsed) {
        p.apps.forEach((a, j) => {
          const open = isOpen(`${p.path}/${a.name}`);
          html += `<div class="zw-row is-app${open ? ' is-open' : ''}" role="button" tabindex="0" data-app="${i}:${j}" title="Open with Claude">
            <span class="zw-emoji">${a.emoji}</span><span class="zw-name">${a.name}</span>${open ? '<span class="zw-open-dot"></span>' : ''}</div>`;
        });
      }
    });
    const byState = (list) => list.map((s, i) => [s, i]).sort((a, b) => RANK[a[0].status] - RANK[b[0].status] || a[1] - b[1]).map(([s]) => s);
    const pinned = byState(sessions.filter((s) => s.pinned));
    const others = byState(sessions.filter((s) => !s.pinned));
    html += '<div class="zw-div"></div>';
    if (pinned.length) {
      html += `<div class="zw-sec">Pinned <span>${pinned.length}</span></div>${pinned.map(sessionRow).join('')}<div class="zw-div"></div>`;
    }
    html += others.map(sessionRow).join('');
    el.list.innerHTML = html;
    const agents = sessions.filter((s) => s.kind === 'claude');
    const working = agents.filter((s) => s.status === 'working').length;
    const needs = agents.filter((s) => s.status === 'needs').length;
    el.count.textContent = `${agents.length} agent${agents.length === 1 ? '' : 's'} · ` + (needs ? `${needs} need${needs === 1 ? 's' : ''} you` : `${working} working`);
  }

  function renderUsage() {
    const five = Math.floor(usage5);
    const week = Math.floor(usageWeek);
    el.usage.innerHTML = `<strong>Claude</strong>
      <div class="zw-gauge"><span>5 h</span><i><b style="width:${five}%"></b></i><span>${five}%</span></div>
      <div class="zw-gauge"><span>Week</span><i><b style="width:${week}%"></b></i><span>${week}%</span></div>`;
    el.card.innerHTML = `<strong>Claude · Max plan</strong>
      <div><span>5-hour window</span><b>${five}% used</b></div><div><span>Resets in</span><b>2h 14m</b></div>
      <div><span>This week</span><b>${week}% used</b></div><div><span>Resets</span><b>Thursday</b></div>`;
  }

  const clock = (ms) => (ms < 60000 ? `${Math.floor(ms / 1000)}s` : `${Math.floor(ms / 60000)}m`);
  const longClock = (ms) => (ms < 60000 ? `${Math.floor(ms / 1000)}s` : `${Math.floor(ms / 60000)}m ${Math.floor(ms / 1000) % 60}s`);
  const seg = (cls, inner) => `<div class="zw-seg ${cls}">${inner}</div>`;

  function renderHead() {
    const s = cur;
    let html = seg('zw-seg-path', `${icon('folder')}<span>${esc(s.path)}</span>`);
    html += seg('zw-seg-branch', s.branch ? `${icon('branch')}<span>${esc(s.branch)}</span>` : '');
    if (s.kind === 'claude') {
      const [label, color] = STATE[s.status];
      html += seg('zw-seg-model', `${icon('sparkles')}${s.model}`);
      html += seg('zw-seg-badge', `${s.ctx}% · $${s.cost.toFixed(2)}`);
      html += seg('zw-seg-state', `<span class="zw-statedot" style="background:${color}"></span>${label}`);
      html += seg('zw-seg-time', `${icon('clock')}${clock(s.sinceMs)}`);
    }
    el.head.innerHTML = html;
  }

  function thinkHtml(s) {
    if (s.kind !== 'claude') return '';
    if (s.status === 'working') {
      const tokens = (s.workMs / 1000 * 0.047).toFixed(1);
      return `<div class="zw-think"><b class="zw-star">✻</b> Cogitating… <span>(${longClock(s.workMs)} · ↓ ${tokens}k tokens · esc to interrupt)</span></div>`;
    }
    if (s.status === 'done') return `<div class="zw-think done">✻ Cogitated for ${longClock(s.workMs)}</div>`;
    return '';
  }

  function renderThink() {
    const node = $('.zw-think', el.body);
    if (node && cur.status === 'working') node.outerHTML = thinkHtml(cur);
  }

  function renderBody() {
    const s = cur;
    const isLauncher = s.kind === 'launcher';
    el.body.hidden = isLauncher;
    el.launch.hidden = !isLauncher;
    if (isLauncher) return;
    const git = s.branch ? ` git:(${esc(s.branch)})` : '';
    let html = '';
    if (s.kind === 'claude' || s.cmd) {
      html += `<div class="zw-pathline">${esc(s.path)}${git}</div><div class="zw-cmd">${esc(s.cmd)}</div><div class="zw-hr"></div>`;
    }
    if (s.kind === 'claude') html += `<div class="zw-banner"><b>✻</b> Claude Code · ${s.model}<br>&nbsp;&nbsp;${esc(s.path)}</div>`;
    html += s.lines.join('');
    if (s.status === 'needs' && s.ask) {
      html += `<div class="zw-ask"><b>Bash command</b><p>${esc(s.ask.cmd)}</p><div>Do you want to proceed?</div>
        <button type="button" data-answer="yes">1. Yes</button>
        <button type="button" data-answer="no">2. No, and tell Claude what to do differently (esc)</button></div>`;
    }
    html += thinkHtml(s);
    if (s.kind === 'shell') {
      html += `<div class="zw-pathline" style="margin-top:14px">${esc(s.path)}${git}</div><div class="zw-shellprompt"><span class="zw-caret"></span></div>`;
    }
    el.body.innerHTML = html;
    el.body.scrollTop = el.body.scrollHeight;
  }

  function renderInput() {
    const s = cur;
    el.inputwrap.hidden = s.kind !== 'claude';
    el.stop.hidden = s.status !== 'working';
    el.mode.innerHTML = s.mode === 'accept'
      ? '⏵⏵ accept edits on <span>(shift+tab to cycle)</span>'
      : '⏵⏵ bypass permissions on <span>(shift+tab to cycle)</span>';
  }

  function renderAll() {
    renderSide();
    renderUsage();
    renderHead();
    renderBody();
    renderInput();
    if (cur.kind === 'launcher') renderLauncher(true);
  }

  // ───────── Actions ─────────

  function select(s, focus) {
    if (!s) return;
    cur.draft = el.input.value;
    cur = s;
    s.unread = false;
    el.input.value = s.draft || '';
    renderAll();
    if (focus && s.kind === 'claude') el.input.focus({ preventScroll: true });
  }

  function toast(text) {
    clearTimeout(toastTimer);
    el.toast.textContent = text;
    el.toast.hidden = false;
    toastTimer = setTimeout(() => { el.toast.hidden = true; }, 3200);
  }

  // Au plus douze sessions : au-delà, la plus ancienne ouverte par le visiteur laisse sa place.
  function add(s) {
    const extra = sessions.filter((x) => x.added);
    if (sessions.length >= 12 && extra.length) sessions.splice(sessions.indexOf(extra[0]), 1);
    s.added = true;
    sessions.push(s);
    return s;
  }

  const baseName = (path) => path.split('/').pop();

  function openShell(path, focus) {
    const found = sessions.find((s) => s.kind === 'shell' && s.path === path);
    select(found || add({ id: 's' + nextId++, kind: 'shell', name: baseName(path), path, branch: path === '~' ? '' : 'main', pinned: false, status: 'shell', lines: [], sinceMs: 0, draft: '' }), focus);
  }

  function openClaude(path, over) {
    const found = !over && sessions.find((s) => s.kind === 'claude' && s.path === path);
    select(found || add(claudeSession(Object.assign({ name: baseName(path), path }, over))), true);
  }

  function openLauncher() {
    const found = sessions.find((s) => s.kind === 'launcher');
    launchSel = 0;
    select(found || add({ id: 's' + nextId++, kind: 'launcher', name: 'New session', path: '~', branch: '', pinned: false, status: 'launcher', lines: [], sinceMs: 0, draft: '' }));
    const filter = $('.zw-filter', el.launch);
    filter.value = '';
    renderLauncher();
    filter.focus({ preventScroll: true });
  }

  function closeLauncher() {
    const i = sessions.findIndex((s) => s.kind === 'launcher');
    if (i < 0) return;
    const [gone] = sessions.splice(i, 1);
    if (cur === gone) cur = sessions[0];
  }

  function matches() {
    const q = ($('.zw-filter', el.launch).value || '').trim().toLowerCase();
    return recents.filter((r) => r.name.includes(q) || r.path.includes(q));
  }

  function renderLauncher(skeleton) {
    if (skeleton || !$('.zw-filter', el.launch)) {
      const keep = $('.zw-filter', el.launch) ? $('.zw-filter', el.launch).value : '';
      el.launch.innerHTML = `<h4>Open a recent project</h4>
        <input class="zw-filter" type="text" autocomplete="off" spellcheck="false" placeholder="Filter recent projects" aria-label="Filter recent projects">
        <div class="zw-repos" role="listbox" aria-label="Recent projects"></div>
        <div class="zw-keys">↑ ↓ choose · ↵ open · ${CLAUDE_KEYS} open with Claude · esc plain shell</div>`;
      $('.zw-filter', el.launch).value = keep;
    }
    const list = matches();
    launchSel = Math.max(0, Math.min(launchSel, list.length - 1));
    $('.zw-repos', el.launch).innerHTML = list.length
      ? list.map((r, i) => `<div class="zw-repo${i === launchSel ? ' is-selected' : ''}" role="option" aria-selected="${i === launchSel}" data-repo="${i}">
          ${icon('folder')}<strong>${r.name}</strong><em>${r.path}</em>
          <span class="zw-claude" role="button" data-claude="${i}">Claude&nbsp;&nbsp;${CLAUDE_KEYS}</span><small>${r.age}</small></div>`).join('')
      : '<div class="zw-empty">No project matches.</div>';
  }

  function openRepo(i, withClaude) {
    const repo = matches()[i];
    if (!repo) return;
    closeLauncher();
    if (withClaude) openClaude(repo.path); else openShell(repo.path);
  }

  function send() {
    const text = el.input.value.trim();
    const s = cur;
    if (!text || s.kind !== 'claude') return;
    el.input.value = '';
    s.draft = '';
    s.ask = null;
    s.lines.push(`<div class="zw-user"><span class="chev">❯</span>${esc(text)}</div>`);
    s.script = s.script.slice(0, s.pos).concat(scripts.reply());
    s.due = 1400;
    setStatus(s, 'working');
    renderAll();
  }

  function interrupt() {
    const s = cur;
    if (s.status !== 'working' && s.status !== 'needs') return;
    s.ask = null;
    s.pos = s.script.length;
    s.lines.push('<div class="zw-sub">⎿  Interrupted · What should Claude do instead?</div>');
    setStatus(s, 'pending');
    renderAll();
  }

  function answer(yes) {
    const s = cur;
    if (!s.ask) return;
    if (!yes) { interrupt(); return; }
    s.lines.push(`<div class="zw-sub">⎿  ${esc(s.ask.out)}</div>`);
    s.ask = null;
    s.due = 1800;
    setStatus(s, 'working');
    renderAll();
  }

  // ───────── Événements ─────────

  root.addEventListener('pointerdown', () => { touched = true; });
  root.addEventListener('keydown', () => { touched = true; });

  root.addEventListener('click', (e) => {
    const hit = (attr) => { const n = e.target.closest(`[${attr}]`); return n && root.contains(n) ? n : null; };
    let n;
    if ((n = hit('data-fold'))) {
      const p = projects[+n.dataset.fold];
      p.collapsed = !p.collapsed;
      renderSide();
    } else if ((n = hit('data-wt'))) {
      const p = projects[+n.dataset.wt];
      const repo = baseName(p.path);
      openClaude(`~/.zarp/worktrees/${repo}/new-idea`, { name: repo, branch: 'new-idea' });
      toast(T.toast_wt);
    } else if ((n = hit('data-url'))) {
      toast(T.toast_url.replace('{url}', projects[+n.dataset.url].url));
    } else if ((n = hit('data-app'))) {
      const [i, j] = n.dataset.app.split(':');
      openClaude(`${projects[+i].path}/${projects[+i].apps[+j].name}`);
    } else if ((n = hit('data-proj'))) {
      openShell(projects[+n.dataset.proj].path);
    } else if ((n = hit('data-s'))) {
      select(sessions.find((s) => s.id === n.dataset.s), true);
    } else if ((n = hit('data-claude'))) {
      openRepo(+n.dataset.claude, true);
    } else if ((n = hit('data-repo'))) {
      openRepo(+n.dataset.repo, false);
    } else if ((n = hit('data-answer'))) {
      answer(n.dataset.answer === 'yes');
    } else if (e.target.closest('.zw-add')) {
      openLauncher();
    } else if (e.target.closest('.zw-trash')) {
      el.input.value = '';
      el.input.focus({ preventScroll: true });
    } else if (e.target.closest('.zw-stop')) {
      interrupt();
    } else if (e.target.closest('.zw-body') && cur.kind === 'claude' && !String(getSelection())) {
      el.input.focus({ preventScroll: true });
    }
  });

  // Les lignes du panneau sont des div (elles contiennent des puces cliquables) : Entrée et Espace les activent.
  root.addEventListener('keydown', (e) => {
    if ((e.key === 'Enter' || e.key === ' ') && e.target.matches('[role="button"]')) {
      e.preventDefault();
      e.target.click();
    }
  });

  el.input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') send();
    else if (e.key === 'Escape') interrupt();
  });

  el.launch.addEventListener('input', () => { launchSel = 0; renderLauncher(); });
  el.launch.addEventListener('mousemove', (e) => {
    const row = e.target.closest('[data-repo]');
    if (!row || +row.dataset.repo === launchSel) return;
    launchSel = +row.dataset.repo;
    el.launch.querySelectorAll('.zw-repo').forEach((r, i) => {
      r.classList.toggle('is-selected', i === launchSel);
      r.setAttribute('aria-selected', String(i === launchSel));
    });
  });
  el.launch.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      launchSel += e.key === 'ArrowDown' ? 1 : -1;
      renderLauncher();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      openRepo(launchSel, (e.metaKey || e.ctrlKey) && e.shiftKey);
    } else if (e.key === 'Escape') {
      closeLauncher();
      openShell('~');
    }
  });

  // ───────── Lecture, pause, reprise ─────────

  const toggle = $('#demo-toggle');
  function renderToggle() {
    if (toggle) {
      toggle.setAttribute('aria-pressed', String(!userPaused));
      $('span', toggle).textContent = userPaused ? toggle.dataset.play : toggle.dataset.pause;
      $('use', toggle).setAttribute('href', userPaused ? '#i-play' : '#i-pause');
    }
    root.classList.toggle('is-paused', userPaused);
  }
  if (toggle) toggle.addEventListener('click', () => { userPaused = !userPaused; renderToggle(); });
  const replay = $('#demo-replay');
  if (replay) replay.addEventListener('click', () => { seed(); el.input.value = ''; touched = false; userPaused = false; renderToggle(); renderAll(); });
  const heroPlay = $('#hero-play');
  if (heroPlay) heroPlay.addEventListener('click', () => { userPaused = false; renderToggle(); });
  const seeAttention = $('#see-attention');
  if (seeAttention) seeAttention.addEventListener('click', () => {
    select(sessions.find((s) => s.status === 'needs') || sessions.find((s) => s.name === 'checkout-api') || cur);
    $('#demo-section').scrollIntoView({ behavior: reduceMotion.matches ? 'auto' : 'smooth', block: 'start' });
  });

  if ('IntersectionObserver' in window) {
    new IntersectionObserver((entries) => { visible = entries[0].isIntersecting; }, { threshold: 0.1 }).observe(root);
  }

  seed();
  renderToggle();
  renderAll();
  const TICK = 250;
  setInterval(() => { if (!userPaused && visible && !document.hidden) tick(TICK); }, TICK);
})();
