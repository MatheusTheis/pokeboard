# Área Pokeidle.io

Segundo jogo do PokeBoard: [pokeidle.io](https://pokeidle.io/app). É outro jogo, sem relação com o Poke Idle World: outro cliente, outros dados e outras regras. Levantado em 29/12/2026, na versão 1.595.14, só com o que é público (página, scripts e termos), sem entrar em conta.

## Regras do jogo que mandam no projeto

Fonte: [termos](https://pokeidle.io/terms), seção 5. Releia antes de cada etapa, porque mudam.

- **Permitido:** ferramentas que servem só para consultar dados, medir e analisar, e hubs que dão mais visibilidade e acesso ao jogo.
- **Proibido:** qualquer programa de fora que jogue, clique, negocie ou mande comandos no lugar da pessoa. Valem só as automações do próprio jogo (janela Automações).
- **Contas:** até 4 por pessoa, somando todos os aparelhos, e até 4 conectadas por rede. Passar disso bane todas e barra os saques.
- **Vínculo:** contas da mesma pessoa devem ser declaradas no Grupo de Vínculo (`/vincular`). Sem isso, o saque pode ficar retido para análise.
- **Rede:** VPN, VPS e proxy são proibidos.

**O que não vem do Idle World por causa disso:** modo AFK da Rota, Automatizar hunts (Prestígio), Troca de Poké Ball, atalhos que encadeiam cliques e buscas automáticas no Mercado. Nenhum script nosso chama `click()`, envia mensagem no WebSocket ou chama rota de ação.

## Como o jogo funciona

| Assunto | O que sabemos |
|---|---|
| Cliente | Módulos JS sem framework (`app.js`, `*.mjs`), CSS em `estilo.css` com variáveis (`--mad`, `--vao`, `--ouro`…) |
| Dados | Quase tudo por **um WebSocket** em `wss://pokeidle.io` (mensagens `{ t: 'welcome' \| 'estado' \| 'batalha' \| 'campo'… }`). Não há API de leitura como `/api/game/*` do Idle World, então o `hook.js` de lá não serve |
| Dados públicos | `/assets/*.json` (criaturas, itens, marcadores do mapa) |
| Login | `localStorage`, chave `sessao`; o servidor renova o token. Já persiste sozinho, sem a cópia criptografada do Idle World |
| Farm | A caça roda no servidor, mas **só com a página aberta**. Não existe modo offline |
| Tela | Computador, ou celular com `?movel=1`. O Multi do jogo usa 1281×860 como mínimo da de computador |
| Modo Economia | Do próprio jogo: para de desenhar a cena e continua caçando |
| Verificação | Cloudflare Turnstile no login e, às vezes, durante o jogo. Quem responde é sempre a pessoa |

## O Multi oficial e por que usamos as vagas dele

O jogo tem uma tela dividida própria em `/multi`: 4 quadros com `/app?conta=1` a `4`. Cada vaga guarda o login com um prefixo (`multi:1:`…), mas o **identificador do aparelho é o mesmo** para todas.

Por isso esta área usa **uma sessão só** (`persist:pokeidle`) com essas vagas. O modelo do Idle World, uma partição por conta, daria um identificador de aparelho diferente para cada conta, como se fossem computadores diferentes. Isso esconderia do jogo que são contas da mesma pessoa.

Do que a página expõe ao Multi (`window.vagaMulti`) usamos só:

- `ordenar({ economia, movel… })`: tela de computador ou celular e Modo Economia;
- `jogo.resumo()`: nick, nível, lugar e situação, para o cabeçalho e os avisos;
- `jogo.emRisco()`: se há entrada paga em curso (boss, Arena Mística, Safari), para avisar antes de fechar a aba.

Consequência: o Chromium guarda o zoom por site e por sessão, então **o zoom é um só para as 4 contas**.

## Etapas

1. **Área com telas divididas** (feita): troca de jogo na barra, até 4 contas, Grade e Foco, zoom, tela PC/celular, som por conta, Economia, situação de cada conta, avisos do Windows e memória.
2. **Visual PokeBoard Retro** (feita): todas as telas, com opção de desligar no geral, por conta e por tela.
3. **Leitura de dados**: observar as mensagens que o jogo já recebe (XP/h, Coins/h, capturas, Mercado), sem enviar nada. Antes, confirmar com a staff que observar o WebSocket conta como consulta.
4. **Ferramentas de consulta**: comparar as contas lado a lado, histórico de preços do Mercado, filtros da Pokédex e do mapa, calculadora de IV.

## Visual retrô

O jogo pinta quase tudo com variáveis CSS de `:root`. `retro.css` troca essas variáveis dentro de cada tela, então desligar uma tela devolve o visual original só dela. São 58 telas em `telas.json`: 10 partes fixas, 35 janelas do menu e 13 grupos de outras janelas; o que o jogo criar depois cai em "Outras janelas".

- **Retrô** na barra liga e desliga em todas as contas. O **◧** no cabeçalho da conta abre o menu por conta e por tela, com a janela aberta no topo.
- Só CSS e fontes entram no jogo. Nada muda no HTML, nos scripts nem nas mensagens.
- Cores que são dado ficam: tipos, raridade, ranks, times e festas.
- A fonte de pixel entra só em títulos e no menu do topo. O jogo escreve quase tudo entre 9 e 13 px, e nesse tamanho ela fica ilegível.
- Todo seletor de `retro.css` começa por `RETRO` (todas as telas ligadas) ou `RETRO(tela)`.

## PokeBoard Lite (Rust)

`desktop/` é um app separado, só do Pokeidle.io, feito para gastar pouca memória. A janela, a barra e os menus são do próprio Windows; o jogo roda no WebView2, o navegador que já vem com o Windows 11. As regras são as mesmas: uma sessão só, vagas oficiais do Multi, nenhuma ação enviada ao jogo. O visual sai do mesmo `retro.css` e do mesmo `telas.json`.

- **Bandeja:** fechar a janela deixa as contas caçando; Sair fica no menu do ícone. Abrir de novo traz a janela que já existe.
- **Um processo para todas as contas:** é o que mais economiza. Se as contas engasgarem juntas, desligue no menu da bandeja e reabra.
- **Escondida:** a conta fora da tela recebe o Modo Economia do jogo e o navegador devolve ao Windows a memória parada. Ela nunca é suspensa, porque isso pararia a caça.
- Dados em `%LOCALAPPDATA%\PokeBoard Lite`. O login é separado do outro app: a mesma conta aberta nos dois faz uma conexão derrubar a outra. Quem só entrou pelo Lite e abre o Pokeidle.io no PokeBoard recebe o aviso com o botão que abre o Lite. `npm run shortcut` cria o atalho dos dois (`-- --lite`, só o do Lite).

Memória privada medida com 4 contas no jogo falso, tela de PC, janela de 1400×840 (30/12/2026). No jogo real os números mudam:

| Versão | Memória |
|---|---|
| Electron | 945 MB |
| Lite, um processo por conta | 767 MB |
| Lite, um processo só (padrão) | 463 a 505 MB |
| Lite, na bandeja | 381 MB |

O uso de processador ficou parecido nas duas versões. Para compilar: `cargo build --release` em `desktop/` (Rust com MSVC). Testes: `node scripts/test-desktop.js`, que também confere se o CSS é igual ao do Electron.

## Arquivos e teste

- `src/pokeidle/area.js`: sessão, painéis, situação, avisos e ações da barra
- `src/pokeidle/state.js`: regras puras (estado, divisão, encaixe), testadas em `scripts/test-pokeidle.js`
- `src/pokeidle/index.html`, `shell.js`, `pokeidle.css`, `preload.js`: a barra e os cabeçalhos
- `src/pokeidle/retro.js`, `retro.css` e `telas.json`: visual retrô e lista de telas; `fonts/` traz Pixelify Sans e Press Start 2P (licença OFL)
- Estado salvo em `%APPDATA%\poke-board\pokeidle.json`

`PB_POKEIDLE_URL` aponta a área para um jogo falso; use com `PB_GAME_URL` e `--user-data-dir`.
