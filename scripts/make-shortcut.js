// Cria atalhos do PokeBoard (Menu Iniciar e Área de Trabalho) com o ícone do app, rodando o projeto desta pasta.
// O atalho leva o mesmo AppUserModelId da janela (src/main.js), então fixar na barra de tarefas agrupa certo.
// Uso: npm run shortcut   (ou: npx electron scripts/make-shortcut.js)
// Com o PokeBoard Lite compilado em desktop/, cria também o atalho dele; --lite cria só esse.
// Opcional: --record cria o atalho já com o gravador ligado (--pb-record).
const { app, shell } = require('electron');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
const AUMID = 'com.matheustheis.pokeboard';  // igual ao app.setAppUserModelId do main.js

app.whenReady().then(() => {
  if (process.platform !== 'win32') { console.log('Atalhos só no Windows.'); return app.quit(); }
  const record = process.argv.includes('--record');
  const link = {
    target: process.execPath,                  // electron.exe de node_modules
    args: `"${ROOT}"${record ? ' --pb-record' : ''}`,
    cwd: ROOT,
    icon: path.join(ROOT, 'assets', 'icon.ico'),
    iconIndex: 0,
    appUserModelId: AUMID,
    description: 'PokeBoard: várias contas de Poke Idle World numa janela só',
  };
  const places = [path.join(app.getPath('appData'), 'Microsoft', 'Windows', 'Start Menu', 'Programs'), app.getPath('desktop')];
  const make = (name, data) => {
    for (const dir of places) {
      const p = path.join(dir, `${name}.lnk`);
      console.log(`${shell.writeShortcutLink(p, 'create', data) ? 'criado' : 'FALHOU'}  ${p}`);
    }
  };
  if (!process.argv.includes('--lite')) make('PokeBoard', link);
  const lite = path.join(ROOT, 'desktop', 'PokeBoard Lite.exe');
  if (fs.existsSync(lite)) {
    make('PokeBoard Lite', { target: lite, cwd: path.dirname(lite), icon: lite, iconIndex: 0, description: 'PokeBoard Lite: Pokeidle.io em até 4 contas, com pouca memória' });
  }
  app.quit();
});
