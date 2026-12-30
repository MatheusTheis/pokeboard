// O app em Rust (desktop/) e o Electron têm de gerar o mesmo CSS do visual retrô. Precisa do cargo; sem ele, só avisa.
const { spawnSync } = require('child_process');
const fs = require('fs'), os = require('os'), path = require('path');
const assert = require('assert');
const retro = require('../src/pokeidle/retro');

const cwd = path.join(__dirname, '..', 'desktop'), out = path.join(os.tmpdir(), `pb-css-${process.pid}.css`);
const r = spawnSync('cargo', ['test', '--quiet'], { cwd, env: { ...process.env, PB_CSS_OUT: out }, encoding: 'utf8' });
if (r.error?.code === 'ENOENT') { console.log('pulado: cargo não encontrado'); process.exit(0); }
assert.strictEqual(r.status, 0, r.stdout + r.stderr);
const lines = s => s.replace(/\r\n/g, '\n').trim();
assert.strictEqual(lines(fs.readFileSync(out, 'utf8')), lines(retro.buildCss(['mapa', 'fundo'])));
fs.unlinkSync(out);
console.log('ok app em Rust: testes e mesmo CSS do Electron');
