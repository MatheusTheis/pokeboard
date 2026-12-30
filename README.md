<div align="center">

<img src="assets/icon.png" alt="Ícone do PokeBoard: uma Pokédex de bolso vermelha em pixel art" width="96">

# PokeBoard

**Várias contas de [Poke Idle World](https://poke.idleworld.online) numa janela só, com visual PokeBoard Retro e ferramentas de visualização.**

[![Check](https://github.com/MatheusTheis/pokeboard/actions/workflows/check.yml/badge.svg)](https://github.com/MatheusTheis/pokeboard/actions/workflows/check.yml)
![Electron 44](https://img.shields.io/badge/Electron-44-47848F?logo=electron&logoColor=white)
![Node 20+](https://img.shields.io/badge/Node-20%2B-5FA04E?logo=nodedotjs&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%2F11-0078D6?logo=windows&logoColor=white)

<img src="docs/img/board.png" alt="Barra vermelha do PokeBoard com as contas, os modos Grade e Foco e os cabeçalhos de cada painel" width="900">

</div>

---

## O que é

O PokeBoard é um app desktop (Electron) que abre até 4 contas do jogo lado a lado, cada uma com login próprio, e redesenha a interface do jogo no estilo de uma Pokédex dos anos 90. As ações continuam nos botões do próprio jogo: o board muda a aparência, organiza as telas e mostra os dados que o jogo já carregou.

## Destaques

| | |
|---|---|
| **Multicontas** | 2 contas lado a lado (até 4, em grade 2×2), cada painel com sessão e login próprios, salvos entre execuções. **+ Conta** abre o primeiro espaço livre sem recarregar as existentes. Botão direito sobre uma conta → **Fechar aba** → confirmação; o login salvo permanece, e a última aba não pode ser fechada. `Ctrl+1/2…` amplia a conta com aquele número, `Ctrl+0` volta à grade. |
| **Rota de treino** | Botão **Rota** na barra vermelha: lembra a última busca por conta, mostra a hunt de **maior dano** e a **mais segura** em cada faixa e permite ir diretamente a cada hunt. **Iniciar AFK nesta rota** acompanha o nível do Pokémon ativo e viaja à próxima hunt no começo da faixa escolhida. Até quatro contas podem usar AFK simultaneamente; cada uma tem seu próprio **Desbloquear** e a topbar reúne as contas no menu **AFK**. O botão **PIW Tools** abre a rota otimizada do [PIW Tools](https://piwtools.com.br), de Rakupo / bar. |
| **Calculadora de IV** | Botão **IV** ao lado de Rota: soma os seis valores individuais (0–32) e mostra o total de 192 e a porcentagem. Aceita print por arquivo, arrastar ou colar; OCR local sugere os valores, que devem ser conferidos. O print não é salvo. |
| **Economia** | Botão de quadros por segundo na barra vermelha (60 → 30 → 20): o jogo desenha menos, a GPU e o processador trabalham menos; a hunt continua no servidor. Medidor de memória da GPU, do total e de cada conta. |
| **Zoom por painel** | Cada painel calcula o zoom para o jogo caber; ajuste fino com `−` `+` ou `Ctrl` + roda do mouse, salvo por conta. |
| **Visual PokeBoard Retro** | Barra de telas no topo inteiro, cartão do jogador, barras segmentadas, chat, painel de Captura e as janelas do jogo (Mercado, Pokédex, Breeding, Equipe, Streak, Missões, Perfil, Configurações, lojas de NPC, Daily Kill, Profissões, Rankings, Todos os Shinys, Slot Machine, Inventário, menu da conta) com carcaça vermelha e moldura de pixel. |
| **Barra de telas organizável** | Botão ✎ para reordenar os ícones (vale para todas as contas). No modo dividido, ícones grandes com rolagem pela roda do mouse. |
| **Mercado** | Filtro de moeda (Dollars / Diamonds) lembrado por conta; na lista geral, páginas só da moeda escolhida. Na aba Pokémon por espécie, a API entrega páginas misturadas e o filtro vale para a página atual. Anunciar itens e Pokémon numa tela só, e card com os detalhes ao clicar numa venda do Histórico. No Anunciar, **Vale vender** mostra só os itens que rendem **30% ou mais no Mercado do que no Mark** (menor preço em dollars dos outros, menos a taxa de 3%), do maior ganho para o menor; os outros somem até desligar. Ligado, clicar num item já preenche dollars, a quantidade que você tem e 1 abaixo do menor preço. Nos cards de Pokémon do Anunciar, ao lado do nível, o valor do parecido mais barato à venda (mesma espécie e raridade, IV ±10), abreviado (45k, 1.2M); sem parecido conhecido, `~` e o mais barato da espécie. Ao abrir os Pokémon do Anunciar, os valores que faltam são buscados sozinhos na aba Pokémon do Mercado (botão **↻ Valores** para buscar de novo); ordem por IV, por raridade (com o IV desempatando) ou por valor ao lado do filtro de tipo. **Histórico de preços:** cada vez que o Mercado carrega, o PokeBoard guarda o anúncio mais barato de cada item (as pedras de evolução do Breeding, por exemplo), e ao lado do preço de cada anúncio aparece **▼ em baixa**, **▲ em alta** ou **≈** comparado com o preço típico das outras vezes (a mediana dos menores preços de cada dia, 14 dias; com pouco histórico, a última vez). Passando o mouse: última vez, típico, faixa de 30 dias e gráfico. Um histórico só para todas as contas, em `%APPDATA%\poke-board\historico-mercado.json`. |
| **Loja do Mark** | Visual Retro nas abas Comprar, Vender e Pokémon, com o dinheiro num visor. No Comprar, **Máx** põe na quantidade o máximo que o dinheiro paga; a compra continua no botão Comprar do jogo. No Comprar e no Pokémon, cada item mostra o anúncio mais barato em dollars do Mercado (no Pokémon, o mais barato **parecido**: mesma espécie e raridade, com qualquer multiplicador dela, e IV até 10 de diferença), da última vez que o Mercado foi aberto, em verde quando o Mercado é o melhor negócio: no Comprar, mais barato que o Mark; no Pokémon, rendendo mais que o Mark já sem a taxa de 3%. No **Vender**, a mesma regra do Anunciar do Mercado: **✓ Vender aqui** com quanto o Mark paga por tudo, ou **▲ Melhor no Mercado** com quanto rende lá (30% ou mais sobre o Mark, já sem a taxa), e a lista abre com o que vale vender para o Mark primeiro (do maior total para o menor). Sem o Mercado aberto nesta sessão, vale o último menor preço guardado; sem nenhum, "sem preço". |
| **Mapa** | Filtros próprios (busca, nível, tipos) e posição do mapa salvos ao fechar e reabrir, separados por conta; marcadores limpos para ver de longe. |
| **Hunt Analyzer** | Abre num lugar livre da tela; "Capturados" abre o log de capturas e "Derrotados" abre a Pokédex do jogo na ficha do Pokémon da hunt. |
| **Chat compacto** | **▾** no cabeçalho esconde a janela e deixa apenas um ícone no canto inferior esquerdo para reabrir. A escolha é lembrada por conta. |
| **Treinador de Prestígio** | Botão largo para iniciar/parar a rota. Um card no Hunt Analyzer (ou no canto da tela, se ele estiver fechado) mostra a etapa, a hunt e quantos faltam. Abrir outras telas não para a rota; sair da hunt para outro lugar para. |
| **Evoluir (Equipe)** | O botão de evoluir mostra sempre para quem evolui e o **nível necessário** (✓ quando já chegou; senão quantos faltam, com barra), também fora de Cerulean, onde o jogo só dizia "só em Cerulean". A etiqueta da cidade continua quando você não está lá; o clique e as regras são do jogo. |
| **IV (Equipe)** | Ao lado do selo da qualidade aparece um selo com o **IV total** do Pokémon escolhido (de 192), na cor das barras de atributo da ficha (vermelho no IV baixo, verde-água perto do máximo). Troca na hora ao escolher outro slot. |
| **Log do Mercado** | Sempre ligado, sem precisar abrir com o gravador: cada vez que o Mercado carrega, o PokeBoard guarda um resumo (preços, quantidades, pedidos de compra, seu histórico e seus anúncios; nada de nomes ou IDs de jogadores) em `%APPDATA%\poke-board\debug\mercado\AAAA-MM-DD.jsonl.gz`, para estudar preços e quanto tempo os itens levam para vender. Guarda 60 dias (no máximo ~500 MB). |
| **Vendas no Mercado** | Em **Meus Anúncios**, clicar no card de um item ou Pokémon abre esse produto na aba **Comprar**, em dollars e do menor preço para o maior; os botões do anúncio continuam funcionando. Nos cards dos seus anúncios: há quanto tempo está à venda, quanto já vendeu e, com **4 dias sem nenhuma venda, um aviso para retirar**. No **Anunciar**, cada item ganha no canto quanto rende **vender todas**: em verde, o total líquido no Mercado, quando rende 30% ou mais sobre o Mark; senão **NPC** e o total do Mark (⚠ se seus anúncios dele ficaram parados, o que também manda para o Mark); com o Vale vender ligado, clicar preenche o preço para anunciar. Passando o mouse: o mais barato dos outros e quantas unidades estão na sua frente, o maior pedido de compra e o seu histórico do item (vendas em 30 dias, preço mediano, tempo típico até vender). Usa o seu histórico do Mercado e guarda por conta. Ao abrir o Mercado (em qualquer aba), o PokeBoard lê os itens que você pode anunciar e carrega só as categorias deles, porque a lista geral do jogo não traz todos os anúncios e o jogo só busca por categoria; de novo ao reabrir depois de 2 min e a cada 10 min aberto. No Anunciar, ao lado dos filtros, aparece se está buscando ou de quando são os preços. |
| **Atualizar preços** | Botão no fim da barra de abas do Mercado (em qualquer aba). Ao clicar, o PokeBoard pega os itens da mochila que você pode anunciar (sem Pokémon, Pokébolas e Diamonds, que o Mark não compra), busca de novo no Mercado as categorias deles e acha o **menor preço em dollars** de cada item entre os anúncios dos outros. Compara com o que o Mark paga: o **Mercado só vale se render pelo menos 30% a mais que o Mark**, já sem a taxa de 3% do Mercado (e se seus anúncios do item não ficaram parados); senão, Mark. É a mesma regra do Vale vender, das etiquetas do Anunciar e do Vender da Loja do Mark. Enquanto busca, a tela fica travada (cliques e teclas) com uma barra de progresso e um **Cancelar**; no fim, uma tabela mostra, item por item, onde vender, o preço por unidade (bruto e líquido), quanto recebe pela quantidade que você tem e o ganho sobre o Mark, com o total no topo. A categoria da tela volta a ser a que estava. Só consulta: não anuncia nem vende nada. |
| **Última hunt** | Ao sair de uma hunt (para outra hunt, cidade, Centro Pokémon, Mercado…), aparece à esquerda do **Hunt Analyzer** o ícone do Pokémon dela; clicar volta para lá pelo mapa do jogo (a mesma viagem da Pokédex). Indo de uma hunt para outra, o botão alterna entre as duas. Uma por conta. |
| **Bolsa cheia** | Quando o Depósito e a Bolsa de uma conta enchem (o Auto-Catch do jogo para de capturar), aparece um aviso no meio da tela da conta, a barra de tarefas do Windows pisca até você voltar ao PokeBoard e sai uma notificação do Windows (clicar nela abre o PokeBoard). Os números são os mesmos do aviso do Auto-Helper, conferidos a cada 2 minutos. |
| **Invasão Rocket** | Quando a Equipe Rocket invade Cerulean (a cada 2 horas; a entrada fica aberta só nos 10 primeiros minutos), a barra de tarefas do Windows pisca até você voltar ao PokeBoard e sai uma notificação do Windows com a conta, a hora em que a entrada fecha e a sua Energia Vermelha; clicar nela abre o PokeBoard nessa conta (no modo Foco, amplia ela). Uma vez por invasão, por conta. O sinal é o mesmo que o jogo recebe para mostrar o chamado da Oficial e o botão INVASÃO; entrar continua sendo no botão do jogo. |
| **Modo carta ⇄ 3D** | Na hunt, clicar na etiqueta **Modo carta** do topo troca para o 3D, e lá aparece **Modo 3D** no mesmo lugar para voltar. É a mesma escolha de Configurações › Modo de batalha (em cidades e ginásios o jogo fica sempre no 3D). |
| **Daily Kill completa** | Quando você derrota todos da missão do dia e ainda não resgatou, o ícone dos dailys na barra de telas fica **pulsando** (até resgatar ou o dia virar). Com as janelas fechadas, o PokeBoard conta as derrotas do alvo pelo próprio jogo; abrindo a Daily Kill, vale o progresso do jogo. |
| **Daily Kill** | Botão **Ir à hunt** em cada Pokémon do dia: viaja direto até a hunt **da forma da carta** pelo mapa do jogo (a mesma viagem da Pokédex). Pinsir e Ancient Pinsir são cartas e contagens diferentes, então cada uma vai para a sua hunt, sem menu; formas com número próprio (as de Outland, por exemplo) são achadas pelo nome no mapa. Áreas que o seu nível de treinador ainda não abriu aparecem bloqueadas. |
| **Breeding** | A ordem da caixa de Pokémon (IV, Qualidade ou Nível) fica lembrada em cada conta; antes o jogo sempre voltava para IV ao reabrir. Ao ordenar por Qualidade, o maior IV vem primeiro entre Pokémon com o mesmo multiplicador (na caixa do Breeding, na lista inteira e também ao ordenar por Nível); isso também vale no Depósito, na Família, nas Trocas e no Mercado (Comprar, na página exibida, e Anunciar). Aba **Todos** ao lado da **Breeding Box**: o jogo passou a mostrar no Centro só os Pokémon da Breeding Box, e a Todos lista também os do Box (fora do time, sem anúncio no Mercado), com 📦 nos que estão fora. Clicar num deles leva ele para a Breeding Box (a mesma ação do Depósito) e já o coloca no par. A aba escolhida fica lembrada por conta. Fechar o Centro não perde mais o que estava montado: o par escolhido, o caminho (Feromônio ou Grátis), as pedras em dobro, a busca e a rolagem da caixa voltam ao reabrir, por conta; pai que saiu da Breeding Box (usado num ovo, movido ou no time) fica de fora. Com um pai escolhido, uma faixa logo abaixo da busca mostra quem é (nível, IV e qualidade) e a qualidade que o par precisa ter: diferença de até 0.15 num par normal (Q 1.371 → par entre 1.221 e 1.521) ou o mínimo que o jogo pede com shiny, e quantos da caixa servem; rolando a janela até a caixa, ela fica presa no topo, à vista. Com um pai escolhido, a lista (na Breeding Box e na Todos) fica só com os pais e quem pode ser par (a mesma regra dos cards que o jogo apaga: mesma espécie, diferença de qualidade e o mínimo do shiny) e volta ao topo; tirando o pai, a lista inteira volta onde estava. No visual Original fica a caixa do jogo, com os apagados e o motivo. |
| **Log de capturas** | ✨ Shiny, ordenar por IV ou por qualidade, com o IV sempre inteiro na tabela. |
| **Ficha do Pokémon** | Card com tipos, raridade, hunt, evolução, situação na sua Pokédex e estatísticas base. |
| **HUD minimalista** | ▴/▾ no cartão do jogador recolhe o time e deixa só o Pokémon ativo. |
| **Pokédex do jogo** | "Bloqueados" e "Desbloqueados" filtram a grade; o ✓ no canto de "Bloqueados" esconde os já capturados. Ordem por nível da hunt, com nível e área em cada card; a espécie com mais de uma hunt (Blastoise Nv 80 em Kanto, Brave Blastoise Nv 150 em Outland) aparece uma vez por hunt, e todas abrem a mesma ficha (abates e capturas contam juntos). Botão direito num card: escolher uma hunt da espécie e viajar até ela. Capturou com a Pokédex aberta: ela se atualiza sem fechar. |
| **Pokédex+** | Pokédex com filtros e ordenação (`Alt+P`), usando os sprites que o próprio jogo desenha. |
| **Tema próprio** | `theme/theme.css` é aplicado por cima de tudo e recarrega ao salvar. |

<div align="center">
<img src="docs/img/card.png" alt="Card de informação do PokeBoard com a ficha de um Pokémon" width="420">
</div>

## Instalação

Precisa do [Node.js](https://nodejs.org) 20 ou mais novo (Windows 10/11).

```powershell
git clone https://github.com/MatheusTheis/pokeboard.git
cd pokeboard
npm install
npm start
```

Se o PowerShell bloquear o `npm.ps1`, use `npm.cmd install` e `npm.cmd start`.

### Atalho com ícone e barra de tarefas

```powershell
npm run shortcut
```

Cria o atalho **PokeBoard** no Menu Iniciar e na Área de Trabalho, com o ícone do app, rodando o projeto desta pasta (as mudanças no código valem sem reconstruir nada). Para fixar: abra pelo atalho, clique com o botão direito no ícone da barra de tarefas e escolha **Fixar na barra de tarefas**. O atalho e a janela usam o mesmo ID de aplicativo, então o Windows agrupa os dois. Com `npm run shortcut -- --record` o atalho já abre com o gravador ligado.

Na primeira vez, faça login em cada painel com uma conta diferente. O login de cada conta fica salvo: o jogo guarda a sessão só enquanto a janela está aberta, então o PokeBoard guarda uma cópia dela por conta, **criptografada com o seu usuário do Windows**, em `%APPDATA%\poke-board\sessao-contaN.bin`, e a devolve ao abrir. A senha só fica salva se você pedir (veja **Login salvo** abaixo). Para esquecer um login, saia da conta pelo jogo.

Só abre uma janela do PokeBoard por vez; abrir de novo traz a que já está aberta para a frente.

Fechar a janela (X) não fecha o PokeBoard: ele fica na bandeja do Windows, perto do relógio, com as contas no jogo (como no modo AFK). Clique no ícone para abrir de novo; para sair de verdade, clique com o botão direito no ícone e escolha **Sair do PokeBoard**. No mesmo menu dá para desligar isso. O login não fica salvo para sempre: se o PokeBoard ficar fechado por dias, o servidor do jogo expira a sessão e é preciso entrar de novo. Quando isso acontece, o jogo mostra "Sessão inválida ou expirada": o PokeBoard apaga a sessão vencida daquela conta e volta para a tela de login sozinho. Se precisar fazer isso à mão, clique com o botão direito na aba da conta e escolha **Sair desta conta**.

**Login salvo (opcional):** ao entrar no jogo pelo PokeBoard, ele pergunta se quer salvar o login daquela conta. Se aceitar, usuário e senha ficam só neste computador, criptografados com o seu usuário do Windows, e da próxima vez que a tela de login aparecer nessa conta eles já vêm preenchidos: é só clicar em **Entrar** (o clique é sempre seu; a verificação da Cloudflare continua com o jogo). Para apagar, botão direito na aba da conta → **Esquecer login salvo**.

## Uso

### Atalhos

| Atalho | Ação |
|---|---|
| `Ctrl+1`, `Ctrl+2`… | Amplia uma conta (modo Foco) |
| `Ctrl+0` | Volta à tela dividida |
| `Ctrl` + roda, `Ctrl+=`, `Ctrl+-` | Zoom do painel (5% por vez) |
| `Alt+P` | Abre e fecha a Pokédex+ |
| Duplo clique no nome da conta | Renomeia |

### Pokeidle.io

Os botões **Idle World** e **Pokeidle.io**, no começo da barra vermelha, trocam de jogo. O [pokeidle.io](https://pokeidle.io/app) abre em até 4 contas, com Grade, Foco e os mesmos atalhos. Trocar não recarrega nada: as contas do outro jogo continuam abertas. Ao abrir, o PokeBoard volta para o último jogo usado e só carrega as contas dele; as do outro abrem quando você entra lá.

- **Cabeçalho de cada conta:** nick, nível, lugar e situação. Se o jogo pedir verificação, tiver um aviso ou a conta cair, ela fica amarela e, se você não estiver olhando, sai uma notificação do Windows.
- **Tela: auto / PC / celular:** qual tela do jogo aparece nos painéis. Na automática, painel pequeno usa a de celular.
- **Economia:** só a conta em que você clicou por último desenha o mapa; as outras caçam no Modo Economia do próprio jogo. No Foco isso já vale para as escondidas.
- **♪:** o som fica só na conta principal; o botão muda isso em cada conta.
- **Retrô:** o visual do PokeBoard em todas as telas do jogo. O botão liga e desliga em todas as contas; o **◧** no cabeçalho de cada uma escolhe por conta e por tela.
- O zoom vale para todas as contas juntas.

Nada é automatizado nesse jogo: os termos dele proíbem programas de fora que joguem ou mandem comandos. Se as contas são suas, vincule-as (botão direito na conta → **Vincular contas**). Detalhes e próximas etapas em [docs/pokeidle.md](docs/pokeidle.md).

**PokeBoard Lite** (`desktop/`) é uma versão em Rust só do Pokeidle.io, com bandeja e cerca de metade da memória. Compile com `cargo build --release` em `desktop/`.

### Visual PokeBoard ou original

O botão **Original**, na barra vermelha ao lado do ↻, mostra o jogo com o design dele: desliga o visual PokeBoard e os controles nossos dentro do jogo (✎, Mercado · Mark, ▴/▾, filtros do mapa e do mercado, Máx da Loja do Mark, extras da Pokédex, ficha). Clique de novo para voltar. A troca é na hora, sem recarregar o jogo, e fica salva. O board (contas, zoom, login), a ordem da barra de telas, o seu `theme.css` e a Pokédex+ continuam.

### Memória e desempenho

O botão **60 fps** na barra vermelha limita quantos quadros por segundo as contas desenham (30 ou 20). Ao lado, o medidor mostra a memória da GPU (que desenha todas as contas) e o total; cada conta mostra a sua no cabeçalho, em amarelo quando passa de 1,5 GB. No modo Foco, as contas escondidas já param de desenhar.

No **modo AFK da Rota**, cada painel escolhido fica oculto e seu limite de desenho cai para 5 fps. As contas sem AFK e outras janelas continuam utilizáveis. Cada conta em AFK tem sua própria consulta de nível a cada 5 segundos e sua automação só usa o botão de viagem do Mapa. Encerrar uma não interrompe as outras. Isso reduz o trabalho de desenho e pode diminuir a memória da GPU, mas não garante queda da RAM usada pelas sessões. Se o Pokémon ativo mudar, sair da hunt, a viagem não se confirmar ou o painel recarregar, o modo encerra naquela conta. A rota do PokeBoard é estimada por tipos, não por XP/h.

Cada conta guarda localmente sua última hunt, Pokémon e nível. As rotas AFK e de Prestígio guardam a hunt e a etapa ao fechar a aba ou o aplicativo; só retomam após reabrir se ainda estiverem na mesma hunt. A rota AFK também confere o Pokémon ativo. Se estiver em outra hunt ou cidade, descartam a retomada. Parar manualmente também a descarta.

Ao abrir, o PokeBoard também ajusta o motor do navegador para gastar menos memória. Os valores ficam em `%APPDATA%\poke-board\board.json`, em `engine`, e valem na próxima vez que o app abrir:

| Opção | Padrão | O que faz |
|---|---|---|
| `gpuMemMB` | 1024 | Teto de memória da GPU para desenhar as páginas. `0` = padrão do Chromium. |
| `gpuCacheMB` | 256 | Teto do cache de imagens já preparadas na GPU. `0` = padrão do Chromium. |
| `v8Small` | true | JavaScript das contas no modo que economiza memória (um pouco mais lento). |

Se aparecerem partes da tela em branco por um instante, aumente `gpuMemMB`.

### Quantas contas

O padrão é 2. Clique em **+ Conta** na barra superior para abrir a próxima conta, até 4. O número fica salvo para a próxima abertura. Para iniciar com menos contas, altere `accountCount` em `%APPDATA%\poke-board\board.json` com o app fechado.

### Personalizar o visual

Cada painel recebe, nesta ordem: `src/ui/tokens.css`, `src/inject/game-skin.css`, `src/inject/game-windows.css`, a ordem da barra de telas e, por último, `theme/theme.css`. Salvar qualquer CSS reaplica na hora.

1. No cabeçalho de um painel, clique em **⌕** para abrir o DevTools.
2. Use `Ctrl+Shift+C` e clique no elemento do jogo.
3. Escreva a regra em `theme/theme.css` e salve.

Prefira classes com nomes estáveis; classes com hash (`.css-1x2y3z`) mudam quando o jogo atualiza.

## Regras do projeto

O jogo proíbe macros e automação sem autorização; a staff autorizou melhorias visuais e de visualização de dados. Por isso o PokeBoard:

- **não automatiza o jogo:** não clica, não digita e não repete ações pelo jogador. Exceções, sempre a partir de um clique seu e sem nunca comprar, vender ou capturar:
  - o atalho **Mercado · Mark** aperta os botões do próprio jogo na ordem (voltar à cidade, ir ao Shopping, abrir o NPC) quando você escolhe uma das opções;
  - **Derrotados**, no Hunt Analyzer, aperta o botão Pokédex e o card da espécie (só telas de consulta);
  - **Viajar para a hunt**, no botão direito de um card da Pokédex, aperta Mapa, a área e o "Viajar para" da hunt escolhida;
  - **Modo AFK da Rota**, após o clique em Iniciar AFK, repete a viagem pelo Mapa somente quando o Pokémon ativo alcança a próxima faixa de nível. Desbloquear no painel ou Encerrar a conta no menu AFK da topbar interrompe somente aquela rota;
  - **Automatizar hunts**, em Profissões → Treinador de Prestígio, escolhe a próxima hunt pela menor dificuldade entre espécies bloqueadas ainda não capturadas; após a primeira captura registrada, segue para a próxima espécie. Depois percorre as tipagens incompletas na ordem do jogo e viaja à hunt mais baixa de cada tipo. Usa o Mapa do próprio jogo, pode ser parado no mesmo botão e depende de Pokédex, Mapa, Profissões e Hunt Analyzer carregados. Rare Pokémon Picture continua manual; o PokeBoard não captura nem derrota por conta própria;
  - **Troca de Poké Ball**, com o Auto-Catch normal ligado: quando a bola escolhida acaba, seleciona a próxima disponível na ordem Ultra → Super → Poké. O painel de Captura mostra a bola configurada para normal e shiny; clicar numa bola da barra também muda a escolha padrão do Auto-Helper normal. A troca por estoque não altera Auto-Catch Shiny nem escolhe Idle Ball;
  - **Máx**, na Loja do Mark, preenche o campo de quantidade; quem compra é o botão Comprar do jogo;
  - **Vale vender** ligado, no Anunciar do Mercado, preenche moeda, quantidade e preço ao clicar num item; quem anuncia é o botão Anunciar do jogo, com a confirmação dele;
  - **Breeding › Todos**: clicar num Pokémon que está fora da Breeding Box manda ele para lá (a mesma ação do botão do Depósito) e o coloca no par; quem cria o ovo é o botão do jogo, com a confirmação dele;
  - **valores dos Pokémon** no Anunciar: preenche os filtros da aba Pokémon do Mercado (espécie, raridade, IV) para a própria tela buscar os parecidos, uma busca por vez, no máximo 30 por rodada, e devolve os filtros como estavam; só consulta, não compra nem anuncia;
  - **Atualizar preços**, no Mercado: pede à própria tela do Mercado as categorias dos seus itens (como trocar de categoria), uma por vez, com a tela travada enquanto busca, e devolve a categoria como estava; só consulta, não anuncia nem vende;
  - **Meus Anúncios**: clicar no card abre a aba Comprar e preenche a categoria, busca, moeda dollars e ordem de menor preço; no Pokémon, abre também a espécie. Só consulta;
- **só lê:** os scripts injetados leem o DOM e as respostas que o jogo já buscou; não chamam rotas de ação. Os avisos (Bolsa cheia, Invasão Rocket) só avisam: notificação do Windows e barra de tarefas piscando, sem agir no jogo;
- **não redistribui arte:** sprites e imagens do jogo são lidos em tempo de execução e guardados só no cache local; nada disso entra neste repositório;
- **não quebra o jogo:** CSS e scripts usam prefixos próprios (`.pr-`, `#pb-`, `pb:`, `--pb-`) e não substituem funções do jogo (o único gancho observa `fetch`/`XMLHttpRequest` e devolve a resposta intacta);
- **no máximo 4 contas.**

## Desenvolvimento

### Estrutura

```
src/main.js                 janela, painéis por conta, layout, zoom, CSS dos painéis, preferências, login salvo
src/preload-shell.js        ponte entre a interface do board e o main
src/preload-game.js         roda em cada painel: login salvo, preferências e injeção dos scripts
src/shell/                  interface do board (barra vermelha e cabeçalhos dos painéis)
src/pokeidle/               área do Pokeidle.io (docs/pokeidle.md)
desktop/                    PokeBoard Lite, em Rust (docs/pokeidle.md)
src/ui/tokens.css           cores, fontes e medidas do design system (prefixo --pb-)
src/ui/retro.css            componentes .pr-* (botão, lente, LEDs, campo)
src/inject/hook.js          observa (só leitura) as respostas JSON do jogo
src/inject/fps.js           Economia: limita os quadros por segundo que o jogo desenha
src/inject/game-skin.css    layout e visual do HUD, chat, mapa, Pokédex e Hunt Analyzer
src/inject/game-windows.css visual das janelas do jogo, atalhos e card de informação
src/inject/game-layout.js   medidas de layout, céu do Shopping, atalho Mercado · Mark, Derrotados → Pokédex
src/inject/pb-card.js       card de informação (ficha de Pokémon ou item)
src/inject/route.js         janela Rota de treino (hunts de maior dano e mais seguras por faixa de nível)
src/inject/market-plus.js   filtro de moeda, Anunciar unificado, card do Histórico e Máx da Loja do Mark
src/inject/map-plus.js      filtros e posição salvos no mapa
src/inject/dock-editor.js   ✎ para reordenar a barra de telas
src/inject/hud-plus.js      HUD minimalista
src/inject/capture-log-plus.js  ✨ Shiny / IV↓ / Rar↓ no log de capturas
src/inject/auto-ball.js         troca a bola do Auto-Catch normal ao esgotar o estoque
src/inject/pokedex-plus.js  Pokédex+ e extras da Pokédex do jogo (filtros, ordem por hunt, viajar)
src/recorder.js             gravador de estudo do jogo (PB_RECORD=1)
theme/theme.css             o seu tema, aplicado por último
docs/design-system.md       o design system PokeBoard Retro
scripts/check.js            confere a sintaxe dos .js e as chaves dos .css
scripts/make-icon.js        gera assets/icon.png e assets/icon.ico (pixel art própria)
scripts/make-shortcut.js    cria os atalhos do Menu Iniciar e da Área de Trabalho (npm run shortcut)
assets/                     ícone do app (janela e barra de tarefas)
```

Para redesenhar o ícone, edite a grade em `scripts/make-icon.js` e rode `npx electron scripts/make-icon.js`.

CSS muda na hora ao salvar; scripts de `src/inject/` e o `preload-game.js` entram ao recarregar o painel (↻); o `src/main.js` pede fechar e abrir o app.

### Verificação

```powershell
npm run check
```

Confere a sintaxe de todos os `.js` e as chaves dos `.css` sem abrir o jogo. O mesmo roda no GitHub Actions a cada push.

### Variáveis de ambiente

| Variável | Para quê |
|---|---|
| `PB_DEBUG=1` ou `--pb-debug` | Repete no terminal os avisos e erros do console dos painéis, as navegações e as chamadas de login. |
| `PB_RECORD=1` ou `--pb-record` | Liga o gravador: salva em `%APPDATA%\poke-board\debug\` os endpoints chamados, um exemplo de cada resposta JSON (sem tokens), o mapa do DOM e um print de cada tela nova. Criar `debug\capturar` tira um print na hora. |
| `PB_GAME_URL` | Abre uma página falsa no lugar do jogo, para testar. Use junto com `--user-data-dir` para não mexer nas sessões de verdade. |

```powershell
$env:PB_DEBUG = '1'; $env:PB_RECORD = '1'; npm.cmd start
```

Como testar sem o jogo: suba uma página local com a mesma estrutura de DOM (os mapas gravados pelo `PB_RECORD` ajudam) e rode:

```powershell
$env:PB_GAME_URL = 'http://127.0.0.1:5199/play'; npx electron . --user-data-dir="$env:TEMP\pokeboard-teste"
```

### Design

O visual segue o [design system PokeBoard Retro](docs/design-system.md): carcaça vermelha, tela escura, moldura de pixel e as 18 cores de tipo como dado.

## Aviso

Projeto de fã, sem fins lucrativos e sem vínculo com Poke Idle World, Nintendo, Game Freak, Creatures ou The Pokémon Company. Pokémon e os nomes relacionados são marcas dos seus donos. Nenhuma arte do jogo é distribuída neste repositório.

## Licença

Todos os direitos reservados. O código está público para consulta; uso, cópia ou redistribuição dependem de autorização do autor.
