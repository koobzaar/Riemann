<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/header-pt-BR-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/readme/header-pt-BR-light.svg" />
  <img src="assets/readme/header-pt-BR-light.svg" alt="Riemann. Feito pelos nerds, para os nerds." width="760" />
</picture>

<p>Um overlay para o <b>ARAM: Caos</b> (Mayhem) e a <b>Arena</b> do League of Legends.<br />
Ele lê a partida que você está jogando e mostra qual augment pegar e o que comprar em seguida.</p>

<p><a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.2/Riemann_0.3.2_x64-setup.exe"><img src="assets/readme/download-pt-BR.svg" alt="Baixar para Windows" height="54" /></a></p>

<p><sub>Windows · Grátis · Sem conta · Patch 16.24 · <a href="#como-instalar">Como instalar</a> · <a href="MATH.md">Matemática (em inglês)</a> · <a href="https://github.com/koobzaar/Riemann/releases/latest">Versões</a></sub></p>

<p><sub><a href="README.md">English</a> · <b>Português</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ko.md">한국어</a></sub></p>

</div>

## Augments

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/pick-narrow.webp" />
    <img src="assets/overlay/pt-BR/pick.webp" alt="A mesma oferta na Ashe com três builds. O histórico de cada carta com ela: Projétil Mágico 0,0, ABELHAS!!! +1,5, Ritmo Crítico +2,2. Com poder de habilidade, Projétil Mágico é a melhor, +3,0. Com itens on-hit, ABELHAS!!! é a melhor, +5,4. Com crítico, Ritmo Crítico é a melhor, +5,7." width="1062" />
  </picture>
</p>

Ashe com três builds e a mesma oferta de três cartas. A linha de cima é o histórico de cada carta com ela. As outras são o que o Riemann mostra depois de ler os itens e os augments que ela tem.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/offer-narrow.webp" />
    <img src="assets/overlay/pt-BR/offer.webp" alt="ABELHAS!!! marcada como a melhor opção, +5,4. Ao lado, as linhas que somam esse número, a margem de erro e a comparação com Ritmo Crítico." width="657" />
  </picture>
</p>

O painel ao lado das cartas abre a conta da melhor opção, ou da carta em que o mouse estiver. ABELHAS!!! começa em +1,5, com 26.105 jogos de Ashe. As abelhas aplicam efeitos on-hit, então Espada do Rei Destruído e Mata-Cráquens somam. Aqueles jogos já incluem o que as abelhas somam nas builds comuns dela, por isso sai 0,9.

A coluna de dano é quanto a mais ela causa antes de morrer, em relação à Ashe sem nenhum item. Quando a melhor carta tem menos de 60% de chance de ser melhor que a segunda, o aviso diz que é quase empate.

<sub>Os números são pontos de taxa de vitória. As partidas desta página são inventadas. Os números delas vieram do servidor no ar em 26 de dezembro de 2026, patch 16.24.</sub>

## Itens

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/build-narrow.webp" />
    <img src="assets/overlay/pt-BR/build.webp" alt="O painel da build. Terminus é o próximo, +7,5, faltando 790 de ouro, seguido de três alternativas e do que protege mais por ouro. Ao lado, os motivos para o Terminus e o dano do time inimigo. Embaixo, a faixa pequena que fica na tela durante a luta." width="812" />
  </picture>
</p>

O painel abre quando você morre e vira uma faixa pequena quando você volta para a luta. O anel em volta do próximo item enche com o seu ouro e fica verde quando já dá para comprar.

Esta Kai'Sa acabou de pegar Incremento, que soma 3,7 ao Terminus. Quando um augment põe outro item na frente, o painel troca, diz por quê e deixa um **Desfazer**. As barras são margens de erro: o Terminus tem 75% de chance de ser melhor que o Dente de Na'Shor.

A defesa é calculada contra o time inimigo. Com a letalidade do Zed e a penetração mágica da Lux, 62 de armadura valem 53 e 41 de resistência mágica valem 37. Aqui, vida protege mais por ouro.

Ele também avisa quando comprar a Lágrima da Deusa cedo e qual item trocar com a build completa. Arraste a aba para mover um painel, ou o canto para mudar o tamanho.

## Arena

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/arena-narrow.webp" />
    <img src="assets/overlay/pt-BR/arena.webp" alt="O painel da Arena com o Jax. Força da Trindade é o próximo item, +9,3 pontos de top 4, e já dá para comprar. Ao lado, o histórico do item e o próximo time, com itens, augments e tipos de dano." width="746" />
  </picture>
</p>

Na Arena, o número é quanto uma escolha soma na chance de terminar entre os quatro primeiros. Vale para augments, itens lendários e prismáticos e bigornas de atributo. O próximo time que você enfrenta pesa mais que os outros.

Times que duram mais compram mais itens, então as compras tardias parecem melhores no histórico do que são. O painel mostra o histórico e calcula à parte quanto o item vale se você comprar agora.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/stats-narrow.webp" />
    <img src="assets/overlay/pt-BR/stats.webp" alt="Três fragmentos de atributo na Jinx. Vida é a melhor opção, de 2.380 para 2.755, 16% a mais. Velocidade de ataque vai de 1,42 para 1,64, com 12% a mais de dano. Acerto crítico não soma nada, porque a chance já está em 100%." width="920" />
  </picture>
</p>

As bigornas de atributo são calculadas no seu campeão do jeito que ele está. Esta Jinx já tem 100% de acerto crítico, então o fragmento de crítico vale 0%.

Aperte <kbd>Tab</kbd> para atualizar os augments e os níveis que aparecem no placar.

<details>
<summary>Rolar de novo</summary>

Cada carta tem a própria rolagem. O Riemann compara o melhor augment da tela com o que você teria depois de rolar essa carta: uma carta nova ou a segunda melhor da tela, a que for melhor. Digamos que a segunda melhor vale 1 ponto e restam quatro cartas, com 0, 1, 2 e 3 pontos.

```math
\text{Depois de rolar}=\frac{1+1+2+3}{4}=1{,}75\ \text{pp}
```

Se a melhor carta vale 1,5 ponto, ele sugere rolar. Se vale 2, sugere ficar com ela. As outras duas podem ser roladas sem perder a melhor, então ele sugere fazer isso primeiro quando soma pelo menos 1 ponto em média. [A conta com todas as cartas possíveis](MATH.md#offers-and-rerolls) está no MATH.md, em inglês.

</details>

## Matemática

Toda escolha começa em ½, que também é onde Riemann esperava encontrar os zeros dele. A nota é o que as partidas passadas dizem dela ($A$) mais o que a sua build muda ($M$).

```math
S=A+M,\qquad \Delta=100\left(\sigma(S)-\tfrac{1}{2}\right)
```

Para ABELHAS!!! na build on-hit, $A=0{,}061$ e $M=0{,}154$.

```math
\Delta=100\left(\sigma(0{,}215)-\tfrac{1}{2}\right)=5{,}4
```

Nessa régua, +5,4 é 55,4%. A chance em uma partida de verdade também depende dos jogadores, dos times e de como ela está.

O resto está em [MATH.md](MATH.md), em inglês: priors de mistura para os augments, correção de seleção para itens que pouca gente compra, valores de Shapley para dividir o crédito e o valor esperado de rolar de novo. Se achar um erro, [abra uma issue](https://github.com/koobzaar/Riemann/issues).

## Como instalar

Você precisa do **Windows 10 ou 11** e do League no modo **Sem Bordas**, em **1024×768** ou mais. O Riemann foi medido em **1920×1080** e **2560×1440**. Em qualquer outro tamanho ou formato ele acha as cartas onde o layout do próprio jogo as coloca, e na Arena não lê a rodada, a vida dos times nem o placar.

1. [Baixe o instalador](https://github.com/koobzaar/Riemann/releases/download/v0.3.2/Riemann_0.3.2_x64-setup.exe) e rode. Ele instala só para o seu usuário. O Windows pode mostrar um aviso do SmartScreen, porque o instalador não tem certificado de editor do Windows.
2. Abra o Riemann. A janela diz se o overlay está ligado, e ele continua na bandeja do sistema depois que você fecha a janela. O idioma, o tema e o tamanho do overlay também ficam ali.
3. Entre na fila de **ARAM: Caos** ou **Arena**. O overlay aparece quando a partida carrega.

O Riemann está em português, inglês e chinês simplificado. Ele procura atualizações no GitHub ao abrir e a cada 30 minutos, confere a assinatura e instala com o League fechado. Se a sua versão for anterior à v0.2.1, instale a atual uma vez.

<details>
<summary>Os nomes das cartas não estão sendo lidos</summary>

O Riemann lê as cartas com o reconhecimento de texto do próprio Windows, no idioma do seu jogo. A janela avisa quando falta o pacote desse idioma. Para instalar, rode a linha do seu idioma em uma janela do PowerShell como administrador.

```powershell
Add-WindowsCapability -Online -Name 'Language.OCR~~~en-US~0.0.1.0'
Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'
Add-WindowsCapability -Online -Name 'Language.OCR~~~zh-CN~0.0.1.0'
```

Se uma carta ainda não for lida, digite o nome dela na janela do Riemann.

</details>

## Como funciona

1. O cliente para Windows, de código aberto, lê seu campeão, itens, ouro, atributos e os dois times pela Live Client Data API local da Riot. O reconhecimento de texto do Windows lê os nomes das cartas. Na Arena, o cliente também lê a rodada, a vida dos times e o placar.
2. Ele manda o estado da partida para o backend, que junta os resultados do patch 16.24 com a mecânica da sua build, como mana que vira vida ou três augments que já funcionaram juntos em jogos reais.
3. A resposta volta com os motivos, o tamanho das amostras e as margens, e o overlay desenha tudo em cima do jogo.

O cliente fala com o backend, com a API local da Riot, com o CommunityDragon para os ícones e com o GitHub para as atualizações. Ele nunca lê nem altera a memória do jogo. Os nomes dos jogadores ficam no seu PC. O overlay pede ao Windows para ficar fora das capturas de tela.

## Desenvolvimento

O cliente para Windows fica em [`client/`](client/). Veja a [arquitetura](client/ARCHITECTURE.md) e o [guia para contribuir](client/AGENTS.md), os dois em inglês. O motor de recomendação é privado. Rode isto na raiz do repositório.

```powershell
cd client
cargo test --workspace
cd app
npm ci
npm run check
npm test
npx tauri dev
```

<details>
<summary>Gerar o instalador a partir do código</summary>

Você precisa do [Rust](https://rustup.rs) (stable), do [Node.js](https://nodejs.org) 22.18+ e do [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) com a carga de trabalho **Desenvolvimento para desktop com C++**.

```powershell
cd client/app
npm ci
$env:RIEMANN_DEFAULT_BACKEND = "https://35-211-234-65.sslip.io"
npx tauri build
# Output: client/target/release/bundle/nsis/Riemann_0.3.2_x64-setup.exe
```

</details>

## Fonte dos dados e aviso legal

As estatísticas de taxa de vitória dos augments do ARAM: Caos e os trios de augments vêm do [aramgg.com](https://aramgg.com), pela ARAMGG Developer API (nível Community Attribution). Os recursos do jogo, campeões, itens e augments vêm do [CommunityDragon](https://communitydragon.org), e as estatísticas de itens / build principal e da Arena vêm do [OP.GG](https://op.gg).

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
