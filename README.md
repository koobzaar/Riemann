<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p>Augment and item picks for League of Legends ARAM: Mayhem,<br />ranked for the match you are in.</p>

  <p><i>made by the math nerds</i></p>

  <p><sub><b>English</b> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a></sub></p>
</div>

Riemann reads your match and tells you which augment to take and what to buy next. Every call shows its statistics and its mechanics, so you can check it. In development, tuned on patch 16.24.

> **Private backend:** This repository contains the open-source Windows overlay client only. Recommendations are served by our private backend (hosted separately in a private repository) and require an access key from the maintainer.

## What it looks like

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="Badges above three augment cards" width="720" />
</p>

<p align="center">Each augment card gets a badge with its icon, rank among the champion's augments, item pivots and empirical trios. Hovering a card opens its 90% win-rate interval plot and mechanical power comparison beside the offer.</p>

<p align="center">
  <img src="assets/overlay/build-why.png" alt="Build panel and an item's ledger" width="720" />
</p>

<p align="center">The Graphite Build panel and item ledger: next purchase, interactive alternatives with diverging win-rate bars, starter Tear prompts, sell/swap suggestions, boots and confidence breakdown.</p>

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="Defense card" width="480" />
</p>

<p align="center">The defense row: Armor, Magic Resist and Health by effective health per gold after enemy penetration, plus a per-enemy breakdown on hover.</p>

## Quick start

You need Windows 10 or 11. Recommendations come from our private hosted backend, which answers only players with an access key — ask the maintainer for one.

### 1. Install the client

Run `Riemann_0.1.0_x64-setup.exe`. It installs per user, with no admin rights.

To build it yourself you need [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 22.18+ and the [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload, which Rust links with.

```powershell
cd client/app
npm ci
npx tauri build
# client/target/release/bundle/nsis/Riemann_0.1.0_x64-setup.exe
```

Set `RIEMANN_DEFAULT_BACKEND` before building to make another backend address the default.

### 2. Connect and play

Riemann sits in the notification area. Click it to open the controls window, enter the backend address and your access key, and save. The same window sets the language and fixes a misread card title.

- Play borderless at 1920×1080 or 2560×1440. At other resolutions Riemann reads nothing and shows no recommendations.
- Card titles are read in English or Portuguese. A game in another language is read in the language set in the controls window, so pick the one the game shows.
- Windows reads the titles with that language's OCR pack. The controls window tells you when it is missing, and an admin PowerShell adds it, for example `Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'`.

## How it works

1. A catalog sync pulls the patch's champions, items and augments from CommunityDragon, item and Core build statistics from OP.GG and ARAM: Mayhem augment win/game counts and empirical trios from [aramgg.com](https://aramgg.com), fits the win-rate model and the posteriors and writes a new SQLite snapshot. The swap is atomic, so a failed sync keeps the previous snapshot.
2. During a match, the Windows client reads your champion, items, stats and both teams from Riot's Live Client Data API. When an augment offer appears, it reads the card titles from the game window with Windows OCR and resolves them against the catalog.
3. The client asks the backend for a ranking and draws it in a click-through overlay. The overlay excludes itself from screen capture, so it stays out of recordings and streams, and it stays hidden until its page has loaded.

Our backend is private, runs on our server, and answers only clients that send a valid access key. The client talks only to that backend, to the game on your machine and to CommunityDragon for item and augment icons, and it never reads the game's memory.

## Development

The client lives in `client/` ([AGENTS.md](client/AGENTS.md) has the rules, [ARCHITECTURE.md](client/ARCHITECTURE.md) the design). The backend is developed in a private repository.

```powershell
cargo test --workspace
cd app; npm ci; npm run check; npm test
npx tauri dev
```

The client's tests run its detector and Windows OCR on frames recorded from real matches, its engine on a recorded Live Client reading and its parsing on real backend responses, and render the overlay's components from the views the engine draws.

## Data attribution and legal

ARAM: Mayhem augment win-rate statistics and empirical augment trios are powered by [aramgg.com](https://aramgg.com) via the ARAMGG Developer API (Community Attribution tier). Game assets, champions, items and augments come from [CommunityDragon](https://communitydragon.org), and item / Core build statistics come from [OP.GG](https://op.gg).

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
