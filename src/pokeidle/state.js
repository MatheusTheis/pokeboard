// Área Pokeidle.io: regras puras (estado salvo, divisão da tela, encaixe do jogo). Sem Electron, para testar com Node.
const retro = require('./retro');

const MAX_ACCOUNTS = 4;    // regra do jogo: até 4 contas por pessoa e 4 conectadas por rede
const VISUALS = ['auto', 'pc', 'celular'];
const PHASES = ['abrindo', 'login', 'captcha', 'aviso', 'tomada', 'caiu', 'jogando'];
const ATTENTION = new Set(['captcha', 'aviso', 'tomada']);

// Medidas que o Multi do próprio jogo usa: a tela de computador pede 1281×860; se para caber ela precisar encolher
// abaixo de 62%, a tela de celular do jogo fica mais legível.
const PC = [[1281, 860]];
const MOBILE = [[760, 380], [360, 560]];
const PC_FLOOR = 0.62;
const ZOOM_MIN = 0.3, ZOOM_MAX = 2, ZOOM_STEP = 0.05;

const slotsOk = a => Array.isArray(a)
  ? [...new Set(a.filter(n => Number.isInteger(n) && n >= 0 && n < MAX_ACCOUNTS))].sort((x, y) => x - y) : [];
const clampAdjust = a => Math.min(3, Math.max(0.3, a));

// pokeidle.json pode ter sido editado à mão: cada campo é validado.
function cleanState(s) {
  s = s && typeof s === 'object' ? s : {};
  const slots = slotsOk(s.slots);
  const state = {
    active: s.active === true,               // era a área aberta ao fechar o PokeBoard
    slots: slots.length ? slots : [0, 1],    // vagas abertas (0 a 3 → /app?conta=1 a 4)
    names: [0, 1, 2, 3].map(i => String(typeof s.names?.[i] === 'string' ? s.names[i] : '').trim().slice(0, 24)),  // vazio = nick do jogo
    nicks: [0, 1, 2, 3].map(i => String(typeof s.nicks?.[i] === 'string' ? s.nicks[i] : '').slice(0, 40)),
    layout: s.layout === 'focus' ? 'focus' : 'grid',
    main: Number.isInteger(s.main) ? s.main : 0,   // vaga principal: a do modo Foco e a única com som
    zoomAdjust: clampAdjust(Number(s.zoomAdjust) || 1),
    visual: VISUALS.includes(s.visual) ? s.visual : 'auto',
    economy: s.economy === true,
    sound: Object.fromEntries([0, 1, 2, 3].filter(i => typeof s.sound?.[i] === 'boolean').map(i => [i, s.sound[i]])),
    // Visual retrô: ligado no geral, contas que ficam de fora e telas do jogo que ficam com o visual original.
    retro: {
      on: s.retro?.on !== false,
      offSlots: slotsOk(s.retro?.offSlots),
      offScreens: Array.isArray(s.retro?.offScreens) ? [...new Set(s.retro.offScreens.filter(id => retro.IDS.has(id)))] : [],
    },
  };
  if (!state.slots.includes(state.main)) state.main = state.slots[0];
  return state;
}

// 1 conta: tela cheia. 2: lado a lado. 3 ou 4: 2×2. No Foco, só a principal aparece.
function cells({ w, h, top, gap, slots, layout, main }) {
  const area = { x: gap, y: top + gap, w: w - gap * 2, h: h - top - gap * 2 };
  if (layout === 'focus') return slots.map(slot => ({ slot, ...area, visible: slot === main }));
  const cols = slots.length === 1 ? 1 : 2, rows = slots.length <= 2 ? 1 : 2;
  const cw = Math.floor((area.w - gap * (cols - 1)) / cols), ch = Math.floor((area.h - gap * (rows - 1)) / rows);
  return slots.map((slot, i) => ({
    slot, x: area.x + (i % cols) * (cw + gap), y: area.y + Math.floor(i / cols) * (ch + gap), w: cw, h: ch, visible: true,
  }));
}

// Tela do jogo (computador ou celular) e zoom para um painel de w×h.
function fit(w, h, visual, adjust = 1) {
  const scale = list => Math.max(...list.map(([sw, sh]) => Math.min(1, w / sw, h / sh)));
  const pc = visual === 'pc' || (visual !== 'celular' && scale(PC) >= PC_FLOOR);
  const auto = Math.max(ZOOM_MIN, scale(pc ? PC : MOBILE));
  const zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, Math.floor(auto * adjust * 100 + 1e-6) / 100));
  return { mobile: !pc, auto, zoom };
}
// dir: +1 / -1 muda 5%; 0 volta ao automático.
function stepAdjust({ auto, zoom }, dir) {
  if (!dir) return 1;
  const target = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, Math.round((zoom + dir * ZOOM_STEP) / ZOOM_STEP) * ZOOM_STEP));
  const adjust = target / auto;
  return Math.abs(adjust - 1) < 0.01 ? 1 : clampAdjust(adjust);
}

const isRetro = (state, slot) => state.retro.on && !state.retro.offSlots.includes(slot);
const toggled = (list, item) => (list.includes(item) ? list.filter(x => x !== item) : [...list, item]);
const hasSound = (state, slot) => state.sound[slot] ?? slot === state.main;
// Quem não é a principal entra no Modo Economia do jogo quando a economia está ligada, e sempre que está escondida.
const inEconomy = (state, slot, areaVisible) =>
  !areaVisible || (slot !== state.main && (state.economy || state.layout === 'focus'));

// Resumo que o jogo entrega ao Multi (vagaMulti.jogo.resumo()). Vem da página: nada entra sem conferir.
function cleanSummary(r) {
  if (!r || typeof r !== 'object' || !PHASES.includes(r.fase)) return null;
  const text = (v, n) => (typeof v === 'string' ? v.replace(/\s+/g, ' ').trim().slice(0, n) : '');
  const level = Number(r.nivel);
  return { phase: r.fase, nick: text(r.nick, 40), level: Number.isFinite(level) && level > 0 ? Math.floor(level) : 0,
    where: text(r.onde, 60), newVersion: r.versaoNova === true };
}
// A mesma conta em duas vagas: o jogo derruba uma das duas.
function repeated(summaries) {
  const seen = new Map();
  for (const [slot, s] of summaries) {
    const nick = s && s.phase !== 'login' ? s.nick.toLowerCase() : '';
    if (!nick) continue;
    if (seen.has(nick)) return [seen.get(nick), slot];
    seen.set(nick, slot);
  }
  return null;
}

// O PokeBoard Lite guarda o login dele à parte. Quem só entrou por lá veria aqui a tela de login, como se tivesse perdido
// as contas. Devolve os nomes das contas do Lite quando nenhuma conta entrou por aqui ainda.
function onlyInLite(state, lite) {
  if (state.nicks.some(Boolean)) return [];
  const l = cleanState(lite);
  return l.slots.filter(slot => l.nicks[slot]).map(slot => l.names[slot] || l.nicks[slot]);
}

module.exports = { onlyInLite, MAX_ACCOUNTS, VISUALS, ATTENTION, cleanState, cells, fit, stepAdjust, isRetro, toggled, hasSound, inEconomy, cleanSummary, repeated };
