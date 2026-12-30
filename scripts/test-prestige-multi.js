// Duas contas com rota ativa recebem ticks independentes mesmo quando uma está oculta.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const source = fs.readFileSync(path.join(__dirname, '..', 'src', 'main.js'), 'utf8');
const start = source.indexOf('function stopPrestigePoll(slot)');
const end = source.indexOf('function loginLog(', start);
assert(start >= 0 && end > start);

const calls = [0, 0];
const views = [0, 1].map(slot => ({ webContents: {
  isDestroyed: () => false,
  executeJavaScript: async code => {
    assert.equal(code, 'window.__pbPrestigeTick?.()');
    calls[slot]++;
  },
} }));
const handlers = {};
const timers = new Set();
const ctx = vm.createContext({
  views,
  prestigeTimers: new Map(),
  indexOfSlot: slot => slot,
  viewSlot: e => e.slot,
  ipcMain: { on: (name, fn) => { handlers[name] = fn; } },
  setInterval: fn => { const timer = { fn, stopped: false }; timers.add(timer); return timer; },
  clearInterval: timer => { timer.stopped = true; timers.delete(timer); },
});
vm.runInContext(source.slice(start, end), ctx);
const event = handlers['pb:prestige-active'];
const tick = async () => {
  for (const timer of [...timers]) timer.fn();
  await new Promise(resolve => setImmediate(resolve));
};

(async () => {
  event({ slot: 0 }, true);
  event({ slot: 1 }, true);
  assert.equal(timers.size, 2);
  await tick();
  assert.deepEqual(calls, [1, 1]);

  event({ slot: 0 }, false);
  assert.equal(timers.size, 1);
  await tick();
  assert.deepEqual(calls, [1, 2], 'parar a primeira não para a segunda');

  event({ slot: 1 }, false);
  assert.equal(timers.size, 0);
  console.log('ok rota de Prestígio independente em duas contas');
})().catch(error => { console.error(error); process.exitCode = 1; });
