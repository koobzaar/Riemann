<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/header-ko-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/readme/header-ko-light.svg" />
  <img src="assets/readme/header-ko-light.svg" alt="Riemann. 너드가 너드를 위해 만들었습니다." width="760" />
</picture>

<p>리그 오브 레전드 <b>ARAM: Mayhem</b>과 <b>Arena</b>용 오버레이입니다.<br />
지금 하는 게임을 읽고, 어떤 증강을 고르고 다음에 무엇을 살지 보여 줍니다.</p>

<p><a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.2/Riemann_0.3.2_x64-setup.exe"><img src="assets/readme/download-ko.svg" alt="Windows용 다운로드" height="54" /></a></p>

<p><sub>Windows · 무료 · 계정 불필요 · 16.24 패치 · <a href="#설치">설치</a> · <a href="MATH.md">계산 원리 (영어)</a> · <a href="https://github.com/koobzaar/Riemann/releases/latest">모든 버전</a></sub></p>

<p><sub><a href="README.md">English</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.zh-CN.md">简体中文</a> · <b>한국어</b></sub></p>

</div>

> [!IMPORTANT]
> **한국어 클라이언트는 아직 지원하지 않습니다.** 오버레이는 영어, 포르투갈어, 중국어 간체로 표시되며, 증강 카드 이름도 이 세 언어의 게임에서만 읽습니다. 이 문서의 이미지와 이름은 영어 기준입니다.

## 증강

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pick-narrow.webp" />
    <img src="assets/overlay/pick.webp" alt="Ashe의 빌드 세 가지에 같은 카드 세 장이 나온 모습. Ashe의 카드별 기록은 Magic Missile 0.0, BEES!!! +1.5, Critical Rhythm +2.2입니다. 주문력 빌드에서는 Magic Missile이 +3.0으로 최선입니다. 온힛 빌드에서는 BEES!!!가 +5.4로 최선입니다. 치명타 빌드에서는 Critical Rhythm이 +5.7로 최선입니다." width="1062" />
  </picture>
</p>

Ashe의 빌드 세 가지에 같은 카드 세 장이 나온 모습입니다. 맨 윗줄은 Ashe가 각 카드로 남긴 기록이고, 나머지 줄은 Riemann이 아이템과 증강을 읽은 뒤 보여 주는 결과입니다.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/offer-narrow.webp" />
    <img src="assets/overlay/offer.webp" alt="+5.4로 최선의 선택으로 표시된 BEES!!!. 옆에는 더하면 이 숫자가 되는 각 줄, 오차 범위, Critical Rhythm과의 비교가 있습니다." width="657" />
  </picture>
</p>

카드 옆 패널은 가장 좋은 카드의 계산 과정을 보여 줍니다. 다른 카드에 마우스를 올리면 그 카드의 계산이 나옵니다. BEES!!!는 Ashe의 26,105게임 기록인 +1.5에서 시작합니다. 벌이 온힛 효과를 적용하므로 Blade of The Ruined King과 Kraken Slayer가 점수를 더합니다. 그 게임들에는 벌이 Ashe의 평소 빌드에 주는 효과가 이미 들어 있으므로 0.9를 뺍니다.

피해량(damage) 열은 죽기 전까지 피해를 얼마나 더 주는지를, 아이템이 없는 Ashe를 기준으로 나타냅니다. 가장 좋은 카드가 두 번째 카드보다 나을 확률이 60% 미만이면 거의 동률이라고 표시합니다.

<sub>수치는 승률 %p입니다. 이 문서의 게임은 지어낸 예시이고, 수치는 2026년 12월 26일에 운영 중인 서버(16.24 패치)에서 받았습니다.</sub>

## 아이템

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/build-narrow.webp" />
    <img src="assets/overlay/build.webp" alt="빌드 패널. 다음 아이템은 +7.5인 Terminus이며 790골드가 더 필요합니다. 아래에는 대안 세 가지와 골드당 더 잘 막아 주는 능력치가 있습니다. 옆에는 Terminus를 고른 이유와 상대 팀의 피해 유형이 있고, 맨 아래에는 전투 중에 남는 작은 띠가 있습니다." width="812" />
  </picture>
</p>

패널은 죽으면 열리고, 전투로 돌아가면 작은 띠로 접힙니다. 다음 아이템을 둘러싼 고리는 골드가 모일수록 채워지고, 살 수 있게 되면 초록색으로 바뀝니다.

이 Kai'Sa는 방금 Juiced를 골랐고, Juiced는 Terminus에 3.7을 더합니다. 증강 때문에 다른 아이템이 앞서면 패널이 아이템을 바꾸고 이유를 알려 주며 **Undo**를 남겨 둡니다. 막대는 오차 범위입니다. Terminus가 Nashor's Tooth보다 나을 확률은 75%입니다.

방어 효율은 상대 팀을 기준으로 계산합니다. Zed의 물리 관통력과 Lux의 마법 관통력을 반영하면 방어력 62는 53만큼, 마법 저항력 41은 37만큼의 효과를 냅니다. 여기서는 같은 골드로 체력을 살 때 더 잘 막아 줍니다.

Tear of the Goddess를 일찍 사야 할 때와 빌드가 완성된 뒤 바꿀 아이템도 알려 줍니다. 탭을 끌면 패널을 옮길 수 있고, 모서리를 당기면 크기를 바꿀 수 있습니다.

## Arena

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/arena-narrow.webp" />
    <img src="assets/overlay/arena.webp" alt="Jax의 Arena 패널. 다음 아이템은 4위 이내 확률을 9.3%p 올리는 Trinity Force이며 지금 살 수 있습니다. 옆에는 이 아이템의 기록과 다음 상대 팀의 아이템, 증강, 피해 유형이 있습니다." width="746" />
  </picture>
</p>

Arena에서 숫자는 그 선택이 4위 이내에 들 확률을 얼마나 올리는지를 뜻합니다. 증강, 전설 아이템, 프리즘 아이템, 능력치 모루에 모두 적용됩니다. 다음에 만날 팀에는 더 큰 비중을 둡니다.

오래 살아남은 팀일수록 아이템을 더 많이 사기 때문에, 후반 아이템의 기록은 실제보다 좋아 보입니다. 패널은 기록을 보여 주고, 지금 샀을 때의 가치는 따로 계산합니다.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/stats-narrow.webp" />
    <img src="assets/overlay/stats.webp" alt="Jinx의 능력치 조각 세 장. 체력이 2,380에서 2,755로 16% 늘어나는 최선의 선택입니다. 공격 속도는 1.42에서 1.64로 올라 피해량이 12% 늘어납니다. 치명타 확률은 이미 100%라서 더 오르지 않습니다." width="920" />
  </picture>
</p>

능력치 모루는 챔피언의 지금 상태를 기준으로 계산합니다. 이 Jinx는 치명타 확률이 이미 100%라서 치명타 조각의 가치는 0%입니다.

<kbd>Tab</kbd>을 누르면 점수판에 보이는 증강과 레벨이 갱신됩니다.

<details>
<summary>다시 뽑기</summary>

카드마다 따로 다시 뽑을 수 있습니다. Riemann은 화면에서 가장 좋은 증강과, 그것을 다시 뽑은 뒤 갖게 될 결과를 비교합니다. 이때 결과는 새 카드와 화면의 두 번째로 좋은 카드 중 더 나은 쪽입니다. 두 번째 카드가 1점이고, 남은 카드 네 장이 각각 0, 1, 2, 3점이라고 해 봅시다.

```math
\text{다시 뽑은 뒤}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

가장 좋은 카드가 1.5점이면 다시 뽑기를 권하고, 2점이면 그대로 두라고 합니다. 나머지 두 장은 가장 좋은 카드를 잃지 않고 다시 뽑을 수 있으므로, 평균 1점 이상 이득이면 그 두 장부터 다시 뽑으라고 권합니다. [전체 카드 풀 계산](MATH.md#offers-and-rerolls)은 MATH.md(영어)에 있습니다.

</details>

## 수학

모든 선택은 ½에서 시작합니다. 리만이 자기 영점들이 있을 것이라고 예상한 자리이기도 합니다. 점수는 지난 게임들의 기록($`A`$)에 내 빌드가 바꾸는 부분($`M`$)을 더한 값입니다.

```math
S=A+M,\qquad \Delta=100\left(\sigma(S)-\tfrac{1}{2}\right)
```

온힛 빌드의 BEES!!!는 $`A=0.061`$, $`M=0.154`$입니다.

```math
\Delta=100\left(\sigma(0.215)-\tfrac{1}{2}\right)=5.4
```

이 기준에서 +5.4는 55.4%입니다. 실제 게임의 승률은 플레이어, 팀 조합, 게임 상황에 따라서도 달라집니다.

나머지는 [MATH.md](MATH.md)(영어)에 있습니다. 증강에 쓰는 혼합 사전분포, 구매가 적은 아이템의 선택 편향 보정, 기여도를 나누는 섀플리 값, 다시 뽑기의 기댓값을 다룹니다. 잘못된 곳을 찾으면 [이슈를 열어 주세요](https://github.com/koobzaar/Riemann/issues).

## 설치

**Windows 10 또는 11**이 필요하며, 리그 오브 레전드를 **테두리 없음** 모드, **1024×768** 이상 해상도로 실행해야 합니다. Riemann은 **1920×1080**과 **2560×1440**에서 측정되었습니다. 그 외의 해상도나 화면 비율에서는 게임 자체의 레이아웃이 카드를 배치하는 위치에서 카드를 찾으며, Arena에서는 라운드, 팀 체력, 점수판을 읽지 않습니다.

1. [설치 프로그램을 다운로드](https://github.com/koobzaar/Riemann/releases/download/v0.3.2/Riemann_0.3.2_x64-setup.exe)해 실행하세요. 현재 사용자 계정에만 설치됩니다. 설치 프로그램에 Windows 게시자 인증서가 없어 SmartScreen 경고가 나타날 수 있습니다.
2. Riemann을 여세요. 창에서 오버레이가 켜져 있는지 확인할 수 있고, 창을 닫아도 시스템 트레이에 남아 있습니다. 언어, 테마, 오버레이 크기도 여기서 바꿉니다.
3. **ARAM: Mayhem** 또는 **Arena**를 시작하세요. 게임이 로드되면 오버레이가 나타납니다.

Riemann은 영어, 포르투갈어, 중국어 간체로 되어 있습니다. 시작할 때와 30분마다 GitHub에서 업데이트를 확인하고, 서명을 검증한 뒤 리그 오브 레전드가 꺼져 있을 때 설치합니다. v0.2.1보다 이전 버전이라면 현재 버전을 한 번 직접 설치하세요.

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

1. Windows 클라이언트는 오픈소스이며, Riot의 로컬 Live Client Data API로 챔피언, 아이템, 골드, 능력치, 양 팀 정보를 읽습니다. 카드 이름은 Windows 문자 인식으로 읽습니다. Arena에서는 라운드, 팀 체력, 점수판도 읽습니다.
2. 클라이언트가 게임 상태를 백엔드로 보내면, 백엔드가 16.24 패치의 경기 결과와 내 빌드의 메커니즘을 결합합니다. 마나가 체력으로 바뀌는 효과나, 실제 게임에서 함께 잘 맞았던 증강 세 개 같은 것들입니다.
3. 결과가 이유, 표본 수, 오차 범위와 함께 돌아오면 오버레이가 게임 화면 위에 그립니다.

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
# Output: client/target/release/bundle/nsis/Riemann_0.3.2_x64-setup.exe
```

</details>

## 데이터 출처 및 법적 고지

ARAM: Mayhem 증강 승률 통계와 증강 트리오 데이터는 ARAMGG Developer API(Community Attribution 등급)를 통해 [aramgg.com](https://aramgg.com)이 제공합니다. 게임 에셋, 챔피언, 아이템, 증강은 [CommunityDragon](https://communitydragon.org)에서, 아이템 / 코어 빌드와 Arena 통계는 [OP.GG](https://op.gg)에서 가져옵니다.

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
