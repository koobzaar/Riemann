<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p><b>내 빌드에 맞는 증강과 다음에 살 아이템을 한눈에.</b><br />
  리그 오브 레전드용 실시간 Windows 오버레이</p>

  <p>
    <a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.0/Riemann_0.3.0_x64-setup.exe"><b>⬇ Windows용 다운로드 (v0.3.0)</b></a>
    ·
    <a href="#빠른-시작">빠른 시작</a>
    ·
    <a href="MATH.md">계산 원리 (영어)</a>
    ·
    <a href="https://github.com/koobzaar/Riemann/releases/latest">모든 버전</a>
  </p>

  <p><sub>ARAM: Mayhem, Arena · 무료 · 계정 불필요 · 16.24 패치 · <i>made by the math nerds</i></sub></p>

  <p><sub><a href="README.md">English</a> · <b>한국어</b> · <a href="README.zh-CN.md">简体中文</a></sub></p>
</div>

> **한국어 클라이언트는 아직 지원하지 않습니다.** 오버레이는 영어, 포르투갈어, 중국어 간체로 표시되며, 증강 카드 이름도 이 세 언어의 게임에서만 읽습니다. 이 문서의 이미지와 이름은 영어 기준입니다.

<p align="center">
  <img src="assets/overlay/offer.png" alt="증강 카드 세 장과 그 위의 평가. Upgrade Collector가 +6.1로 최선의 선택이고, Goliath는 −2.5로 인기 함정입니다. 양옆 패널은 빌드에 주는 영향과 수치의 근거를 보여 줍니다." width="960" />
  <br /><sub>증강 선택 화면의 오버레이. 이 문서의 이미지는 모두 예시 수치입니다.</sub>
</p>

## 딱 맞는 증강 고르기

답은 각 카드 위에 있습니다. 숫자 하나, 이유 하나입니다. 여기서 **Upgrade Collector**는 이미 가지고 있는 Yun Tal Wildarrows와 잘 맞아 승률을 **6.1**%p 올립니다. **Goliath**는 많이 선택되지만 승률을 2.5%p 떨어뜨립니다.

양옆 패널은 그다음 두 가지 질문에 답합니다.

- **내 빌드는 어떻게 바뀌나?** The Collector가 Infinity Edge보다 앞으로 옵니다. 여기에 Soul Siphon까지 얻으면 승률 58%인 트리오가 완성됩니다.
- **왜 이 증강인가?** 경기 결과, 내 아이템, 증강 자체가 각각 얼마나 기여했는지 보여 줍니다.

<details>
<summary><b>+6.1이면 이길 확률이 얼마나 되나요?</b></summary>

Riemann은 모든 선택을 같은 기준으로 비교할 수 있도록 50%에서 시작합니다. +6.1%p짜리 증강은 이 기준에서 <b>56.1%</b>가 됩니다. 실제 승률은 플레이어, 팀 조합, 게임 상황에 따라서도 달라집니다.

[경기 기록과 내 빌드를 결합하는 방법 보기 (영어)](MATH.md#mayhem)

</details>

## 죽었을 때 무엇을 살지 바로 확인

<p align="center">
  <img src="assets/overlay/build.png" alt="빌드 패널. 다음 아이템은 +6.3인 Infinity Edge이며 620골드가 더 필요합니다. 아래에는 대안 세 가지, 신발, 방어 정보가 있고, 옆에는 Infinity Edge를 고른 이유와 상대 팀의 피해 유형이 있습니다." width="720" />
</p>

패널은 죽으면 저절로 열리고, 전투로 돌아가면 작은 띠로 접힙니다. 다음 아이템을 둘러싼 고리는 골드가 모일수록 채워지고, 살 수 있게 되면 초록색으로 바뀝니다.

탭을 끌면 패널을 옮길 수 있고, 모서리를 당기면 크기를 바꿀 수 있습니다. 이유가 궁금할 때는 **Details**를 여세요. Riemann이 마지막 배치를 기억합니다.

- **빌드가 게임을 따라갑니다.** 증강 때문에 다른 아이템이 더 좋아지면 Riemann이 아이템을 바꾸고 이유를 알려 줍니다. **Undo**를 누르면 원래 아이템으로 돌아갑니다. 골드가 많거나 적다고 계획이 바뀌지는 않습니다.
- **접전은 접전으로 보여 줍니다.** 막대는 추정치가 얼마나 빗나갈 수 있는지를 나타냅니다. The Collector보다 나을 확률이 64%라면 근소한 우위이고, 60% 미만이면 Riemann은 동률로 표시합니다.
- **방어 효율은 이번 상대 팀을 기준으로 계산합니다.** 상대의 관통력을 반영하면 방어력 78은 여기서 61만큼의 효과를 냅니다. 그래도 같은 골드로 체력을 살 때보다 1.6배 더 잘 막아 줍니다.

<p align="center">
  <img src="assets/overlay/moments.png" alt="세 가지 장면. Rod of Ages보다 Tear of the Goddess를 먼저 사고, 완성된 빌드에서는 Yun Tal Wildarrows를 팔아 Runaan's Hurricane을 사며, 작은 띠는 Infinity Edge를 살 수 있다고 알려 줍니다." width="680" />
  <br /><sub>Tear는 일찍 사세요. 빌드가 완성되면 아이템을 교체하세요. 싸우는 동안에는 작은 띠만 남습니다.</sub>
</p>

## Arena에서는 4위 이내를 목표로

<p align="center">
  <img src="assets/overlay/arena.png" alt="Jax의 Arena 패널. 다음 아이템은 4위 이내 확률을 5.4%p 올리는 Trinity Force이며 지금 살 수 있습니다. 옆에는 이 아이템의 기록과 다음 상대 팀의 아이템, 증강, 피해 유형이 있습니다." width="680" />
</p>

Arena의 숫자는 그 선택이 **4위 이내에 들 확률**을 얼마나 올리는지를 뜻합니다. Riemann은 증강, 전설 아이템, 프리즘 아이템, 능력치 모루의 순위를 매기고, 다음에 만날 팀에 더 큰 비중을 둡니다.

오래 살아남은 팀일수록 아이템을 더 많이 사기 때문에, 후반 아이템은 실제보다 강해 보입니다. Riemann은 아이템의 기록을 보여 주고, **지금** 샀을 때 얻는 이득은 따로 추정합니다.

<p align="center">
  <img src="assets/overlay/stats.png" alt="능력치 조각 세 장. 공격 속도가 1.10에서 1.34로 올라 피해량이 17% 늘어나는 최선의 선택입니다. 체력은 14% 늘어납니다. 치명타 확률은 이미 100%라서 더 오르지 않습니다." width="860" />
  <br /><sub>능력치 모루: 각 조각이 지금 내 챔피언에게 무엇을 바꾸는지 보여 줍니다.</sub>
</p>

**능력치 모루**에서는 지금 가진 아이템과 증강을 기준으로 각 능력치의 효과를 보여 줍니다. 여기서는 공격 속도가 1.10에서 1.34로 올라 피해량이 17% 늘어납니다. 이미 한계에 도달한 능력치는 그렇게 표시합니다.

<kbd>Tab</kbd>을 누르면 점수판에 보이는 증강과 레벨이 갱신됩니다.

<details>
<summary><b>다시 뽑을 가치가 있을까요?</b></summary>

카드마다 따로 다시 뽑을 수 있습니다. Riemann은 화면에서 가장 좋은 증강과, 그것을 다시 뽑은 뒤 갖게 될 결과를 비교합니다. 이때 결과는 **새 카드와 화면의 두 번째로 좋은 카드 중 더 나은 쪽**입니다. 두 번째 카드가 1점이고, 남은 카드 네 장이 각각 0, 1, 2, 3점이라고 해 봅시다.

```math
\text{다시 뽑은 뒤}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

가장 좋은 카드가 1.5점이면 Riemann은 다시 뽑기를 권하고, 2점이면 그대로 두라고 합니다. 나머지 두 장은 가장 좋은 카드를 잃지 않고 다시 뽑을 수 있습니다. 그래서 평균 1점 이상 이득이면 그 두 장부터 다시 뽑으라고 알려 줍니다. [전체 카드 풀 계산 보기 (영어)](MATH.md#offers-and-rerolls)

</details>

## 빠른 시작

**Windows 10 또는 11**이 필요하며, 리그 오브 레전드를 **테두리 없음** 모드, **1920×1080** 또는 **2560×1440** 해상도로 실행해야 합니다.

1. [Riemann을 다운로드](https://github.com/koobzaar/Riemann/releases/download/v0.3.0/Riemann_0.3.0_x64-setup.exe)해 설치 프로그램을 실행하세요. 현재 사용자 계정에만 설치됩니다. 설치 프로그램에 Windows 게시자 인증서가 없어 SmartScreen 경고가 나타날 수 있습니다.
2. Riemann을 여세요. 창에서 오버레이가 켜져 있는지 확인할 수 있고, 창을 닫아도 시스템 트레이에 남아 있습니다. 언어, 테마, 오버레이 크기도 여기서 바꿉니다.
3. **ARAM: Mayhem** 또는 **Arena**를 시작하세요. 게임이 로드되면 오버레이가 나타납니다.

Riemann은 **영어**, **포르투갈어**, **중국어 간체**를 지원합니다. 시작할 때와 30분마다 GitHub에서 업데이트를 확인하고, 서명을 검증한 뒤 리그 오브 레전드가 꺼져 있을 때 설치합니다. v0.2.1보다 이전 버전이라면 현재 버전을 한 번 직접 설치하세요.

<details>
<summary>카드 이름을 읽지 못할 때</summary>

Riemann은 Windows에 내장된 문자 인식을 사용해 게임 언어로 카드를 읽습니다. 해당 언어 팩이 없으면 창에서 알려 줍니다. 추가하려면 관리자 PowerShell 창에서 게임 언어에 맞는 줄을 실행하세요.

```powershell
Add-WindowsCapability -Online -Name 'Language.OCR~~~en-US~0.0.1.0'
Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'
Add-WindowsCapability -Online -Name 'Language.OCR~~~zh-CN~0.0.1.0'
```

그래도 읽지 못하는 카드는 Riemann 창에 이름을 입력하세요.

</details>

## 작동 방식

1. **게임을 읽습니다.** 오픈소스 Windows 클라이언트가 Riot의 로컬 Live Client Data API로 챔피언, 아이템, 골드, 능력치, 양 팀 정보를 읽습니다. 카드 이름은 Windows 문자 인식으로 읽습니다. Arena에서는 라운드, 팀 체력, 점수판도 읽습니다.
2. **선택지의 순위를 매깁니다.** 클라이언트가 게임 상태를 백엔드로 보내면, 백엔드가 16.24 패치의 경기 결과와 내 빌드의 메커니즘을 결합합니다. 마나가 체력으로 바뀌는 것 같은 능력치 변환을 계산하고, 실제 게임에서 어떤 증강 트리오가 잘 맞았는지도 확인합니다.
3. **근거를 보여 줍니다.** 화면의 모든 숫자에는 이유, 표본 수, 오차 범위가 함께 나옵니다.

클라이언트는 백엔드, Riot의 로컬 API, 아이콘을 제공하는 CommunityDragon, 업데이트를 제공하는 GitHub에 연결합니다. 게임 메모리는 읽거나 수정하지 않습니다. 플레이어 이름은 내 PC 밖으로 나가지 않습니다. 오버레이는 화면 캡처에서 제외되도록 Windows에 요청합니다.

## 개발

Windows 클라이언트는 [`client/`](client/)에 있습니다. [아키텍처](client/ARCHITECTURE.md)와 [기여 가이드](client/AGENTS.md)를 참고하세요(영어). 추천 엔진은 비공개입니다. 저장소 루트에서 다음을 실행하세요.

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
<summary>소스에서 Windows 설치 프로그램 빌드하기</summary>

[Rust](https://rustup.rs)(stable), [Node.js](https://nodejs.org) 22.18+, 그리고 **C++를 사용한 데스크톱 개발** 워크로드를 포함한 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)가 필요합니다.

```powershell
cd client/app
npm ci
$env:RIEMANN_DEFAULT_BACKEND = "https://35-211-234-65.sslip.io"
npx tauri build
# Output: client/target/release/bundle/nsis/Riemann_0.3.0_x64-setup.exe
```

</details>

## 데이터 출처 및 법적 고지

ARAM: Mayhem 증강 승률 통계와 증강 트리오 데이터는 ARAMGG Developer API(Community Attribution 등급)를 통해 [aramgg.com](https://aramgg.com)이 제공합니다. 게임 에셋, 챔피언, 아이템, 증강은 [CommunityDragon](https://communitydragon.org)에서, 아이템 / 코어 빌드와 Arena 통계는 [OP.GG](https://op.gg)에서 가져옵니다.

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
