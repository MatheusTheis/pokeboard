// Barra e cabeçalhos da área Pokeidle.io. Só mostra o estado que o area.js manda e devolve os cliques.
const $ = s => document.querySelector(s);
const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
const color = slot => `var(--c${slot})`;
const PHASE = {
  abrindo: 'Abrindo…', login: 'Esperando o login', captcha: 'Confirme que você é humano', aviso: 'Há um aviso para você',
  tomada: 'Aberta em outro lugar', caiu: 'Reconectando…', falhou: 'Não abriu. Tentando de novo…',
};
const VISUAL = {
  auto: ['Tela: auto', 'automática: computador quando cabe, celular quando o painel é pequeno'],
  pc: ['Tela: PC', 'sempre a de computador'], celular: ['Tela: celular', 'sempre a de celular'],
};
let data = null, metrics = null, status = { list: [], attention: [], repeated: null }, renaming = false;

const summary = slot => status.list.find(([n]) => n === slot)?.[1];
const needsYou = slot => status.attention.includes(summary(slot)?.phase);
const situation = slot => {
  const s = summary(slot);
  if (!s) return PHASE.abrindo;
  return s.phase === 'jogando' ? [s.level ? `Nv ${s.level}` : '', s.where].filter(Boolean).join(' · ') : PHASE[s.phase] || '';
};
const nameOf = slot => data.names.find(([n]) => n === slot)?.[1] ?? '';
const dot = slot => { const d = el('span', { className: 'dot' }); d.style.background = color(slot); return d; };

function renderBar() {
  const { state } = data;
  if (!renaming) {
    $('#accounts').replaceChildren(...state.slots.map(slot => {
      const b = el('button', { className: 'acc', title: `${nameOf(slot)}: ampliar (Ctrl+${slot + 1}) · botão direito abre o menu` },
        dot(slot), el('span', { className: 'name', textContent: nameOf(slot) }), el('span', { className: 'key', textContent: slot + 1 }));
      b.dataset.slot = slot;
      b.setAttribute('aria-current', String(state.layout === 'focus' && state.main === slot));
      b.onclick = e => { if (e.detail < 2) area.do('focus', slot); };  // o 2º clique é o de renomear
      b.oncontextmenu = e => { e.preventDefault(); area.do('menu', slot); };
      b.ondblclick = e => { e.preventDefault(); rename(b, slot); };
      return b;
    }));
  }
  const full = state.slots.length >= data.max;
  $('#add').disabled = full;
  $('#add').title = full ? 'O jogo permite até 4 contas por pessoa' : 'Abrir outra conta sua (até 4)';
  document.querySelectorAll('[data-layout]').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.layout === state.layout)));
  $('#visual').textContent = VISUAL[state.visual][0];
  $('#visual').title = `Tela do jogo nos painéis: ${VISUAL[state.visual][1]}. Clique para trocar.`;
  $('#retro').setAttribute('aria-pressed', String(state.retro.on));
  $('#retro').title = `${state.retro.on ? 'Visual retrô ligado. Clique para voltar ao visual original do jogo' : 'Visual original do jogo. Clique para ligar o retrô'}. Para escolher por conta ou por tela, use o ◧ no cabeçalho da conta.`;
  $('#economy').setAttribute('aria-pressed', String(state.economy));
  $('#economy').title = state.economy
    ? 'Economia ligada: só a conta em que você clicou por último desenha o mapa; as outras caçam no Modo Economia do jogo. Clique para desligar.'
    : 'Economia desligada: todas as contas na tela desenham o mapa. Clique para ligar.';
}

function icon(text, tip, name, ...args) {
  const b = el('button', { className: 'ico', textContent: text, title: tip });
  b.setAttribute('aria-label', tip);
  b.onclick = e => { e.stopPropagation(); area.do(name, ...args); };
  return b;
}
function renderCells() {
  const { cells, state, zoom, sound } = data;
  const pct = `${Math.round(zoom.zoom * 100)}%`, auto = state.zoomAdjust === 1;
  $('#cells').replaceChildren(...cells.filter(c => c.visible).flatMap(c => {
    const on = sound.includes(c.slot);
    const value = icon(pct, auto ? `Zoom automático (${pct}), igual em todas as contas` : `Zoom ${pct} ajustado à mão. Clique para voltar ao automático`, 'zoom', 0);
    value.classList.add('zoom-val');
    value.classList.toggle('is-auto', auto);
    const group = el('span', { className: 'zoom' }, icon('−', 'Diminuir zoom (Ctrl+-)', 'zoom', -1), value, icon('+', 'Aumentar zoom (Ctrl+=)', 'zoom', 1));
    group.setAttribute('role', 'group');
    const speaker = icon(on ? '♪' : '♪̸', on ? 'Desligar o som desta conta' : 'Ligar o som desta conta', 'sound', c.slot);
    speaker.setAttribute('aria-pressed', String(on));
    const look = icon(data.retro.includes(c.slot) ? '◧' : '◻', 'Visual retrô: escolher por conta e por tela', 'retroMenu', c.slot);
    look.setAttribute('aria-haspopup', 'menu');
    const where = el('span', { className: 'where' }), ram = el('span', { className: 'ram' });
    where.dataset.where = c.slot;
    ram.dataset.ram = c.slot;
    const head = el('div', { className: `cell-head${c.slot === state.main && cells.length > 1 ? ' is-main' : ''}` },
      dot(c.slot), el('span', { className: 'name', textContent: nameOf(c.slot) }), where, group, ram, look, speaker,
      state.layout === 'grid' ? icon('⤢', `Ampliar esta conta (Ctrl+${c.slot + 1})`, 'focus', c.slot) : icon('▦', 'Voltar à tela dividida (Ctrl+0)', 'layout', 'grid'),
      icon('↻', 'Recarregar esta conta', 'reload', c.slot), icon('⌕', 'Inspecionar elementos (DevTools)', 'devtools', c.slot));
    Object.assign(head.style, { left: `${c.x}px`, top: `${c.y}px`, width: `${c.w}px` });
    head.onclick = () => area.do('main', c.slot);
    const wait = el('div', { className: 'cell-wait', textContent: 'Abrindo o jogo…' });
    Object.assign(wait.style, { left: `${c.x}px`, top: `${c.y + 24}px`, width: `${c.w}px`, height: `${Math.max(0, c.h - 24)}px` });
    return [wait, head];
  }));
}
function renderStatus() {
  if (!data) return;
  document.querySelectorAll('[data-where]').forEach(e => {
    e.textContent = e.title = situation(+e.dataset.where);
    e.classList.toggle('needs-you', needsYou(+e.dataset.where));
  });
  document.querySelectorAll('.acc[data-slot]').forEach(b => b.classList.toggle('needs-you', needsYou(+b.dataset.slot)));
  const waiting = data.state.slots.filter(needsYou);
  const alert = $('#alert');
  alert.textContent = status.repeated
    ? `A mesma conta está em ${status.repeated.map(n => n + 1).join(' e ')}: uma derruba a outra`
    : waiting.length ? `${waiting.map(nameOf).join(', ')}: ${situation(waiting[0])}` : '';
  alert.title = alert.textContent;
}

const gb = mb => (mb >= 1000 ? `${(mb / 1024).toFixed(1).replace('.', ',')} GB` : `${mb} MB`);
function renderMetrics() {
  if (!metrics) return;
  $('#ram').textContent = `GPU ${gb(metrics.gpu)} · Total ${gb(metrics.total)}`;
  $('#ram').classList.toggle('is-high', metrics.gpu > 2000);
  document.querySelectorAll('[data-ram]').forEach(e => {
    const mb = metrics.panels.find(([n]) => n === +e.dataset.ram)?.[1];
    if (!mb) return;
    e.textContent = gb(mb);
    e.title = `Memória desta conta: ${mb} MB`;
    e.classList.toggle('is-high', mb > 1500);
  });
}

function rename(btn, slot) {
  const input = el('input', { className: 'pr-input', value: data.state.names[slot], maxLength: 24, placeholder: nameOf(slot) });
  input.setAttribute('aria-label', 'Nome da conta (vazio usa o nick)');
  renaming = true;
  btn.querySelector('.name').replaceWith(input);
  input.focus(); input.select();
  const done = ok => { if (!renaming) return; renaming = false; if (ok) area.do('rename', slot, input.value); else render(); };
  input.onkeydown = e => { e.stopPropagation(); if (e.key === 'Enter') done(true); if (e.key === 'Escape') done(false); };
  input.onblur = () => done(true);
  input.onclick = input.ondblclick = e => e.stopPropagation();
}

function render() { renderBar(); renderCells(); renderStatus(); renderMetrics(); }
area.onLayout(d => { data = d; render(); });
area.onStatus(s => { status = s; renderStatus(); });
area.onMetrics(m => { metrics = m; renderMetrics(); });
document.querySelectorAll('[data-do]').forEach(b => { b.onclick = () => area.do(b.dataset.do); });
document.querySelectorAll('[data-layout]').forEach(b => { b.onclick = () => area.do('layout', b.dataset.layout); });
for (const bar of [$('#accounts'), $('.topbar')]) bar.addEventListener('wheel', e => {
  if (bar.scrollWidth <= bar.clientWidth || !e.deltaY) return;
  bar.scrollLeft += e.deltaY;
  e.preventDefault(); e.stopPropagation();
}, { passive: false });
