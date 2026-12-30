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
console.log('ok área Pokeidle.io: estado, telas, encaixe, som, economia e situação');
