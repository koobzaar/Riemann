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
    <a href="https://github.com/koobzaar/Riemann/releases/download/v0.2.3/Riemann_0.2.3_x64-setup.exe"><b>⬇ Download for Windows (v0.2.3)</b></a>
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

You're **Ryze**. You have Rod of Ages, Archangel's Staff and Mind to Matter. **Jeweled Gauntlet** adds the most damage in a simulated fight. So why does Riemann flag it as a trap?

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="Ryze's offer. Overflow leads at +6.1 pp and previews Actualizer. ADAPt has too few games for a win-rate badge. Jeweled Gauntlet shows +96% power and −2.5 pp." width="820" />
  <br /><sub>These examples replay sample builds through the live backend. The overlay panels are grouped for readability.</sub>
</p>

**Take Overflow.** Its results on Ryze put it **4.1 percentage points (pp)** above the baseline across **35,757 effective games**. Rod of Ages and Archangel's Staff add about **1 point each**. That brings Overflow to **+6.1 pp** and puts **Actualizer** next in the shop.

Jeweled Gauntlet's **+96%** measures [extra damage before dying](MATH.md#mechanical-power), relative to Ryze with no items or augments. Its win-rate estimate is **−2.5 pp**. Those two numbers answer different questions.

<details>
<summary><b>What does +6.1 pp mean for my chances?</b></summary>

Riemann starts every pick at 50% so you can compare them on the same scale. Overflow lands at **56.1%** on that scale. Your actual odds also depend on the players, the teams and how the game is going.

With too little match history, as for ADAPt here, the overlay shows **few games**. You can still compare the modeled damage on hover.

[See how the model combines match history and your build](MATH.md#mayhem).

</details>

## Arena

### How can a 54% top-4 rate be a trap?

In Arena, the goal is a **top-four finish**. Skarner made the top four in **54%** of 1,098 games with Mystic Punch. That sounds promising until you see how often he gets there with other augments. With **Goliath**, he made it in **59%** of 3,667 games.

<p align="center">
  <img src="assets/overlay/arena-offer.png" alt="Skarner in round eight. Goliath leads at +2.4 top-4 points, Courage of the Colossus is level with the average card and Mystic Punch trails at −2.4." width="820" />
</p>

**Goliath gives Skarner 15% more effective health** against this lobby. The model gives the next team **65% of the weight** while other opponents remain. Compared with the average eligible card, Goliath scores **+2.4 pp** and Mystic Punch scores **−2.4 pp**.

Press <kbd>Tab</kbd> to update the augments and levels visible on the scoreboard. Riemann catches swaps, too. If two augments share an icon, hover it on the scoreboard to identify the right one. The overlay also ranks legendary, prismatic and stat offers.

### Would you buy the item with a 66% top-4 rate?

It's round eight. Skarner has **3,000 gold**. His historical top-4 rates favor **Thornmail (66%)** over **Jak'Sho (62%)** and **Sunfire Aegis (57%)**. All three are affordable. Which would you buy?

<details>
<summary><b>Reveal Riemann's pick</b></summary>

**Sunfire Aegis** comes first at **+2.0 pp**, just ahead of Jak'Sho (+1.9) and Thornmail (+1.8).

Teams that survive longer get to buy more items, so a late purchase can look especially strong. Riemann estimates what you gain if you buy each item **right now**. Against this lobby, Sunfire adds **13.0% effective health** and **24.7% damage**.

<p align="center">
  <img src="assets/overlay/arena-shop.png" alt="Skarner's shop. Sunfire Aegis costs 2,500 gold and ranks first despite its lower historical top-4 rate." width="820" />
</p>

</details>

### Is a reroll worth it?

Each card has its own reroll. Riemann compares the best augment on screen with what you would have after rerolling it: **a fresh card or the second best on screen, whichever is better**. Imagine the second best is worth 1 point and four cards remain, with scores of 0, 1, 2 and 3 points.

```math
\text{After the reroll}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

With a best card worth 1.5 points, Riemann would suggest rerolling it. With 2, it would keep it. You can reroll the other two cards without losing the best one, so Riemann reminds you to do that first when it adds at least 1 point on average. [See the calculation for a full pool](MATH.md#offers-and-rerolls).

## Quick start

If your version is older than **v0.2.1**, install the current one once. Riemann then checks GitHub for updates on startup and every 30 minutes. It verifies each update's signature and version before installing and restarting. Updates wait until League and Controls are closed. Opening Riemann again uses the existing instance.

You need **Windows 10 or 11** and League in **Borderless** mode at **1920×1080** or **2560×1440**.

1. [Download Riemann for Windows](https://github.com/koobzaar/Riemann/releases/download/v0.2.3/Riemann_0.2.3_x64-setup.exe) and run the installer. It installs for your user account. Windows may show a SmartScreen warning. The installer lacks a Windows publisher certificate. Riemann verifies future updates with its own signing key.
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

### Which item should Jinx buy next?

You have **Yun Tal Wildarrows**, **Big Shot** and **It's Critical**. Riemann recommends **Infinity Edge** at **+6.3 pp**. Look at the runner-up, **Runaan's Hurricane**. It's also the first item Riemann wants you to buy *after* Infinity Edge.

<p align="center">
  <img src="assets/overlay/build-why.png" alt="Jinx's next purchase. Infinity Edge leads Runaan's Hurricane by 1.6 points. Both benefit from Big Shot, and Riemann flags a close call." width="820" />
</p>

**Why is it close?** Infinity Edge leads by **1.6 pp**, but only **214 games** inform its estimate in this slot. The two items' plausible scores overlap. Hover to see how much of the lead comes from your build and how much uncertainty remains.

<details>
<summary><b>Why does the breakdown show 0.6 + 5.8 = 6.3?</b></summary>

Riemann adds the contributions before rounding. Match history contributes about **0.564 pp** and the mechanics of this build contribute **5.757 pp**. Round them separately and you see 0.6 and 5.8. Add them first and you get **6.321 pp**, which rounds to **6.3**.

The item badge uses a curve that keeps the estimate between 0% and 100%. Here the model's score is about 0.253.

```math
100\left(\frac{1}{1+e^{-0.253}}-0.5\right)\approx +6.3\ \text{pp}
```

[Follow the calculation from the raw scores to the overlay](MATH.md#reading-the-hover-details).

</details>

### How much is armor worth on Ezreal?

Riemann estimates that **82% of incoming damage is physical**. After enemy penetration, Ezreal's 85 armor works like 68.2 on average. Even then, armor gives **38% more protection per gold** than health.

<details>
<summary><b>Compare three openings and inspect each enemy's penetration</b></summary>

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="Ezreal's three opening routes and defense panel. Per gold, armor gives 1.38 times the protection of health and magic resistance gives 0.38 times." width="820" />
</p>

All three routes start with Tear of the Goddess. The two most common routes swap the order of Trinity Force and Manamune, then finish Spear of Shojin. Riemann's route starts with Trinity Force and Manamune, then takes **Endless Hunger**.

The [defense calculation](MATH.md#armor-magic-resistance-and-health) accounts for Jinx's 35% armor penetration, Caitlyn's 10 lethality and Zed's 36 lethality separately.

</details>

## How it works

1. **Read the match.** The open-source Windows client reads your champion, inventory, gold, stats and both teams through Riot's local Live Client Data API. Windows OCR reads the card titles. In Arena, the client also reads the round, team health and scoreboard.
2. **Rank the choices.** The client sends your match state to the configured backend. The private recommendation engine combines patch 16.24 match results with the mechanics of your build. It follows stat conversions like mana into health and attack speed into crit damage, and checks which augment trios have worked together in real games.
3. **Show the evidence.** The click-through overlay puts the ranking on the cards and the next purchase in the Build panel. Hover to inspect the sample size, uncertainty and match-specific effects.

The client contacts the configured backend, Riot's local API, CommunityDragon for icons and GitHub for updates. It never reads or modifies game memory. The overlay requests exclusion from screen capture.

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
# Output: client/target/release/bundle/nsis/Riemann_0.2.3_x64-setup.exe
```

</details>

For maintainers, [build-release.ps1](client/scripts/build-release.ps1) builds the hosted version and signs the installer with the private update key. Attach the installer, its signature and `latest.json` to the same versioned GitHub release.

## Data attribution and legal

ARAM: Mayhem augment win-rate statistics and empirical augment trios are powered by [aramgg.com](https://aramgg.com) via the ARAMGG Developer API (Community Attribution tier). Game assets, champions, items and augments come from [CommunityDragon](https://communitydragon.org), and item / Core build and Arena statistics come from [OP.GG](https://op.gg).

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
