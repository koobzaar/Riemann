<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p>리그 오브 레전드 ARAM: Mayhem에서<br />지금 하는 게임에 맞춘 증강·아이템 순위.</p>

  <p><i>made by the math nerds</i></p>

  <p><sub><a href="README.md">English</a> · <b>한국어</b> · <a href="README.zh-CN.md">简体中文</a></sub></p>
</div>

Riemann은 게임을 읽고 어떤 증강을 고를지, 다음에 무엇을 살지 알려 줍니다. 모든 판단은 통계와 메커니즘을 함께 보여 주므로 직접 확인할 수 있습니다. 개발 중이며 16.24 패치 기준입니다.

> **비공개 백엔드:** 이 저장소에는 오픈소스 Windows 오버레이 클라이언트만 포함되어 있습니다. 추천 데이터는 별도의 비공개 저장소에서 호스팅되는 비공개 백엔드가 제공하며, 관리자가 발급한 접근 키가 필요합니다.

오버레이 화면과 증강 카드 인식(OCR)은 현재 영어와 포르투갈어만 지원합니다. 한국어나 중국어 클라이언트에서는 증강 이름을 읽지 못합니다. 이 문서의 챔피언, 아이템, 증강 이름은 영어 클라이언트 표기를 따릅니다.

## 화면 구성

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="세 증강 카드 위의 배지" width="720" />
</p>

<p align="center">증강 카드마다 배지가 붙습니다. 고를 카드인지 피할 카드인지, 챔피언 전체 증강 중 순위, 어울리는 아이템입니다.</p>

<p align="center">
  <img src="assets/overlay/build-why.png" alt="Build 패널과 아이템 근거 카드" width="720" />
</p>

<p align="center">Build 패널과 아이템 근거 카드: 통계, 메커니즘, 그 합, 판단의 신뢰도.</p>

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="방어 카드" width="480" />
</p>

<p align="center">방어 행: 이 상대 팀 기준으로 골드당 유효 체력으로 비교한 방어력, 마법 저항력, 체력.</p>

## 빠른 시작

Windows 10 또는 11이 필요합니다. 추천은 접근 키가 있는 플레이어에게만 응답하는 호스팅 백엔드에서 오므로, 관리자에게 키를 받으세요.

### 1. 클라이언트 설치

`Riemann_0.1.0_x64-setup.exe`를 실행하세요. 사용자별로 설치되며 관리자 권한이 필요 없습니다.

직접 빌드하려면 [Rust](https://rustup.rs)(stable), [Node.js](https://nodejs.org) 22.18 이상, 그리고 Rust가 링크에 사용하는 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)의 "C++를 사용한 데스크톱 개발" 워크로드가 필요합니다.

```powershell
cd client/app
npm ci
npx tauri build
# client/target/release/bundle/nsis/Riemann_0.1.0_x64-setup.exe
```

빌드 전에 `RIEMANN_DEFAULT_BACKEND`를 설정하면 다른 백엔드 주소가 기본값이 됩니다.

### 2. 연결하고 플레이

Riemann은 알림 영역에 있습니다. 클릭하면 제어 창이 열리며, 백엔드 주소와 접근 키를 입력하고 저장하세요. 같은 창에서 언어를 정하고 잘못 읽힌 카드 제목을 고칠 수 있습니다.

- 1920×1080 또는 2560×1440 해상도의 테두리 없는 창 모드로 플레이하세요. 다른 해상도에서는 아무것도 읽지 않고 추천도 표시하지 않습니다.
- 카드 제목은 영어 또는 포르투갈어로 읽습니다. 게임이 다른 언어이면 제어 창에서 정한 언어로 읽으므로, 게임에 표시되는 언어를 선택하세요.
- Windows는 그 언어의 OCR 팩으로 제목을 읽습니다. 팩이 없으면 제어 창이 알려 주며, 관리자 PowerShell에서 추가할 수 있습니다. 예: `Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'`

## 동작 방식

1. 카탈로그 동기화는 CommunityDragon에서 패치의 챔피언, 아이템, 증강을, OP.GG에서 아이템·Core 빌드 통계를, [aramgg.com](https://aramgg.com)에서 ARAM: Mayhem 증강 승리/게임 수와 경험적 트리오를 가져와 승률 모델과 사후분포를 적합하고 새 SQLite 스냅샷을 씁니다. 교체는 원자적으로 이루어지므로 동기화가 실패하면 이전 스냅샷이 유지됩니다.
2. 게임 중에는 Windows 클라이언트가 Riot의 Live Client Data API에서 챔피언, 아이템, 스탯, 양 팀을 읽습니다. 증강 선택 화면이 나타나면 Windows OCR로 게임 창의 카드 제목을 읽고 카탈로그와 대조합니다.
3. 클라이언트는 그 상태로 백엔드에 순위를 요청하고, 결과를 클릭이 통과되는 오버레이에 그립니다. 오버레이는 화면 캡처에서 스스로를 제외하므로 녹화나 방송에 나타나지 않으며, 화면이 다 불러와지기 전에는 보이지 않습니다.

백엔드는 서버에서 실행되며 접근 키를 보내는 클라이언트에만 응답합니다. 클라이언트는 그 백엔드, 내 컴퓨터의 게임, 그리고 아이템 아이콘을 받는 CommunityDragon과만 통신하며, 게임 메모리는 읽지 않습니다.

## 개발

클라이언트는 `client/`에 있습니다(규칙은 [AGENTS.md](client/AGENTS.md), 설계는 [ARCHITECTURE.md](client/ARCHITECTURE.md)). 백엔드는 비공개 저장소에서 개발합니다.

```powershell
cargo test --workspace
cd app; npm ci; npm run check; npm test
npx tauri dev
```

클라이언트 테스트는 실제 게임에서 녹화한 프레임으로 감지기와 Windows OCR을, 녹화한 Live Client 데이터로 엔진을, 실제 백엔드 응답으로 파싱을 검사하고, 엔진이 그린 화면으로 오버레이 컴포넌트를 렌더링합니다.

## 데이터 출처 및 법적 고지

ARAM: Mayhem 증강 승률 통계와 경험적 증강 트리오는 ARAMGG Developer API(Community Attribution 등급)를 통해 [aramgg.com](https://aramgg.com)이 제공합니다. 게임 에셋, 챔피언, 아이템, 증강은 [CommunityDragon](https://communitydragon.org)에서, 아이템 / Core 빌드 통계는 [OP.GG](https://op.gg)에서 가져옵니다.

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.

Riemann은 Riot Games의 보증을 받지 않았으며 Riot Games 또는 Riot Games 자산의 제작·관리에 공식적으로 관여한 누구의 견해나 의견도 반영하지 않습니다. Riot Games 및 모든 관련 자산은 Riot Games, Inc.의 상표 또는 등록 상표입니다.
