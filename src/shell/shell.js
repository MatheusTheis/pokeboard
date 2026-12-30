// Interface do board: contas e ações na barra do topo, cabeçalho fino em cada painel.
const COLORS = ['var(--c0)', 'var(--c1)', 'var(--c2)', 'var(--c3)'];
const $ = s => document.querySelector(s);
let current = null;

// A barra pode ter mais controles que a largura da janela; roda do mouse navega até os ocultos.
$('#accounts').addEventListener('wheel', e => {
  const nav = e.currentTarget;
  if (nav.scrollWidth <= nav.clientWidth || !e.deltaY) return;
  nav.scrollLeft += e.deltaY;
  e.preventDefault(); e.stopPropagation();
}, { passive: false });
$('.topbar').addEventListener('wheel', e => {
  const bar = e.currentTarget;
  if (bar.scrollWidth <= bar.clientWidth || !e.deltaY) return;
  bar.scrollLeft += e.deltaY;
  e.preventDefault();
}, { passive: false });

function esc(s) { return String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c])); }

function renderAccounts(state) {
  const nav = $('#accounts');
  nav.innerHTML = '';
  state.accountSlots.forEach((slot, i) => {
    const a = state.accounts[slot];
    const b = document.createElement('button');
    b.className = 'acc';
    b.title = `${a.name}: ampliar (Ctrl+${slot + 1}) · botão direito para fechar aba`;
    b.setAttribute('aria-current', String(state.layout === 'focus' && state.focus === i));
    b.innerHTML = `<span class="dot" style="background:${COLORS[slot]}"></span><span class="name">${esc(a.name)}</span><span class="key">${slot + 1}</span>`;
    b.onclick = () => board.focus(i);
    b.oncontextmenu = e => { e.preventDefault(); board.accountMenu(slot); };
    b.ondblclick = e => { e.preventDefault(); startRename(b, i, a.name); };
    nav.append(b);
  });
  const add = $('#btnAddAccount');
  add.disabled = state.accountCount >= 4;
  add.title = add.disabled ? 'Limite de 4 contas atingido' : 'Reabrir uma conta livre';
  document.querySelectorAll('[data-layout]').forEach(btn =>
    btn.setAttribute('aria-pressed', String(btn.dataset.layout === state.layout)));
  // "Original" pressionado = design original do jogo (visual PokeBoard desligado).
  $('#btnSkin').setAttribute('aria-pressed', String(state.skin === false));
  const fps = state.prefs?.fps || 0;
  $('#btnFps').textContent = fps ? `${fps} fps` : '60 fps';
  $('#btnFps').setAttribute('aria-pressed', String(!!fps));
}

function startRename(btn, i, name) {
  const span = btn.querySelector('.name');
  const input = document.createElement('input');
  input.className = 'pr-input';
  input.value = name; input.maxLength = 24;
  input.setAttribute('aria-label', 'Nome da conta');
  span.replaceWith(input); input.focus(); input.select();
  let finished = false;
  const done = ok => { if (finished) return; finished = true; if (ok) board.rename(i, input.value); else renderAccounts(current); };
  input.onkeydown = e => { if (e.key === 'Enter') done(true); if (e.key === 'Escape') done(false); e.stopPropagation(); };
  input.onblur = () => done(true);
  input.onclick = e => e.stopPropagation();
}

// Ícones simples (docs/design-system.md: glifos, sem emoji): ⤢ ampliar, ▦ grade, ↻ recarregar, ⌕ inspecionar.
function renderCells({ cells, state }) {
  const box = $('#cells');
  box.innerHTML = '';
  cells.forEach((c, i) => {
    if (!c.visible) return;
    const h = document.createElement('div');
    h.className = 'cell-head';
    Object.assign(h.style, { left: c.x + 'px', top: c.y + 'px', width: c.w + 'px' });
    const pct = `${Math.round(c.zoom * 100)}%`;
    const zoomTip = c.autoZoom ? `Zoom automático (${pct}), ajustado ao tamanho do painel` : `Zoom ${pct} ajustado à mão. Clique para voltar ao automático`;
    const layoutBtn = state.layout === 'grid'
      ? `<button class="ico" data-a="focus" title="Ampliar esta conta (Ctrl+${c.slot + 1})" aria-label="Ampliar esta conta">⤢</button>`
      : `<button class="ico" data-a="grid" title="Voltar à tela dividida (Ctrl+0)" aria-label="Voltar à tela dividida">▦</button>`;
    h.innerHTML = `<span class="dot" style="background:${COLORS[c.slot]}"></span><span class="name">${esc(state.accounts[c.slot].name)}</span>
      <span class="zoom" role="group" aria-label="Zoom do painel">
        <button class="ico" data-a="zoom-out" aria-label="Diminuir zoom" title="Diminuir zoom (Ctrl+-)">−</button>
        <button class="ico zoom-val${c.autoZoom ? ' is-auto' : ''}" data-a="zoom-auto" aria-label="${zoomTip}" title="${zoomTip}">${pct}</button>
        <button class="ico" data-a="zoom-in" aria-label="Aumentar zoom" title="Aumentar zoom (Ctrl+=)">+</button>
      </span>
      <span class="ram" data-ram="${i}"></span>
      ${layoutBtn}
      <button class="ico" data-a="reload" title="Recarregar este painel" aria-label="Recarregar este painel">↻</button>
      <button class="ico" data-a="devtools" title="Inspecionar elementos (DevTools)" aria-label="Inspecionar elementos">⌕</button>`;
    h.onclick = e => {
      const a = e.target.closest('[data-a]')?.dataset.a; if (!a) return;
      if (a === 'focus') board.focus(i);
      if (a === 'grid') board.setLayout('grid');
      if (a === 'reload') board.reload(i);
      if (a === 'devtools') board.devtools(i);
      if (a === 'zoom-in') board.zoom(i, 'in');
      if (a === 'zoom-out') board.zoom(i, 'out');
      if (a === 'zoom-auto') board.zoom(i, 'auto');
    };
    box.append(h);
  });
  showMetrics();
}

// Medidor de memória: GPU e total na barra vermelha, cada conta no cabeçalho dela. Amarelo quando passa do limite.
const RAM_WARN = { panel: 1500, gpu: 2000 };
let metrics = null;
const gb = mb => (mb >= 1000 ? `${(mb / 1024).toFixed(1).replace('.', ',')} GB` : `${mb} MB`);
function showMetrics() {
  if (!metrics) return;
  const top = $('#ram');
  top.textContent = `GPU ${gb(metrics.gpu.mb)} · Total ${gb(metrics.total)}`;
  top.classList.toggle('is-high', metrics.gpu.mb > RAM_WARN.gpu);
  document.querySelectorAll('[data-ram]').forEach(el => {
    const p = metrics.panels[+el.dataset.ram];
    if (!p) return;
    el.textContent = gb(p.mb);
    el.title = `Memória desta conta: ${p.mb} MB em uso${p.priv ? ` (${p.priv} MB reservados)` : ''}`;
    el.classList.toggle('is-high', p.mb > RAM_WARN.panel);
  });
}
board.onMetrics(m => { metrics = m; showMetrics(); });

let afkCells = [];
const afkStatuses = new Map();
function renderAfk() {
  const controls = $('#afkControls'), menu = $('#afkMenu'), locks = $('#afkLocks');
  controls.replaceChildren(); menu.replaceChildren(); locks.replaceChildren();
  if (afkStatuses.size) {
    const toggle = document.createElement('button');
    toggle.className = 'pr-btn pr-btn--secondary';
    toggle.textContent = `AFK ${afkStatuses.size} conta${afkStatuses.size === 1 ? '' : 's'} ▾`;
    toggle.title = 'Ver e encerrar o AFK de cada conta';
    toggle.onclick = () => { menu.hidden = !menu.hidden; };
    controls.append(toggle);
  } else menu.hidden = true;
  for (const [i, message] of [...afkStatuses].sort(([a], [b]) => a - b)) {
    const chip = document.createElement('button');
    chip.className = 'pr-btn pr-btn--secondary';
    chip.textContent = `AFK ${i + 1} · Encerrar`;
    chip.title = `Encerrar somente o AFK da conta ${i + 1}`;
    chip.onclick = () => board.stopAfk(i);
    menu.append(chip);
    const cell = afkCells.find(c => c.slot === i);
    if (!cell?.afkSlot) continue;
    const lock = document.createElement('div');
    lock.className = 'afk-lock';
    lock.setAttribute('role', 'region');
    lock.setAttribute('aria-label', `Modo AFK da conta ${i + 1}`);
    Object.assign(lock.style, {
      left: cell.x + 'px', top: cell.y + 'px', width: cell.w + 'px', height: cell.h + 'px',
    });
    lock.innerHTML = '<div class="afk-card"><span class="afk-led" aria-hidden="true"></span><h2>MODO AFK</h2><p class="afk-account"></p><p class="afk-status" role="status"></p><p class="afk-hint">Só esta conta está bloqueada e sem desenho.</p><button class="pr-btn afk-stop">Desbloquear esta conta</button></div>';
    lock.querySelector('.afk-account').textContent = `Conta ${i + 1}`;
    lock.querySelector('.afk-status').textContent = message;
    lock.querySelector('.afk-stop').onclick = () => board.stopAfk(i);
    locks.append(lock);
  }
}
document.addEventListener('click', e => {
  if (!e.target.closest('#afkMenu, #afkControls')) $('#afkMenu').hidden = true;
});
document.addEventListener('keydown', e => { if (e.key === 'Escape') $('#afkMenu').hidden = true; });
board.onLayout(data => {
  current = data.state; renderAccounts(data.state); renderCells(data);
  afkCells = data.cells;
  renderAfk();
});
board.getState().then(s => { current = s; renderAccounts(s); });
document.querySelectorAll('[data-layout]').forEach(b => b.onclick = () => board.setLayout(b.dataset.layout));
$('#btnAddAccount').onclick = () => board.addAccount();
$('#btnPokeidle').onclick = () => board.showArea('pokeidle');
$('#btnReloadAll').onclick = () => board.reloadAll();
$('#btnSkin').onclick = () => board.setSkin(current?.skin === false);
$('#btnIv').onclick = () => board.openIv();
let afkNoticeTimer = 0;
board.onAfk(({ active, account, message }) => {
  if (active) afkStatuses.set(account, message || 'Acompanhando o nível…');
  else afkStatuses.delete(account);
  renderAfk();
  if (active) {
    $('#afkNotice').hidden = true;
  } else if (message) {
    const note = $('#afkNotice');
    note.textContent = `Conta ${account + 1} · AFK encerrado: ${message}`;
    note.hidden = false;
    clearTimeout(afkNoticeTimer);
    afkNoticeTimer = setTimeout(() => { note.hidden = true; }, 9000);
  }
});
// ---------- Rota de treino (PIW Tools) ----------
// Formulário compacto na própria barra (abaixo dela é o jogo). Vem preenchido com o Pokémon ativo da conta em foco;
// a lista sugere primeiro o time dela. "Abrir" mostra a janela de rota no painel da conta (route.js); "PIW Tools"
// abre a rota otimizada deles já no Pokémon (main.js).
const routeBox = $('#routeBox'), routeName = $('#routeName'), routeLevel = $('#routeLevel'), routeTarget = $('#routeTarget');
let routeParty = [], routeEvo = {};
let routeAccount = 0, routeSlot = 0;
const routeKey = slot => `pb:route:last:${slot}`;
const savedRoute = i => { try { return JSON.parse(localStorage.getItem(routeKey(i)) || 'null'); } catch { return null; } };
const rememberRoute = () => {
  const q = routeQuery();
  try { localStorage.setItem(routeKey(routeSlot), JSON.stringify(q)); } catch {}
  return q;
};
// Alvo sugerido: o nível da próxima evolução, se ainda não chegou nele; senão, +10.
const suggestTarget = (name, level) => (routeEvo[name] > level ? routeEvo[name] : level + 10);
function closeRoute() { routeBox.hidden = true; $('#btnRoute').setAttribute('aria-expanded', 'false'); }
$('#btnRoute').onclick = async () => {
  if (!routeBox.hidden) { closeRoute(); return; }
  routeBox.hidden = false;
  $('#btnRoute').setAttribute('aria-expanded', 'true');
  const info = await board.routeInfo().catch(() => null);
  routeAccount = info?.account ?? 0;
  routeSlot = current?.accountSlots?.[routeAccount] ?? routeAccount;
  routeParty = info?.party || [];
  routeEvo = info?.evo || {};
  const team = routeParty.map(p => `<option value="${esc(p.name)}">Lv.${p.level}${p.active ? ' · ativo' : ''}</option>`);
  const rest = (info?.names || []).filter(n => !routeParty.some(p => p.name === n)).map(n => `<option value="${esc(n)}"></option>`);
  $('#routeNames').innerHTML = team.concat(rest).join('');
  const previous = savedRoute(routeSlot);
  const act = routeParty.find(p => p.active) || routeParty[0];
  if (previous?.pokemon) {
    routeName.value = previous.pokemon;
    routeLevel.value = previous.level;
    routeTarget.value = previous.target;
    // O Pokémon da última rota ainda é o primeiro do time (o que está na hunt), talvez já evoluído: o nível salvo
    // ficou para trás, então vale a forma e o nível de agora.
    const hunter = routeParty[0], was = String(previous.pokemon).trim().toLowerCase();
    if (hunter && [hunter.name, ...(info?.from?.[hunter.name] || [])].some(n => n.toLowerCase() === was)) {
      routeName.value = hunter.name;
      routeLevel.value = hunter.level;
      if (!(Number(previous.target) > hunter.level)) routeTarget.value = suggestTarget(hunter.name, hunter.level);
    }
  } else if (act) { routeName.value = act.name; routeLevel.value = act.level; routeTarget.value = suggestTarget(act.name, act.level); }
  routeName.focus();
  routeName.select();
};
// Escolheu alguém do time: traz o nível dele.
routeName.addEventListener('change', () => {
  const p = routeParty.find(x => x.name.toLowerCase() === routeName.value.trim().toLowerCase());
  if (p) { routeLevel.value = p.level; routeTarget.value = suggestTarget(p.name, p.level); }
});
const routeQuery = () => ({ pokemon: routeName.value, level: routeLevel.value, target: routeTarget.value });
routeBox.addEventListener('submit', e => { e.preventDefault(); board.showRoute(rememberRoute()); closeRoute(); });
$('#routePiw').onclick = () => { if (routeBox.reportValidity()) { board.openRoute(rememberRoute()); closeRoute(); } };
routeBox.addEventListener('keydown', e => { if (e.key === 'Escape') closeRoute(); });

// Economia: sem limite → 30 → 20 → sem limite.
const FPS_STEPS = [0, 30, 20];
$('#btnFps').onclick = () => board.setFps(FPS_STEPS[(FPS_STEPS.indexOf(current?.prefs?.fps || 0) + 1) % FPS_STEPS.length]);
$('#btnTheme').onclick = () => board.openTheme();
