// Visual PokeBoard Retro no Pokeidle.io: monta o CSS a partir de retro.css, só para as telas ligadas.
// Nada muda no HTML nem nos scripts do jogo. Sem Electron aqui, para testar com Node.
//
// Em retro.css:  RETRO        = todas as telas ligadas
//                RETRO(mapa)  = só essa tela (vira :not(*), que não pega nada, quando ela está desligada)
const fs = require('fs');
const path = require('path');

const win = name => `#modal .modal-caixa[data-modal="${name}"]`;
// [id, nome no menu, seletor]. Partes fixas da tela.
const HUD = [
  ['fundo', 'Fundo', 'body'],
  ['treinador', 'Treinador', '#p-treinador'],
  ['equipe', 'Equipe', '#p-equipe'],
  ['menu', 'Menu do topo', '.menu-topo'],
  ['cena', 'Cena da batalha', '.palco-moldura'],
  ['painel-auto', 'Painel Automações', '#p-auto'],
  ['chat', 'Chat', '#p-chat'],
  ['login', 'Entrada e login', '#portal'],
  ['rodape', 'Barra de idiomas e rodapé', '.idiomas, .rodape-fan, #versao, .ck-faixa'],
];
// Janelas abertas pelo #modal do jogo: o id é o próprio data-modal.
const MODALS = [
  ['mapa', 'Mapa'], ['pokedex', 'Pokédex'], ['shinys', 'Shinies'], ['p5s', 'P5'], ['pokepedia', 'Wiki'], ['economia', 'Estatísticas do jogo'],
  ['online', 'Online'], ['market', 'Market'], ['bolsa', 'Mochila'], ['shop', 'Shop'], ['campeonato', 'Torneio'], ['ranking', 'Ranks'],
  ['bosses', 'Boss'], ['torre', 'Torre'], ['pvp', 'PvP'], ['pvpMensal', 'PvP mensal'], ['ginasios', 'Ginásio'], ['deposito', 'Depósito'],
  ['withdraw', 'Saque'], ['diamantes', 'Diamantes'], ['community', 'RMT (Mercado)'], ['casa', 'Casa'], ['afiliados', 'Indique e ganhe'],
  ['votar', 'Votar'], ['twitch', 'Twitch'], ['kick', 'Kick'], ['calculadora', 'Calculadora'], ['configuracoes', 'Configurações'],
  ['automacoes', 'Automações'], ['perfil', 'Meu perfil'], ['armario', 'Armário'], ['festas', 'Outfits de festa'], ['amigos', 'Amigos'],
  ['passe', 'Passe'], ['kyc', 'Verificação de identidade'],
].map(([id, name]) => [id, name, win(id)]);
// Janelas com elemento próprio.
const OWN = [
  ['ficha', 'Ficha do Pokémon', '#ficha'],
  ['perfil-outro', 'Perfil de outra pessoa', '#perfil'],
  ['guild', 'Guild', '#guild, #guild-detalhe, #guild-time-modal, #guild-escalacao-modal, #guild-doacoes-modal'],
  ['replay', 'Replays e raid', '#gwr, #rgx, #gwa, #raid-time-modal, #gin-time-detalhe'],
  ['tm', 'Professor e TMs', '#tm-researcher, #tm-info'],
  ['centro', 'Centro Pokémon', '#centro-salas-modal, #centro-depot-modal'],
  ['refino', 'Refino', '#refino'],
  ['recompensas', 'Recompensas', '#recompensa, #boss-loot, #evo-cena, #shiny-anuncio, #lendario-anuncio, #drop-anuncio'],
  ['novidades', 'Novidades', '#aviso-jogo, #discord-popup, #tutorial, #aviso-versao'],
  ['avisos', 'Avisos e confirmações', '#confirmar, #sessao-tomada, #alerta-conta, #termos-aceite, #toast'],
];
const listed = [...new Set([...OWN.flatMap(([, , sel]) => sel.split(', ')), '#modal'])];
// O que o jogo criar depois cai aqui, em vez de ficar sem opção.
const OTHER = [['outras', 'Outras janelas',
  `.modal:not(${listed.join(', ')}), #modal .modal-caixa[data-modal]:not(${MODALS.map(([id]) => `[data-modal="${id}"]`).join(', ')})`]];

const GROUPS = [['Partes da tela', HUD], ['Janelas do menu', MODALS], ['Outras janelas', [...OWN, ...OTHER]]];
const SCREENS = GROUPS.flatMap(([, list]) => list);
const IDS = new Set(SCREENS.map(([id]) => id));
const NONE = ':not(*)';
// O CSS injetado perde do CSS do jogo em empate. Um id que não existe dentro do :is() dá força de id a tudo.
const scope = sel => `:is(${sel}, #pb-retro)`;

const read = () => fs.readFileSync(path.join(__dirname, 'retro.css'), 'utf8');
// off: ids das telas que ficam com o visual original do jogo.
function buildCss(off = [], source = read()) {
  const on = SCREENS.filter(([id]) => !off.includes(id));
  if (!on.length) return '';
  // O fundo é o <body>: entra só pelo nome, senão as cores dele desceriam para todas as telas.
  const all = on.filter(([id]) => id !== 'fundo').map(([, , sel]) => sel).join(', ') || NONE;
  return source.replace(/\bRETRO(?:\(([\w-]+)\))?/g, (_, id) => {
    if (!id) return scope(all);
    const s = SCREENS.find(x => x[0] === id);
    if (!s) throw new Error(`retro.css cita uma tela que não existe: ${id}`);
    return on.includes(s) ? scope(s[2]) : NONE;
  });
}

// A página do jogo só aceita fontes do próprio site; entregues como bytes, elas não passam por essa trava.
const FONTS = [['PB Pixelify', 'PixelifySans-latin.woff2', '400 700'], ['PB Pixelify', 'PixelifySans-latin-ext.woff2', '400 700', true],
  ['PB Press Start', 'PressStart2P-latin.woff2', '400'], ['PB Press Start', 'PressStart2P-latin-ext.woff2', '400', true]];
const EXT = 'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+1E00-1E9F, U+20A0-20C0, U+2C60-2C7F, U+A720-A7FF';
let fontCode = null;
function fontScript() {
  fontCode ??= `(() => { if ([...document.fonts].some(f => f.family === 'PB Pixelify')) return;
    for (const [family, data, weight, range] of ${JSON.stringify(FONTS.map(([f, file, w, ext]) =>
      [f, fs.readFileSync(path.join(__dirname, 'fonts', file)).toString('base64'), w, ext ? EXT : 'U+0000-00FF, U+0131, U+0152-0153, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212']))}) {
      const face = new FontFace(family, Uint8Array.from(atob(data), c => c.charCodeAt(0)), { weight, unicodeRange: range });
      document.fonts.add(face); face.load().catch(() => {});
    } })(); 0`;
  return fontCode;
}

module.exports = { GROUPS, SCREENS, IDS, buildCss, fontScript };
