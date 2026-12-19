<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p>리그 오브 레전드 ARAM: Mayhem에서<br />지금 하는 게임에 맞춘 증강·아이템 순위.</p>

  <p><i>made by the math nerds</i></p>

  <p>
    <a href="https://github.com/koobzaar/Riemann/releases/latest/download/Riemann_0.2.0_x64-setup.exe"><b>⬇ Windows용 다운로드 (v0.2.0)</b></a>
    ·
    <a href="https://github.com/koobzaar/Riemann/releases/latest">Releases</a>
  </p>

  <p><sub><a href="README.md">English</a> · <b>한국어</b> · <a href="README.zh-CN.md">简体中文</a></sub></p>
</div>

Riemann은 진행 중인 ARAM: Mayhem 게임을 읽고 어떤 증강을 고를지, 다음에 무엇을 살지 승률 변화(**pp**)와 함께 알려 줍니다. 모든 판단은 통계와 메커니즘을 함께 보여 주므로 직접 확인할 수 있습니다. **16.24** 패치 기준입니다.

> **비공개 백엔드, 누구나 무료 연결:** 이 저장소에는 오픈소스 Windows 오버레이 클라이언트만 포함되어 있습니다. 추천 엔진은 별도의 비공개 저장소에서 개발되며, **`https://35-211-234-65.sslip.io`** 에서 공개 호스팅되므로 **접근 키 없이 누구나 연결해 사용할 수 있습니다.**

오버레이 화면과 증강 카드 인식(OCR)은 현재 영어와 포르투갈어만 지원합니다. 한국어나 중국어 클라이언트에서는 증강 이름을 읽지 못합니다. 이 문서의 챔피언, 아이템, 증강 이름은 영어 클라이언트 표기를 따릅니다.

## Riemann만의 차별점

대부분의 오버레이는 고정 티어표나 단순 픽률 통계만 보여 줍니다. 하지만 ARAM: Mayhem에서는 증강 하나만으로 스탯 변환과 아이템 시너지가 완전히 달라집니다.

- **모든 증강·챔피언 스킬셋·시너지 매핑:** 16.24 패치의 모든 ARAM: Mayhem 증강, 챔피언 키트, 아이템 효과와 스탯 변환 연쇄(공격 속도 → 치명타 피해, 마나 → 체력/주문력, AD ↔ AP, 치명타 초과 변환, 아이템 가속 등)를 직접 매핑해 추천 계산에 반영합니다.
- **메커니즘 + 실제 승률 결합:** 실제 16.24 승률 데이터와 검증된 증강 트리오에 현재 빌드·선택한 증강·상대 조합의 메커니즘을 함께 반영하여, 이론상 딜만 높아 보이는 함정 선택을 걸러냅니다.
- **투명한 근거 카드:** 카드에 마우스를 올리면 유효 표본 수, 90% 승률 구간, 이론 피해량 비교, 표본 편향 민감도, 상대 관통력 반영 방어 효율까지 모두 확인할 수 있습니다.

## 실제 게임 화면 (16.24 패치)

### 1. 실제 승률 기여도(pp), 파트너별 시너지 및 메커니즘 상세 분해

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="실제 Ryze 16.24 증강 선택 오버레이" width="820" />
</p>

실제 **Ryze** 선택 화면(*Rod of Ages*, *Archangel's Staff*, *Mind to Matter* 보유): **Overflow**가 **+9.4 pp** (**Base +4.4 pp · Synergies +5.1 pp**)로 1위이며, *Mind to Matter (+3.0 pp)*, *Archangel's Staff (+1.0 pp / +19%)*, *Rod of Ages (+1.0 pp / +16%)* 등 각 시너지의 기여도가 한 줄씩 투명하게 표시됩니다.

### 2. 증강 시너지 아이템 피벗과 pp · 메커니즘 근거 카드

<p align="center">
  <img src="assets/overlay/build-why.png" alt="실제 Jinx 16.24 빌드 패널과 아이템 근거 카드" width="740" />
</p>

**Big Shot**과 **It's Critical**을 고른 실제 **Jinx** 게임: **Infinity Edge**가 **+9.1 pp**(**+1.2 pp** 기본 + **+8.0 pp** 시너지)로 올라오며, 증강·보유 아이템·상대 조합별 **pp** 기여도와 **+186% Mechanical Power** 세부 내역을 한눈에 보여 줍니다.

### 3. 멀티 루트 오프닝 선택 및 관통력 반영 방어 계산

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="실제 Ezreal 16.24 빌드 루트 선택기와 방어 근거 카드" width="740" />
</p>

실제 **Ezreal** 오프닝 루트(**Tear of the Goddess → Trinity Force → Manamune → Serylda's Grudge +0.17** vs **Hextech Gunblade → Lich Bane → Manamune +0.06**)와 상대의 방어구 관통·물리 관통력·마법 관통력을 모두 반영한 골드당 유효 체력 비교(*Armor 1.18× > Health 1.00× > MR 0.61×*)입니다.

## 다운로드 및 빠른 시작

**Windows 10 또는 11**이 필요하며, **접근 키나 계정은 필요하지 않습니다.**

### 1. 다운로드 및 설치

1. **[Riemann_0.2.0_x64-setup.exe 다운로드](https://github.com/koobzaar/Riemann/releases/latest/download/Riemann_0.2.0_x64-setup.exe)** 를 클릭하거나 **[Releases 페이지](https://github.com/koobzaar/Riemann/releases/latest)** 의 **Assets**에서 `Riemann_0.2.0_x64-setup.exe`를 받으세요.
2. 다운로드한 `Riemann_0.2.0_x64-setup.exe`를 실행합니다(사용자별 설치, 관리자 권한 불필요).
   - *Windows SmartScreen 경고가 뜨면 **추가 정보** → **실행**을 누르세요.*
3. 기본으로 공개 백엔드(`https://35-211-234-65.sslip.io`)에 연결되어 있으므로 별도 설정 없이 바로 사용할 수 있습니다.

<details>
<summary>소스에서 직접 빌드하기</summary>

[Rust](https://rustup.rs)(stable), [Node.js](https://nodejs.org) 22.18 이상, [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)("C++를 사용한 데스크톱 개발" 워크로드)가 필요합니다.

```powershell
cd client/app
npm ci
$env:RIEMANN_DEFAULT_BACKEND = "https://35-211-234-65.sslip.io"
npx tauri build
# 출력: client/target/release/bundle/nsis/Riemann_0.2.0_x64-setup.exe
```

</details>

### 2. 연결하고 플레이

1. **Riemann**을 실행하면 알림 영역(시스템 트레이)에 표시됩니다.
2. 배포된 설치 파일로 설치했다면 이미 **`https://35-211-234-65.sslip.io`** 에 연결되어 있습니다.
3. 이전 버전에서 업데이트하거나 직접 실행한 경우:
   - 시스템 트레이의 **Riemann** 아이콘을 클릭해 제어 창을 엽니다.
   - **Backend address**에 `https://35-211-234-65.sslip.io`를 입력합니다.
   - **Access key**는 비워 둡니다.
   - **Save**를 누르고 게임을 시작합니다.

- **1920×1080** 또는 **2560×1440** 해상도의 **테두리 없는 창 모드**로 플레이하세요.
- 카드 제목은 영어 또는 포르투갈어 Windows OCR 팩으로 읽습니다. 팩이 없으면 제어 창이 관리자 PowerShell 설치 명령을 안내합니다(예: `Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'`).

## 동작 방식

1. 비공개 백엔드는 CommunityDragon, OP.GG, [aramgg.com](https://aramgg.com)의 데이터를 동기화하고 승률 + 메커니즘 모델을 스냅샷으로 적합합니다.
2. 게임 중 Windows 클라이언트가 Riot Live Client Data API와 Windows OCR로 상태를 읽어 `https://35-211-234-65.sslip.io`에 요청합니다.
3. 결과는 녹화·방송 화면 캡처에서 제외되는 클릭 통과 오버레이에 그려지며, 게임 메모리는 전혀 읽지 않습니다.

## 개발

오픈소스 클라이언트는 `client/`에 있습니다([AGENTS.md](client/AGENTS.md), [ARCHITECTURE.md](client/ARCHITECTURE.md)). 백엔드는 비공개 저장소에서 개발됩니다.

```powershell
cargo test --workspace
cd app; npm ci; npm run check; npm test
npx tauri dev
```

## 데이터 출처 및 법적 고지

ARAM: Mayhem 증강 승률 통계와 경험적 증강 트리오는 ARAMGG Developer API(Community Attribution 등급)를 통해 [aramgg.com](https://aramgg.com)이 제공합니다. 게임 에셋, 챔피언, 아이템, 증강은 [CommunityDragon](https://communitydragon.org)에서, 아이템 / Core 빌드 통계는 [OP.GG](https://op.gg)에서 가져옵니다.

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
