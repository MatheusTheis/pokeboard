// Área Pokeidle.io (https://pokeidle.io/app): até 4 contas lado a lado, na mesma janela do PokeBoard.
//
// Diferente do Idle World, as contas dividem UMA sessão (persist:pokeidle) e abrem nas vagas oficiais do Multi do jogo
// (/app?conta=1 a 4). O próprio jogo separa o login de cada vaga e mantém o identificador do aparelho igual para
// todas. Não troque por uma partição por conta: cada conta pareceria um aparelho diferente, e o jogo usa isso para
// conferir multicontas e liberar saques (docs/pokeidle.md).
//
// No jogo entram só o CSS e as fontes do visual retrô (retro.js). Nenhuma ação é enviada por ele: usamos o que a página
// já oferece ao Multi dela (vagaMulti.ordenar: tela e economia; vagaMulti.jogo.resumo: nick, nível, lugar e situação).
const { app, WebContentsView, Menu, Notification, dialog, ipcMain, session, shell } = require('electron');
const path = require('path');
const fs = require('fs');
const S = require('./state');
const retro = require('./retro');

// PB_POKEIDLE_URL: jogo falso para testes, junto com --user-data-dir.
const GAME_URL = process.env.PB_POKEIDLE_URL || 'https://pokeidle.io/app';
const ORIGIN = new URL(GAME_URL).origin;
const PARTITION = 'persist:pokeidle';
const TOPBAR_H = 44, CELL_HEADER_H = 24, GAP = 4;  // iguais às de shell.css
// PokeBoard Lite (desktop/) pronto nesta pasta e os dados dele. Com o jogo falso dos testes, só vale com PB_DATA_DIR.
const LITE_EXE = path.join(__dirname, '..', '..', 'desktop', 'PokeBoard Lite.exe');
const LITE_DATA = process.env.PB_DATA_DIR
  || (!process.env.PB_POKEIDLE_URL && process.env.LOCALAPPDATA ? path.join(process.env.LOCALAPPDATA, 'PokeBoard Lite') : '');
const LOOK_MS = 2500;
const OPEN_MAX_MS = 8000, OPEN_GAP_MS = 700;       // uma conta por vez, como o Multi do jogo
const RETRY_MS = 20e3, RETRY_MAX_MS = 5 * 60e3;

const isGame = url => { try { return new URL(url).origin === ORIGIN; } catch { return false; } };
const isWeb = url => /^https?:\/\//i.test(url);
const wait = ms => new Promise(r => setTimeout(r, ms));

function createPokeidle({ win, icon, showWindow, showArea }) {
  const file = path.join(app.getPath('userData'), 'pokeidle.json');
  let state;
  try { state = S.cleanState(JSON.parse(fs.readFileSync(file, 'utf8'))); } catch { state = S.cleanState(null); }
  const startActive = state.active;
  const save = () => {
    try { fs.writeFileSync(`${file}.tmp`, JSON.stringify(state, null, 2)); fs.renameSync(`${file}.tmp`, file); }
    catch (e) { console.error('[Pokeidle] falha ao salvar', e); }
  };

  let visible = false, opened = false, bar = null;
  const panels = new Map();     // vaga -> { view, summary, orders, failed, tries, retry }
  const notices = new Set();    // notificações abertas (sem referência, o clique pode se perder)
  const nameOf = slot => state.names[slot] || state.nicks[slot] || `Conta ${slot + 1}`;
  const alive = p => p && !p.view.webContents.isDestroyed();
  const send = (channel, data) => { if (bar && !bar.webContents.isDestroyed()) bar.webContents.send(channel, data); };

  // ---------- sessão ----------
  function prepareSession() {
    const ses = session.fromPartition(PARTITION);
    const allowed = new Set(['fullscreen', 'clipboard-sanitized-write', 'storage-access', 'top-level-storage-access']);
    ses.setPermissionRequestHandler((wc, permission, done, details) => {
      if (allowed.has(permission)) return done(true);
      // Câmera: só a verificação de identidade do jogo usa. Você decide a cada pedido.
      if (permission !== 'media' || !isGame(details.requestingUrl || '')) return done(false);
      dialog.showMessageBox(win, {
        type: 'question', title: 'Câmera', message: 'O Pokeidle.io quer usar a câmera ou o microfone. Permitir?',
        buttons: ['Não permitir', 'Permitir'], defaultId: 0, cancelId: 0, noLink: true,
      }).then(({ response }) => done(response === 1), () => done(false));
    });
  }

  // ---------- painéis ----------
  // Janelas do próprio jogo (login com Google/Discord, vincular contas) abrem aqui, na mesma sessão; o resto vai para o
  // navegador. O endereço aparece no título, para você conferir onde está digitando.
  function windowOpen({ url }) {
    if (isGame(url) || url === 'about:blank') {
      return { action: 'allow', overrideBrowserWindowOptions: {
        parent: win, autoHideMenuBar: true, icon,
        webPreferences: { partition: PARTITION, contextIsolation: true, sandbox: true, nodeIntegration: false, spellcheck: false },
      } };
    }
    if (isWeb(url)) shell.openExternal(url);
    return { action: 'deny' };
  }
  function dressPopup(child) {
    const title = () => {
      if (child.isDestroyed()) return;
      let host = '';
      try { host = new URL(child.webContents.getURL()).host; } catch {}
      child.setTitle(host || 'Pokeidle.io');
    };
    child.on('page-title-updated', e => { e.preventDefault(); title(); });
    child.webContents.on('did-navigate', title);
    child.webContents.setWindowOpenHandler(windowOpen);
  }

  function createPanel(slot) {
    const view = new WebContentsView({
      webPreferences: { partition: PARTITION, contextIsolation: true, sandbox: true, nodeIntegration: false, spellcheck: false },
    });
    view.setBackgroundColor('#12161E');
    const p = { view, summary: null, orders: '', css: null, painting: Promise.resolve(), failed: false, tries: 0, retry: null };
    const wc = view.webContents;
    wc.setWindowOpenHandler(windowOpen);
    wc.on('did-create-window', dressPopup);
    wc.on('will-navigate', e => {
      if (isGame(e.url)) return;
      e.preventDefault();
      if (isWeb(e.url)) shell.openExternal(e.url);
    });
    wc.on('before-input-event', shortcut);
    wc.on('zoom-changed', (_, dir) => stepZoom(dir === 'in' ? 1 : -1));
    // Clicar num painel da grade faz dele a conta principal (som e, com a economia ligada, desenho).
    wc.on('focus', () => { if (visible && state.main !== slot && panels.get(slot) === p) { state.main = slot; save(); layout(); } });
    wc.on('did-navigate', () => { applyZoom(p); });
    wc.on('dom-ready', () => { p.orders = ''; p.failed = false; p.css = null; applyZoom(p); giveOrders(slot, p); paint(slot, p); });
    wc.on('did-finish-load', () => { p.tries = 0; });
    const failed = () => {
      if (panels.get(slot) !== p) return;
      p.failed = true;
      p.summary = null;
      clearTimeout(p.retry);
      p.retry = setTimeout(() => { if (panels.get(slot) === p && alive(p)) load(slot, p); }, Math.min(RETRY_MAX_MS, RETRY_MS * 2 ** p.tries++));
      sendStatus();
    };
    wc.on('did-fail-load', (_, code, _desc, _url, mainFrame) => { if (mainFrame && code !== -3) failed(); });  // -3: navegação trocada por outra
    wc.on('render-process-gone', failed);
    if (process.env.PB_DEBUG) wc.on('console-message', e => {
      if (e.level === 'error') console.log(`[pokeidle ${slot + 1}] ${e.message} (${e.sourceId}:${e.lineNumber})`);
    });
    panels.set(slot, p);
    win.contentView.addChildView(view);
    view.setVisible(false);
    return p;
  }
  const load = (slot, p) => {
    const url = new URL(GAME_URL);
    url.searchParams.set('conta', String(slot + 1));
    return p.view.webContents.loadURL(url.href).catch(() => {});  // a falha chega em did-fail-load
  };
  const queue = [];
  let pumping = false;
  async function openQueued() {
    if (pumping) return;
    pumping = true;
    while (queue.length) {
      const slot = queue.shift(), p = panels.get(slot);
      if (!alive(p)) continue;
      await Promise.race([load(slot, p), wait(OPEN_MAX_MS)]);
      await wait(OPEN_GAP_MS);
    }
    pumping = false;
  }
  function openSlot(slot) { createPanel(slot); queue.push(slot); openQueued(); }

  function open() {
    if (opened) return;
    opened = true;
    prepareSession();
    bar = new WebContentsView({
      webPreferences: { preload: path.join(__dirname, 'preload.js'), contextIsolation: true, sandbox: true, spellcheck: false },
    });
    bar.setBackgroundColor('#12161E');
    bar.webContents.on('before-input-event', shortcut);
    bar.webContents.on('did-finish-load', () => { layout(); sendStatus(); });
    win.contentView.addChildView(bar);
    bar.webContents.loadFile(path.join(__dirname, 'index.html'));
    // A principal primeiro, como no Multi do jogo.
    for (const slot of [...state.slots].sort((a, b) => (b === state.main) - (a === state.main))) openSlot(slot);
    setInterval(look, LOOK_MS);
    setInterval(sendMetrics, 3000);
  }

  // ---------- divisão da tela ----------
  let last = { zoom: 1, auto: 1, mobile: false };
  // O Chromium guarda o zoom por site e por sessão. Como as contas dividem a sessão, o zoom é um só para todas.
  function applyZoom(p) {
    if (alive(p) && Math.abs(p.view.webContents.getZoomFactor() - last.zoom) > 0.001) p.view.webContents.setZoomFactor(last.zoom);
  }
  function layout() {
    if (!opened || win.isDestroyed()) return;
    // Minimizada, a janela mede 0: recalcular ali trocaria o jogo para a tela de celular. 'restore' chama de novo.
    const [w, h] = win.getContentSize();
    if (win.isMinimized() || w < 100 || h < 100) return;
    bar.setVisible(visible);
    if (visible) bar.setBounds({ x: 0, y: 0, width: w, height: h });
    const cells = S.cells({ w, h, top: TOPBAR_H, gap: GAP, slots: state.slots, layout: state.layout, main: state.main });
    const shown = cells.find(c => c.visible);
    last = S.fit(shown.w, Math.max(1, shown.h - CELL_HEADER_H), state.visual, state.zoomAdjust);
    for (const c of cells) {
      const p = panels.get(c.slot);
      if (!alive(p)) continue;
      const on = visible && c.visible;
      p.view.setVisible(on);
      if (on) p.view.setBounds({ x: c.x, y: c.y + CELL_HEADER_H, width: c.w, height: Math.max(0, c.h - CELL_HEADER_H) });
      applyZoom(p);
      p.view.webContents.setAudioMuted(!visible || !S.hasSound(state, c.slot));
      giveOrders(c.slot, p);
    }
    send('pk:layout', { cells, zoom: last, state, names: state.slots.map(slot => [slot, nameOf(slot)]),
      sound: state.slots.filter(slot => S.hasSound(state, slot)), retro: state.slots.filter(slot => S.isRetro(state, slot)), max: S.MAX_ACCOUNTS });
  }
  // Tela de computador ou celular e Modo Economia, pela interface que o jogo expõe para o Multi dele. O som fica com o
  // "mudo" do Chromium, que vale para tudo o que toca no painel.
  function giveOrders(slot, p) {
    if (!alive(p) || !isGame(p.view.webContents.getURL())) return;
    const orders = JSON.stringify({ som: true, economia: S.inEconomy(state, slot, visible), movel: last.mobile ? '1' : '0', mini: false, escondida: false });
    if (orders === p.orders) return;
    p.orders = orders;
    p.view.webContents.executeJavaScript(`window.vagaMulti?.ordenar?.(${orders}); 0`).catch(() => { p.orders = ''; });
  }

  // ---------- visual retrô ----------
  // O CSS que o Electron injeta some a cada carregamento da página; dom-ready chama de novo. Um por vez em cada painel,
  // para dois cliques rápidos não deixarem duas versões por cima uma da outra.
  function paint(slot, p) {
    p.painting = p.painting.then(async () => {
      if (!alive(p) || !isGame(p.view.webContents.getURL())) return;
      const wc = p.view.webContents, old = p.css;
      const css = S.isRetro(state, slot) ? retro.buildCss(state.retro.offScreens) : '';
      p.css = css ? await wc.insertCSS(css) : null;
      if (old) await wc.removeInsertedCSS(old);
      if (css) await wc.executeJavaScript(retro.fontScript());
    }).catch(e => { if (alive(p)) console.error('[Pokeidle] visual retrô', e); });
  }
  const paintAll = () => { save(); panels.forEach((p, slot) => paint(slot, p)); layout(); };
  const windows = retro.GROUPS.slice(1).flatMap(([, list]) => list);
  async function retroMenu(slot) {
    const p = panels.get(slot), r = state.retro;
    // Janelas do jogo abertas agora, para desligar a que você está vendo sem procurar na lista.
    const find = `(${JSON.stringify(windows.map(([id, , sel]) => [id, sel]))}).filter(([, sel]) => [...document.querySelectorAll(sel)].some(e => e.checkVisibility())).map(([id]) => id)`;
    const read = alive(p) && isGame(p.view.webContents.getURL()) ? p.view.webContents.executeJavaScript(find).catch(() => []) : [];
    const open = await Promise.race([read, wait(1000).then(() => [])]);
    if (win.isDestroyed()) return;
    const inThis = S.isRetro(state, slot);
    const item = ([id, label], prefix = '') => ({ label: prefix + label, type: 'checkbox', checked: !r.offScreens.includes(id), enabled: inThis,
      click: () => { r.offScreens = S.toggled(r.offScreens, id); paintAll(); } });
    const now = windows.filter(([id]) => Array.isArray(open) && open.includes(id));
    Menu.buildFromTemplate([
      { label: `Retrô em ${nameOf(slot)}`, type: 'checkbox', checked: inThis, click: () => {
        if (!r.on) { r.on = true; r.offSlots = state.slots.filter(n => n !== slot); } else r.offSlots = S.toggled(r.offSlots, slot);
        paintAll();
      } },
      { type: 'separator' },
      ...now.map(s => item(s, 'Tela aberta: ')),
      ...(now.length ? [{ type: 'separator' }] : []),
      ...retro.GROUPS.map(([label, list]) => ({ label, submenu: list.map(s => item(s)) })),
      { type: 'separator' },
      { label: 'Retrô em todas as telas', enabled: inThis && r.offScreens.length > 0, click: () => { r.offScreens = []; paintAll(); } },
    ]).popup({ window: win });
  }

  // ---------- situação de cada conta ----------
  const NOTICE = {
    captcha: 'O jogo pede a confirmação de que você é humano. Até responder, as ações da conta ficam suspensas.',
    aviso: 'Há um aviso do jogo esperando você.',
    tomada: 'A conta foi aberta em outro lugar e saiu daqui.',
    login: 'A conta saiu do jogo e espera o login.',
  };
  let looking = false;
  async function look() {
    if (looking) return;
    looking = true;
    let renamed = false;
    await Promise.all([...panels].map(async ([slot, p]) => {
      if (!alive(p) || p.failed || !isGame(p.view.webContents.getURL())) return;
      const read = p.view.webContents.executeJavaScript('window.vagaMulti?.jogo?.resumo?.() ?? null').catch(() => null);
      const now = S.cleanSummary(await Promise.race([read, wait(2000)]));
      if (panels.get(slot) !== p || !now) return;  // página carregando ou ocupada: fica a última situação
      const before = p.summary?.phase;
      p.summary = now;
      if (now.phase === 'jogando' && now.nick && now.nick !== state.nicks[slot]) { state.nicks[slot] = now.nick; renamed = true; }
      if (before !== now.phase && (S.ATTENTION.has(now.phase) || (now.phase === 'login' && before && before !== 'abrindo'))) notify(slot, now.phase);
    }));
    looking = false;
    if (renamed) { save(); layout(); }
    sendStatus();
  }
  function sendStatus() {
    const list = [...panels].map(([slot, p]) => [slot, p.failed ? { phase: 'falhou' } : p.summary]);
    send('pk:status', { list, attention: [...S.ATTENTION], repeated: S.repeated(list.filter(([, s]) => s && s.nick !== undefined)) });
  }
  function notify(slot, phase) {
    if (visible && win.isFocused()) return;  // você está vendo: o cabeçalho já mostra
    win.flashFrame(true);
    win.once('focus', () => { if (!win.isDestroyed()) win.flashFrame(false); });
    if (!Notification.isSupported()) return;
    const n = new Notification({ title: `Pokeidle.io · ${nameOf(slot)}`, body: NOTICE[phase], icon });
    notices.add(n);
    n.on('click', () => { showWindow(); showArea('pokeidle'); setMain(slot); });
    n.on('close', () => notices.delete(n));
    n.show();
  }
  function sendMetrics() {
    if (!visible) return;
    const all = app.getAppMetrics(), byPid = new Map(all.map(m => [m.pid, m]));
    const mb = m => (m ? Math.round(m.memory.workingSetSize / 1024) : 0);
    send('pk:metrics', {
      panels: [...panels].filter(([, p]) => alive(p)).map(([slot, p]) => [slot, mb(byPid.get(p.view.webContents.getOSProcessId()))]),
      gpu: mb(all.find(m => m.type === 'GPU')), total: all.reduce((s, m) => s + mb(m), 0),
    });
  }

  // ---------- ações da barra ----------
  function setMain(slot, focusLayout = false) {
    if (!panels.has(slot)) return;
    state.main = slot;
    if (focusLayout) state.layout = 'focus';
    save(); layout();
    panels.get(slot).view.webContents.focus();
  }
  function setLayout(l) { state.layout = l === 'focus' ? 'focus' : 'grid'; save(); layout(); }
  function stepZoom(dir) { state.zoomAdjust = S.stepAdjust(last, dir); save(); layout(); }
  function reload(slot) {
    const p = panels.get(slot);
    if (!alive(p)) return;
    clearTimeout(p.retry);
    if (isGame(p.view.webContents.getURL()) && !p.failed) p.view.webContents.reload();
    else load(slot, p);
  }
  function add() {
    const slot = [0, 1, 2, 3].find(n => !state.slots.includes(n));
    if (slot === undefined) return;
    state.slots = [...state.slots, slot].sort((a, b) => a - b);
    state.main = slot;
    state.layout = 'grid';
    openSlot(slot);
    save(); layout();
  }
  async function close(slot) {
    const p = panels.get(slot);
    if (!p || state.slots.length <= 1) return;
    // O jogo sabe se há uma entrada paga em curso (boss, Arena Mística, Safari) que se perde ao sair.
    const risk = alive(p) && await Promise.race([
      p.view.webContents.executeJavaScript('!!window.vagaMulti?.jogo?.emRisco?.()').catch(() => false), wait(2000).then(() => false)]);
    const { response } = await dialog.showMessageBox(win, {
      type: risk ? 'warning' : 'question', title: 'Fechar aba', message: `Fechar a aba ${nameOf(slot)}?`,
      detail: `${risk ? 'Esta conta está na arena de um boss, na Arena Mística ou no Safari: se não voltar a tempo, a entrada paga se perde.\n\n' : ''}`
        + 'Com a aba fechada a conta para de caçar. O login fica guardado para quando você a abrir de novo.',
      buttons: ['Cancelar', 'Fechar aba'], defaultId: 0, cancelId: 0, noLink: true,
    });
    if (response !== 1 || panels.get(slot) !== p || state.slots.length <= 1) return;
    clearTimeout(p.retry);
    panels.delete(slot);
    win.contentView.removeChildView(p.view);
    if (alive(p)) p.view.webContents.close();
    state.slots = state.slots.filter(n => n !== slot);
    if (state.main === slot) state.main = state.slots[0];
    save(); layout(); sendStatus();
  }
  function openLink(slot) {
    // window.open da própria página, para cair no mesmo caminho (e na mesma sessão) do botão do jogo.
    const p = panels.get(slot);
    if (alive(p) && isGame(p.view.webContents.getURL())) p.view.webContents.executeJavaScript(`window.open('/vincular?conta=${slot + 1}', '_blank'); 0`, true).catch(() => {});
  }
  function accountMenu(slot) {
    if (!panels.has(slot)) return;
    Menu.buildFromTemplate([
      { label: 'Recarregar', click: () => reload(slot) },
      { label: 'Vincular contas (página do jogo)', click: () => openLink(slot) },
      { type: 'separator' },
      { label: 'Fechar aba…', enabled: state.slots.length > 1, click: () => close(slot) },
    ]).popup({ window: win });
  }

  const slotArg = n => Number.isInteger(n) && panels.has(n);
  const ACTIONS = {
    area: () => showArea('idle'),
    layout: setLayout,
    main: slot => slotArg(slot) && setMain(slot),
    focus: slot => slotArg(slot) && setMain(slot, true),
    zoom: dir => stepZoom(dir === 1 ? 1 : dir === -1 ? -1 : 0),
    reload: slot => slotArg(slot) && reload(slot),
    reloadAll: () => panels.forEach((_, slot) => reload(slot)),
    devtools: slot => slotArg(slot) && panels.get(slot).view.webContents.openDevTools({ mode: 'detach' }),
    menu: slot => slotArg(slot) && accountMenu(slot),
    add,
    sound: slot => {
      if (!slotArg(slot)) return;
      const on = !S.hasSound(state, slot);
      if (on === (slot === state.main)) delete state.sound[slot]; else state.sound[slot] = on;
      save(); layout();
    },
    retro: () => { state.retro.on = !state.retro.on; if (state.retro.on) state.retro.offSlots = []; paintAll(); },
    retroMenu: slot => slotArg(slot) && retroMenu(slot),
    economy: () => { state.economy = !state.economy; save(); layout(); },
    visual: () => { state.visual = S.VISUALS[(S.VISUALS.indexOf(state.visual) + 1) % S.VISUALS.length]; state.zoomAdjust = 1; save(); layout(); },
    rename: (slot, name) => { if (slotArg(slot)) { state.names[slot] = String(name).trim().slice(0, 24); save(); layout(); } },
  };
  ipcMain.on('pk:do', (e, name, ...args) => {
    if (e.sender === bar?.webContents && Object.hasOwn(ACTIONS, name)) ACTIONS[name](...args);
  });

  // Mesmos atalhos do Idle World. AltGr chega como Ctrl+Alt no Windows, por isso Alt fica de fora.
  function shortcut(e, input) {
    if (input.type !== 'keyDown' || !input.control || input.alt || input.meta) return;
    const slot = /^[1-4]$/.test(input.key) ? +input.key - 1 : -1;
    if (panels.has(slot)) setMain(slot, true);
    else if (input.key === '0') setLayout('grid');
    else if (input.key === '=' || input.key === '+') stepZoom(1);
    else if (input.key === '-') stepZoom(-1);
    else return;
    e.preventDefault();
  }

  // ---------- contas que entraram pelo PokeBoard Lite ----------
  let asked = false, asking = false;
  function liteAccounts() {
    if (!LITE_DATA || !fs.existsSync(LITE_EXE)) return [];
    try { return S.onlyInLite(state, JSON.parse(fs.readFileSync(path.join(LITE_DATA, 'pokeidle.json'), 'utf8'))); } catch { return []; }
  }
  async function offerLite(names) {
    asked = asking = true;
    const { response } = await dialog.showMessageBox(win, {
      type: 'question', title: 'Pokeidle.io', message: 'Seus logins estão no PokeBoard Lite',
      detail: `${names.join(' e ')}: ${names.length > 1 ? 'contas que entraram' : 'conta que entrou'} pelo PokeBoard Lite, que guarda o login separado deste app.\n\n`
        + 'Abra o Lite para continuar sem fazer login de novo. A mesma conta aberta nos dois apps se derruba.',
      buttons: ['Entrar por aqui', 'Abrir o PokeBoard Lite'], defaultId: 1, cancelId: 0, noLink: true,
    }).catch(() => ({ response: 0 }));
    asking = false;
    if (win.isDestroyed()) return;
    if (response === 1) {
      const error = await shell.openPath(LITE_EXE);
      if (!error) { showArea('idle'); return; }
      console.error('[Pokeidle] PokeBoard Lite', error);
    }
    if (visible) show();
  }
  function show() {
    open();
    layout();
    panels.get(state.main)?.view.webContents.focus();
  }

  return {
    startActive,
    layout,
    setActive(on) {
      visible = on;
      if (state.active !== on) { state.active = on; save(); }
      if (!on) { layout(); return; }
      if (asking) return;
      const names = opened || asked ? [] : liteAccounts();
      if (names.length) offerLite(names); else show();
    },
  };
}

module.exports = { createPokeidle };
