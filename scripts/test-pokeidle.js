// Regras da área Pokeidle.io (src/pokeidle/state.js): estado salvo, divisão da tela, encaixe, som e economia.
const assert = require('assert/strict');
const S = require('../src/pokeidle/state');

// pokeidle.json estragado ou editado à mão nunca derruba o app nem passa de 4 contas
for (const bad of [null, 3, [], { slots: 'x', names: 1, sound: 2 }]) assert.deepEqual(S.cleanState(bad).slots, [0, 1]);
const many = S.cleanState({ slots: [3, 1, 1, 9, -1, 0, 2, 4], main: 7, names: ['a'.repeat(50)], sound: { 1: true, 2: 'x' }, zoomAdjust: 99, visual: 'tv' });
assert.deepEqual(many.slots, [0, 1, 2, 3]);
assert.equal(many.main, 0); assert.equal(many.names[0].length, 24); assert.deepEqual(many.sound, { 1: true });
assert.equal(many.zoomAdjust, 3); assert.equal(many.visual, 'auto');
assert.equal(S.cleanState({ slots: [2, 3], main: 3 }).main, 3);

// divisão da tela
const base = { w: 1920, h: 1040, top: 44, gap: 4, layout: 'grid', main: 0 };
const two = S.cells({ ...base, slots: [0, 2] });
assert.deepEqual(two.map(c => c.slot), [0, 2]);
assert.equal(two[0].h, two[1].h); assert.equal(two[1].x, two[0].x + two[0].w + 4); assert.ok(two[1].x + two[1].w <= 1916);
const four = S.cells({ ...base, slots: [0, 1, 2, 3] });
assert.ok(four[2].y >= four[0].y + four[0].h && four[3].y + four[3].h <= 1036);
assert.deepEqual(S.cells({ ...base, slots: [0, 1, 2], layout: 'focus', main: 1 }).map(c => c.visible), [false, true, false]);

// encaixe: computador quando cabe a 62% ou mais, celular quando o painel é pequeno
const half = S.fit(two[0].w, two[0].h - 24, 'auto');
assert.equal(half.mobile, false); assert.ok(two[0].w / half.zoom >= 1281, 'a tela de computador cabe inteira');
const quarter = S.fit(four[0].w, four[0].h - 24, 'auto');
assert.equal(quarter.mobile, true); assert.equal(quarter.zoom, 1);
assert.equal(S.fit(four[0].w, four[0].h - 24, 'pc').mobile, false);
assert.equal(S.fit(1900, 1000, 'celular').mobile, true);
const up = S.stepAdjust(half, 1);
assert.ok(S.fit(two[0].w, two[0].h - 24, 'auto', up).zoom > half.zoom);
assert.equal(S.stepAdjust(half, 0), 1);

// som só na principal, a menos que você mude; economia nas escondidas e, ligada, em todas menos a principal
const st = S.cleanState({ slots: [0, 1, 2], main: 1, sound: { 2: true } });
assert.deepEqual([0, 1, 2].map(n => S.hasSound(st, n)), [false, true, true]);
assert.deepEqual([0, 1].map(n => S.inEconomy(st, n, true)), [false, false]);
assert.deepEqual([0, 1].map(n => S.inEconomy({ ...st, economy: true }, n, true)), [true, false]);
assert.deepEqual([0, 1].map(n => S.inEconomy({ ...st, layout: 'focus' }, n, true)), [true, false]);
assert.equal(S.inEconomy(st, 1, false), true, 'área escondida: todas em economia');

// o resumo vem da página: só entra o que tem a forma esperada
assert.equal(S.cleanSummary({ fase: 'hackeada' }), null); assert.equal(S.cleanSummary('x'), null);
const ok = S.cleanSummary({ fase: 'jogando', nick: ' Ash\n', nivel: 12.7, onde: 'x'.repeat(500) });
assert.equal(ok.nick, 'Ash'); assert.equal(ok.level, 12); assert.equal(ok.where.length, 60);
const at = (phase, nick) => ({ phase, nick });
assert.deepEqual(S.repeated([[0, at('jogando', 'Ash')], [1, null], [3, at('tomada', 'ash')]]), [0, 3]);
assert.equal(S.repeated([[0, at('login', 'Ash')], [1, at('jogando', 'Ash')]]), null);

// quem só entrou pelo PokeBoard Lite é avisado, em vez de dar com a tela de login
const none = S.cleanState(null), lite = { slots: [0, 1], nicks: ['Ash', 'Misty', 'Brock'], names: ['', 'Água'] };
assert.deepEqual(S.onlyInLite(none, lite), ['Ash', 'Água']);
assert.deepEqual(S.onlyInLite(S.cleanState({ nicks: ['', 'Gary'] }), lite), [], 'já entrou por aqui: não pergunta');
for (const empty of [null, 'x', { slots: [0, 1] }]) assert.deepEqual(S.onlyInLite(none, empty), []);
console.log('ok área Pokeidle.io: estado, telas, encaixe, som, economia e situação');

// ---------- visual retrô ----------
{
  const R = require('../src/pokeidle/retro');
  assert.strictEqual(new Set(R.SCREENS.map(([id]) => id)).size, R.SCREENS.length, 'ids de tela repetidos');
  const all = R.buildCss();
  assert(!/\bRETRO\b/.test(all.replace(/\/\*[\s\S]*?\*\//g, '')), 'sobrou marcador RETRO');
  for (const [id, , sel] of R.SCREENS) {
    const first = sel.split(', ')[0], css = R.buildCss([id, 'outras']).replace(/\/\*[\s\S]*?\*\//g, '');
    assert(all.includes(first), `${id}: não entra com tudo ligado`);
    if (id !== 'outras') assert(!css.includes(`:is(${first}`) && !css.includes(` ${first},`), `${id}: o visual retrô continua com a tela desligada`);
  }
  // O fundo é o <body>: se entrasse na lista geral, as cores dele desceriam para as telas desligadas.
  assert(!/:is\([^)]*\bbody\b[^)]*,/.test(all.replace(/:is\(body, #pb-retro\)/g, '')));
  assert.strictEqual(R.buildCss(R.SCREENS.map(([id]) => id)), '');
  assert.throws(() => R.buildCss([], 'RETRO(naoexiste) { color: red }'));
  assert(R.fontScript().includes('PB Pixelify'));
  // O texto do tema passa de 4,5:1 nos fundos em que aparece (docs/design-system.md).
  const lum = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255).map(c => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)).reduce((s, c, i) => s + c * [0.2126, 0.7152, 0.0722][i], 0);
  const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  const v = n => new RegExp(`--${n}: (#[0-9A-F]{6})`).exec(all)[1];
  for (const [fg, bg] of [['sobre-mad', 'mad'], ['sobre-mad-dim', 'mad'], ['vao-dim', 'vao'], ['vao-dim', 'vao2'], ['rx-rosa', 'vao'], ['rx-rosa', 'mad'], ['ouro-luz', 'vao']])
    assert(ratio(v(fg), v(bg)) >= 4.5, `contraste ${fg} em ${bg}: ${ratio(v(fg), v(bg)).toFixed(2)}`);
  for (const bg of [v('rx'), v('rx-clr'), '#D62B25', '#C42620']) assert(ratio('#FFFFFF', bg) >= 4.5, `branco em ${bg}`);

  const clean = S.cleanState({ retro: { on: 'x', offSlots: [1, 9, 1], offScreens: ['mapa', 'mapa', 'nada', 3] } }).retro;
  assert.deepStrictEqual(clean, { on: true, offSlots: [1], offScreens: ['mapa'] });
  assert.deepStrictEqual(S.cleanState(null).retro, { on: true, offSlots: [], offScreens: [] });
  const st = S.cleanState({ retro: { offSlots: [1] } });
  assert(S.isRetro(st, 0) && !S.isRetro(st, 1));
  assert.deepStrictEqual(S.toggled(['a'], 'b'), ['a', 'b']);
  assert.deepStrictEqual(S.toggled(['a', 'b'], 'a'), ['b']);
}
