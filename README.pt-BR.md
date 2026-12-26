<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/header-pt-BR-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/readme/header-pt-BR-light.svg" />
  <img src="assets/readme/header-pt-BR-light.svg" alt="Riemann. Feito pelos nerds, para os nerds." width="760" />
</picture>

<h3>Sua tier list não sabe o que você comprou. O Riemann sabe.</h3>

<p>Ele mostra qual augment pegar e o que comprar em seguida na partida que você está jogando, em cima do jogo.<br />
Para <b>ARAM: Caos</b> (Mayhem) e <b>Arena</b> do League of Legends, no Windows.</p>

<p><a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.1/Riemann_0.3.1_x64-setup.exe"><img src="assets/readme/download-pt-BR.svg" alt="Baixar para Windows" height="54" /></a></p>

<p><sub>Grátis · Sem conta e sem chave de API · 6 MB · Patch 16.24 · <a href="#como-instalar">Como instalar</a> · <a href="MATH.md">A matemática (em inglês)</a> · <a href="https://github.com/koobzaar/Riemann/releases/latest">Todas as versões</a></sub></p>

<p><sub><a href="README.md">English</a> · <b>Português</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ko.md">한국어</a></sub></p>

</div>

## Mesmo campeão, mesmas três cartas, três respostas certas

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/pick-narrow.webp" />
    <img src="assets/overlay/pt-BR/pick.webp" alt="A mesma oferta na Kai'Sa em três partidas. Só pela taxa de vitória: ADAPte-se +0,8, Incremento +0,5, Iluminando! −0,1. Com build on-hit, Incremento é a melhor, +4,0. Com build de AP, ADAPte-se é a melhor, +2,6. Com a build de AP e outros dois augments, Iluminando! é a melhor, +7,6." width="1062" />
  </picture>
</p>

Você está de Kai'Sa e aparecem estes três augments prateados. Olhando só a taxa de vitória, você pega ADAPte-se em toda partida. O Riemann olha antes o que você tem, e cada carta acaba sendo a certa em uma partida diferente.

**Iluminando!** tem o pior histórico das três, −0,1. Se você já tem Arma Etérea e Recursão, ela passa a valer **+7,6**.

<sub>As partidas desta página são exemplos. Os números vieram do servidor no ar em 26 de dezembro de 2026, patch 16.24, e quem desenhou os painéis foi o próprio overlay. No Caos, são pontos de taxa de vitória.</sub>

## O Riemann ao lado de uma tier list

| | Uma tier list | Riemann |
| :-- | :-- | :-- |
| Seus itens, ouro e augments | Não enxerga | Lê da partida |
| A resposta | Uma por campeão | Muda com a sua build |
| De onde ela vem | Uma letra ou uma taxa de vitória | Uma linha por motivo, e as linhas somam o total |
| Quanta certeza tem | Raramente diz | Uma margem e a chance de ganhar da segunda opção |
| Duas opções parecidas | Põe uma na frente mesmo assim | Diz que é quase empate |
| Armadura, resistência mágica ou vida | Você decide | Quanto cada uma protege por ouro contra este time |
| Rolar de novo na Arena | Você decide | Sua melhor carta contra a média de uma nova rolagem |
| Onde você lê | Quase sempre em outra janela | Em cima do jogo |

## Todo número mostra a conta

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/offer-narrow.webp" />
    <img src="assets/overlay/pt-BR/offer.webp" alt="Iluminando! marcada como a melhor opção, +7,6. Ao lado, as linhas que somam esse número, a margem de erro, o que acontece com a build e a comparação com as outras duas cartas." width="968" />
  </picture>
</p>

Em cima de cada carta tem um número e um motivo. Os painéis ao lado mostram a conta, e as linhas somam o total. Iluminando! começa em −0,1, com 4.893 jogos. Arma Etérea soma 4,5, Recursão soma 4,0 e o dano a mais soma 0,9. Depois saem 1,7, porque esses jogos já tinham contado uma parte disso. No fim dá +7,6.

Toda estimativa também tem uma margem: esta pode ser só +3,5 ou chegar a +11,6. Quando duas opções estão perto demais para separar, o Riemann diz que é quase empate.

<details>
<summary><b>O que +7,6 muda na minha chance de ganhar?</b></summary>

O Riemann começa toda escolha em 50%, para você comparar tudo na mesma régua. Um augment que vale +7,6 pontos percentuais fica em **57,6%** nessa régua. Sua chance real também depende dos jogadores, dos times e de como a partida está.

[Veja como o modelo junta o histórico e a sua build (em inglês)](MATH.md#mayhem).

</details>

## Saiba o que comprar antes de renascer

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/build-narrow.webp" />
    <img src="assets/overlay/pt-BR/build.webp" alt="O painel da build. Terminus é o próximo, +7,5, faltando 790 de ouro, seguido de três alternativas e do que protege mais por ouro. Ao lado, os motivos para o Terminus e o dano do time inimigo. Embaixo, a faixa pequena que fica na tela durante a luta." width="812" />
  </picture>
</p>

O painel abre sozinho quando você morre e vira uma faixa pequena quando você volta para a luta. O anel em volta do próximo item enche com o seu ouro e fica verde quando já dá para comprar.

- **A build acompanha a partida.** Incremento, o augment que você acabou de pegar, soma 3,7 pontos ao Terminus. Quando um augment deixa outro item melhor, o Riemann troca o item e diz por quê. **Desfazer** traz o antigo de volta. Ele também avisa quando comprar a Lágrima da Deusa cedo e qual item trocar com a build completa.
- **Disputa apertada aparece apertada.** As barras mostram quanto cada estimativa pode errar. O Terminus tem 75% de chance de ser melhor que o Dente de Na'Shor. Abaixo de 60%, o Riemann chama de quase empate.
- **A defesa é medida contra este time.** Com a letalidade do Zed e a penetração mágica da Lux, seus 62 de armadura valem 53 e seus 41 de resistência mágica valem 37. Aqui, vida protege mais por ouro.

Arraste a aba para mover um painel e puxe o canto para mudar o tamanho. O Riemann lembra como você deixou.

## Na Arena, jogue pelo top 4

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/arena-narrow.webp" />
    <img src="assets/overlay/pt-BR/arena.webp" alt="O painel da Arena com o Jax. Força da Trindade é o próximo item, +9,3 pontos de top 4, e já dá para comprar. Ao lado, o histórico do item e o próximo time, com itens, augments e tipos de dano." width="746" />
  </picture>
</p>

O número é quanto uma escolha soma na sua chance de **terminar entre os quatro primeiros**. O Riemann ordena augments, itens lendários e prismáticos e bigornas de atributo, e dá mais peso ao próximo time que você vai enfrentar.

Times que sobrevivem mais compram mais itens, então as compras tardias parecem mais fortes do que são. O Riemann mostra o histórico do item e estima à parte quanto você ganha comprando **agora**.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pt-BR/stats-narrow.webp" />
    <img src="assets/overlay/pt-BR/stats.webp" alt="Três fragmentos de atributo na Jinx. Vida é a melhor opção, de 2.380 para 2.755, 16% a mais. Velocidade de ataque vai de 1,42 para 1,64, com 12% a mais de dano. Acerto crítico não soma nada, porque a chance já está em 100%." width="920" />
  </picture>
</p>

Nas **bigornas de atributo**, você vê o que cada atributo faz no seu campeão com os itens e augments que já tem. Esta Jinx está com 100% de acerto crítico, então outro fragmento de crítico não soma nada, e o aviso em cima da carta diz isso.

Aperte <kbd>Tab</kbd> para atualizar os augments e os níveis que aparecem no placar.

<details>
<summary><b>Vale a pena rolar de novo?</b></summary>

Cada carta tem a própria rolagem. O Riemann compara o melhor augment da tela com o que você teria depois de rolar essa carta: **uma carta nova ou a segunda melhor da tela, a que for melhor**. Imagine que a segunda melhor vale 1 ponto e restam quatro cartas, com 0, 1, 2 e 3 pontos.

```math
\text{Depois de rolar}=\frac{1+1+2+3}{4}=1{,}75\ \text{pp}
```

Se a melhor carta vale 1,5 ponto, o Riemann sugere rolar. Se vale 2, sugere ficar com ela. Dá para rolar as outras duas sem perder a melhor, então ele lembra você de fazer isso primeiro quando soma pelo menos 1 ponto em média. [Veja a conta com todas as cartas possíveis (em inglês)](MATH.md#offers-and-rerolls).

</details>

## Para os nerds

ARAM quer dizer All Random, All Mid. A gente levou o *Random* para o lado pessoal.

A nota de uma escolha soma o que as partidas passadas dizem dela ($A$) com o que a sua build muda ($M$). Toda escolha começa em ½, a reta onde Bernhard Riemann esperava encontrar todos os zeros interessantes da função dele. A nossa é mais fácil de conferir.

```math
S=A+M,\qquad \Delta=100\left(\sigma(S)-\tfrac{1}{2}\right)
```

Para Iluminando!, no fim da primeira imagem, $A=-0{,}004$ e $M=0{,}311$.

```math
\Delta=100\left(\sigma(0{,}307)-\tfrac{1}{2}\right)=7{,}6
```

O resto está em [MATH.md](MATH.md), em inglês: priors de mistura para os augments, correção de seleção para itens que pouca gente compra, valores de Shapley para dividir o crédito e o valor esperado de rolar de novo. Se achar um erro, [abra uma issue](https://github.com/koobzaar/Riemann/issues).

<details>
<summary><b>O que é a logo?</b></summary>

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
  <img src="assets/logo.svg" alt="A logo do Riemann: três cartas presas em anel, uma delas verde" width="96" />
</picture>

Três cartas que seguram umas às outras, porque não dá para julgar uma sem as outras. A verde é a sua escolha.

</details>

## Como instalar

Você precisa do **Windows 10 ou 11** e do League no modo **Sem Bordas**, em **1920×1080** ou **2560×1440**.

1. [Baixe o Riemann](https://github.com/koobzaar/Riemann/releases/download/v0.3.1/Riemann_0.3.1_x64-setup.exe) e rode o instalador. Ele instala só para o seu usuário. O Windows pode mostrar um aviso do SmartScreen, porque o instalador não tem certificado de editor do Windows.
2. Abra o Riemann. A janela diz se o overlay está ligado, e ele continua na bandeja do sistema depois que você fecha a janela. O idioma, o tema e o tamanho do overlay também ficam ali.
3. Entre na fila de **ARAM: Caos** ou **Arena**. O overlay aparece quando a partida carrega.

O Riemann fala **português**, **inglês** e **chinês simplificado**. Ele procura atualizações no GitHub ao abrir e a cada 30 minutos, confere a assinatura e instala com o League fechado. Se a sua versão for anterior à v0.2.1, instale a atual uma vez.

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

1. **Lê a partida.** O cliente para Windows, de código aberto, lê seu campeão, inventário, ouro, atributos e os dois times pela Live Client Data API local da Riot. O reconhecimento de texto do Windows lê os nomes das cartas. Na Arena, o cliente também lê a rodada, a vida dos times e o placar.
2. **Ordena as escolhas.** O cliente manda o estado da partida para o backend, que junta os resultados do patch 16.24 com a mecânica da sua build. Ele acompanha conversões de atributo, como mana em vida, e confere quais trios de augments funcionaram juntos em jogos reais.
3. **Mostra os motivos.** Todo número na tela vem com os motivos, o tamanho da amostra e a margem de erro.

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
# Output: client/target/release/bundle/nsis/Riemann_0.3.1_x64-setup.exe
```

</details>

## Fonte dos dados e aviso legal

As estatísticas de taxa de vitória dos augments do ARAM: Caos e os trios de augments vêm do [aramgg.com](https://aramgg.com), pela ARAMGG Developer API (nível Community Attribution). Os recursos do jogo, campeões, itens e augments vêm do [CommunityDragon](https://communitydragon.org), e as estatísticas de itens / build principal e da Arena vêm do [OP.GG](https://op.gg).

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
