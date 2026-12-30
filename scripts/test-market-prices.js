// Exercita o cache de preços sem abrir o jogo: categorias mais novas, anúncios próprios e validade.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const source = fs.readFileSync(path.join(__dirname, '..', 'src', 'inject', 'market-plus.js'), 'utf8');
const start = source.indexOf('// Preços para comparar Mercado × Mark:');
const end = source.indexOf('// Loja do Mark.', start);
assert(start >= 0 && end > start);

let now = 1_000_000;
const saved = new Map();
const listeners = {};
const cache = {};
const window = {
  __pbCache: cache,
  addEventListener: (name, handler) => { listeners[name] = handler; },
};
const context = {
  window,
  localStorage: { getItem: key => saved.get(key) || null, setItem: (key, value) => saved.set(key, value) },
  Date: class extends Date { static now() { return now; } },
  fetch: () => { throw new Error('GET inesperado'); },
};
vm.runInNewContext(source.slice(start, end), context);
const prices = window.__pbPrices;
const api = '/api/game/market';
const row = (name, price, category = 'Items', id = `${name}-${price}`) =>
  ({ id, kind: 'item', category, name, price, currency: 'GOLD', quantity: 3 });
const publish = (key, listings, mine = []) => {
  cache[key] = { data: { listings, mine }, at: now };
  listeners['pb:data']({ detail: { path: key } });
};

publish(api, [row('Potion', 100), row('Stone', 400, 'Stones'), row('Potion', 70, 'Items', 'mine')], [{ id: 'mine' }]);
assert.equal(prices.market().items.potion.p, 100);
assert.equal(prices.market().items.stone.p, 400);

now += 1000;
publish(`${api}?category=Items`, [row('Potion', 90)]);
assert.equal(prices.market().items.potion.p, 90);
assert.equal(prices.market().items.stone.p, 400);

now += 1000;
publish(api, [row('Potion', 80), row('Stone', 350, 'Stones')]);
assert.equal(prices.market().items.potion.p, 80, 'resposta geral mais nova substitui a categoria antiga');

now += 1000;
publish(`${api}?category=Items`, []);
assert.equal(prices.market().items.potion, undefined, 'categoria vazia invalida o preço antigo');
assert.equal(prices.market().items.stone.p, 350);

now += 30 * 60_000 + 1;
assert.equal(Object.keys(prices.market().items).length, 0, 'preços vencidos não são usados');

const recorder = fs.readFileSync(path.join(__dirname, '..', 'src', 'recorder.js'), 'utf8');
const summaryStart = recorder.indexOf('function marketPriceSnapshot(');
const summaryEnd = recorder.indexOf('function createRecorder(', summaryStart);
assert(summaryStart >= 0 && summaryEnd > summaryStart);
const snapshot = vm.runInNewContext(`${recorder.slice(summaryStart, summaryEnd)}; marketPriceSnapshot`, { Date });
const report = snapshot({ listings: [row('Potion', 80), row('Potion', 100), row('Stone', 350, 'Stones')] }, now, api);
assert.equal(report.listings, 3);
assert.equal(report.categories.Items.distinctItems, 1);
assert.equal(report.categories.Items.cheapest.Potion.price, 80);
assert.equal(JSON.stringify(report).includes('Potion-80'), false, 'resumo não expõe IDs dos anúncios');
console.log('ok cache do Mercado: categorias, anúncios próprios e validade');
