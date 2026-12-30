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
2. **Visual PokeBoard Retro**: CSS por cima do jogo, começando pelo HUD, com botão Original e `theme.css` próprio. Precisa das telas com a conta logada.
3. **Leitura de dados**: observar as mensagens que o jogo já recebe (XP/h, Coins/h, capturas, Mercado), sem enviar nada. Antes, confirmar com a staff que observar o WebSocket conta como consulta.
4. **Ferramentas de consulta**: comparar as contas lado a lado, histórico de preços do Mercado, filtros da Pokédex e do mapa, calculadora de IV.

## Arquivos e teste

- `src/pokeidle/area.js`: sessão, painéis, situação, avisos e ações da barra
- `src/pokeidle/state.js`: regras puras (estado, divisão, encaixe), testadas em `scripts/test-pokeidle.js`
- `src/pokeidle/index.html`, `shell.js`, `pokeidle.css`, `preload.js`: a barra e os cabeçalhos
- Estado salvo em `%APPDATA%\poke-board\pokeidle.json`

`PB_POKEIDLE_URL` aponta a área para um jogo falso; use com `PB_GAME_URL` e `--user-data-dir`.
