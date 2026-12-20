<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p><b>See which augment fits your build and what to buy next.</b><br />
  A live Windows overlay for League of Legends</p>

  <p><b><a href="#aram-mayhem">ARAM: Mayhem</a></b> &nbsp;·&nbsp; <b><a href="#arena">Arena</a></b></p>

  <p><sub>Free · No account or access key · Patch 16.24 · <i>made by the math nerds</i></sub></p>

  <p>
    <a href="https://github.com/koobzaar/Riemann/releases/latest/download/Riemann_0.2.0_x64-setup.exe"><b>⬇ Download for Windows (v0.2.0)</b></a>
    ·
    <a href="https://github.com/koobzaar/Riemann/releases/latest">All releases</a>
    ·
    <a href="#quick-start">Quick start</a>
    ·
    <a href="MATH.md">The math</a>
  </p>

  <p><sub><b>English</b> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a></sub></p>
</div>

## ARAM: Mayhem

### Would you pass up +96% power?

You're playing **Ryze**. You have Rod of Ages, Archangel's Staff and Mind to Matter. Riemann ranks the three cards as soon as they appear.

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="Ryze's offer. Riemann recommends Overflow and shows how each item and augment contributes." width="880" />
</p>

| Augment | [Mechanical power](MATH.md#mechanical-power) | Estimated win-rate change |
| --- | ---: | ---: |
| **Overflow** | +38% | **+9.4 pp** |
| ADAPt | +31% | −1.5 pp |
| Jeweled Gauntlet | **+96%** | −2.6 pp |

**Take Overflow.** Jeweled Gauntlet wins the damage comparison. Overflow has the stronger record on Ryze, and all three pieces of your build make it better. Mind to Matter alone contributes **+3.0 percentage points (pp)**.

Hover Overflow to see the evidence from **16,526 effective games**. Before you commit, the overlay even previews your next buy, **Whispering Circlet**.

> **How to read the table**
>
> Power estimates how much extra damage Ryze can deal before dying, measured against Ryze with no items or augments. Win-rate points put each pick on a common 50% baseline. **+9.4 pp** means **59.4%** on that scale. Your actual odds depend on the rest of the match.

## Arena

### How can a 54% top-4 rate be a trap?

In Arena, Riemann ranks picks by their estimated effect on a **top-four finish**. In this sample match, Skarner has a 54% historical top-4 rate with **Mystic Punch** across 1,098 games. That trails his other popular picks. **Goliath** reached 59% over 3,667 games.

<p align="center">
  <img src="assets/overlay/arena-offer.png" alt="Arena round eight. Skarner's next opponents get 65% of the weight. Goliath leads and Mystic Punch is flagged as a popular trap." width="880" />
</p>

Riemann gives the next team **65% of the weight** while other opponents remain. Against this lobby, **Goliath** sits **2.4 pp above** the average eligible card and **Mystic Punch** sits **2.4 pp below**. That's a **4.8-point gap** between the two choices.

Press <kbd>Tab</kbd> to update the augments and levels visible on the scoreboard. Riemann catches swaps, too. If two augments share an icon, hover it on the scoreboard to identify the right one. The overlay also ranks legendary, prismatic and stat offers.

### Would you buy the item with a 66% top-4 rate?

It's round eight. With 3,000 gold, Skarner can afford any of these items. Which one would you buy?

| Item | Top-4 rate on Skarner | Games |
| --- | ---: | ---: |
| Thornmail | 66% | 5,132 |
| Jak'Sho, The Protean | 62% | 4,675 |
| Sunfire Aegis | 57% | 5,285 |

<details>
<summary><b>Reveal Riemann's pick</b></summary>

**Sunfire Aegis** comes first at **+2.0 pp** toward a top-four finish, just ahead of Jak'Sho (+1.9) and Thornmail (+1.8).

The historical table has a catch. Teams that survive longer get to buy more items, so a late purchase can look especially strong. Riemann estimates what you gain if you buy each item **right now**. Against this lobby, Sunfire adds **13.0% effective health** and **24.7% damage**.

<p align="center">
  <img src="assets/overlay/arena-shop.png" alt="Skarner's shop. Sunfire Aegis ranks first for this match despite its lower historical top-4 rate." width="620" />
</p>

</details>

### Is a reroll worth it?

Riemann compares the best augment on screen with the **expected best of three fresh cards**. Imagine only four cards remain, with scores of 0, 1, 2 and 3 points. Each draw leaves one card out. Three of the four possible draws include the 3. The fourth still gives you a 2.

```math
\text{Expected best}=\frac{3+3+3+2}{4}=2.75\ \text{pp}
```

With a best card worth 2 points, Riemann would suggest rerolling. With 3, it would keep the offer. [See the calculation for a full pool](MATH.md#offers-and-rerolls).

## Quick start

You need **Windows 10 or 11** and League in **Borderless** mode at **1920×1080** or **2560×1440**.

1. [Download Riemann for Windows](https://github.com/koobzaar/Riemann/releases/latest/download/Riemann_0.2.0_x64-setup.exe) and run the installer. It installs for your user account. Windows may show a SmartScreen warning because the installer is unsigned.
2. Launch Riemann. To change the overlay language, open **Controls** from the system tray and choose **English** or **Portuguese**.
3. Queue for **ARAM: Mayhem** or **Arena**. The overlay appears when the match loads. Hover a card or item to see why it ranks where it does.

<details>
<summary>Connection settings and missing language packs</summary>

The installer connects to the free hosted backend automatically. For an older installation or a local build, open **Controls**, set **Backend address** to `https://35-211-234-65.sslip.io`, leave **Access key** blank and click **Save**. Wait for the connected indicator.

Riemann uses Windows optical character recognition (OCR) to read English and Portuguese card titles. It follows the game language when detected. **Controls** warns you if the matching OCR pack is missing. For Brazilian Portuguese, run this in an administrator PowerShell window.

```powershell
Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'
```

</details>

## Inside a Mayhem build

### Infinity Edge or Bloodthirster on Jinx?

You own **Yun Tal Wildarrows** and picked **Big Shot** and **It's Critical**. Riemann puts **Infinity Edge** at **+9.1 pp** and **Bloodthirster** at **+9.0 pp**. Hover Infinity Edge and the biggest reason stands out. Big Shot alone adds **4.0 pp**.

<p align="center">
  <img src="assets/overlay/build-why.png" alt="Jinx's Infinity Edge breakdown. Big Shot contributes 4.0 points and It's Critical contributes 2.0." width="740" />
</p>

**Why does the breakdown say +9.2 when the card says +9.1?** The breakdown uses a straight line so you can add the pieces. Match history contributes **+1.2 pp** and the mechanics of this build add **+8.0 pp**. The card uses a curve to keep win rates between 0% and 100%.

Near 50%, the curve rises at 25 percentage points per unit of score. Divide the rounded total by 25 to get back to the model's scale, then apply the curve.

```math
100\left(\frac{1}{1+e^{-9.2/25}}-0.5\right)\approx +9.1\ \text{pp}
```

[Follow the calculation from match data to the overlay](MATH.md#mayhem), including how the model handles rare picks, shares credit for synergies and flags close calls.

### How much is armor worth on Ezreal?

Riemann estimates that **87% of incoming damage is physical**. After enemy penetration, Ezreal's 85 armor works like 62 on average. Even then, armor gives **41% more protection per gold** than health.

<details>
<summary>Compare two opening builds and see each enemy's penetration</summary>

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="Ezreal's two opening routes and defense panel. Armor gives 1.41 times the protection per gold of health, and magic resistance gives 0.25 times." width="740" />
</p>

Both routes start with Tear of the Goddess. Choose Trinity Force or Hextech Gunblade and Riemann follows that route as you shop. The defense panel accounts for Jinx's 35% armor penetration, Caitlyn's 10 lethality and Zed's 36 lethality separately.

</details>

## How it works

1. **Read the match.** The open-source Windows client reads your champion, inventory, gold, stats and both teams through Riot's local Live Client Data API. Windows OCR reads the card titles. In Arena, the client also reads the round, team health and scoreboard.
2. **Rank the choices.** The client sends your match state to the configured backend. The private recommendation engine combines patch 16.24 match results with the mechanics of your build. It follows stat conversions like mana into health and attack speed into crit damage, and checks which augment trios have worked together in real games.
3. **Show the evidence.** The click-through overlay puts the ranking on the cards and the next purchase in the Build panel. Hover to inspect the sample size, uncertainty and match-specific effects.

The client talks only to the configured backend, Riot's local API and CommunityDragon for icons. It never reads or modifies game memory. The overlay requests exclusion from screen capture.

## Development

The Windows client lives in [`client/`](client/). See the [architecture](client/ARCHITECTURE.md) and [contributor guide](client/AGENTS.md). Run the following from the repository root.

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
<summary>Build the Windows installer from source</summary>

You need [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 22.18+ and the [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload.

```powershell
cd client/app
npm ci
$env:RIEMANN_DEFAULT_BACKEND = "https://35-211-234-65.sslip.io"
npx tauri build
# Output: client/target/release/bundle/nsis/Riemann_0.2.0_x64-setup.exe
```

</details>

## Data attribution and legal

ARAM: Mayhem augment win-rate statistics and empirical augment trios are powered by [aramgg.com](https://aramgg.com) via the ARAMGG Developer API (Community Attribution tier). Game assets, champions, items and augments come from [CommunityDragon](https://communitydragon.org), and item / Core build and Arena statistics come from [OP.GG](https://op.gg).

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
