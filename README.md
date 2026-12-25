<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p><b>See which augment fits your build and what to buy next.</b><br />
  A live Windows overlay for League of Legends</p>

  <p>
    <a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.1/Riemann_0.3.1_x64-setup.exe"><b>⬇ Download for Windows (v0.3.1)</b></a>
    ·
    <a href="#quick-start">Quick start</a>
    ·
    <a href="MATH.md">The math</a>
    ·
    <a href="https://github.com/koobzaar/Riemann/releases/latest">All releases</a>
  </p>

  <p><sub>ARAM: Mayhem and Arena · Free · No account · Patch 16.24 · <i>made by the math nerds</i></sub></p>

  <p><sub><b>English</b> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a></sub></p>
</div>

<p align="center">
  <img src="assets/overlay/offer.png" alt="Three augment cards with a verdict above each one. Upgrade Collector is the best option at +6.1, Goliath is a popular trap at −2.5. Side panels show the effect on the build and where the number comes from." width="960" />
  <br /><sub>The overlay on an augment offer. All pictures here use sample numbers.</sub>
</p>

## Pick the right augment

The answer sits above each card: one number, one reason. Here **Upgrade Collector** is worth **+6.1** points of win rate because it works with the Yun Tal Wildarrows you already own. **Goliath** gets picked a lot and still loses you 2.5.

The side panels answer the next two questions.

- **What happens to my build?** The Collector moves ahead of Infinity Edge, and Soul Siphon would complete a trio that wins 58% of its games.
- **Why this one?** Match results, your items and the augment itself, each with its share of the total.

<details>
<summary><b>What does +6.1 mean for my chances?</b></summary>

Riemann starts every pick at 50% so you can compare them on the same scale. An augment worth +6.1 percentage points lands at **56.1%** on that scale. Your actual odds also depend on the players, the teams and how the game is going.

[See how the model combines match history and your build](MATH.md#mayhem).

</details>

## Know what to buy when you die

<p align="center">
  <img src="assets/overlay/build.png" alt="The build panel. Infinity Edge is next at +6.3 with 620 gold to go, followed by three alternatives, boots and defense. Beside it, the reasons for Infinity Edge and the enemy team's damage." width="720" />
</p>

The panel opens by itself when you die and folds into a small strip when you're back in the fight. The ring around the next item fills with your gold and turns green when you can buy it.

Drag the tab to move the panel, pull its corner to make it bigger or smaller, and open **Details** when you want the reasons. Riemann remembers how you left it.

- **The build follows the match.** When an augment makes another item better, Riemann swaps it and says why. **Undo** brings the old one back. Having more or less gold never changes the plan.
- **Close calls look close.** The bars show how far each estimate could be off. A 64% chance of beating The Collector is a slight edge, and under 60% Riemann calls it a tie.
- **Defense is measured against this team.** After the enemy's penetration, 78 armor is worth 61 here, and it still protects 1.6 times as much per gold as health.

<p align="center">
  <img src="assets/overlay/moments.png" alt="Three more moments. Tear of the Goddess comes before Rod of Ages, a complete build sells Yun Tal Wildarrows for Runaan's Hurricane, and the small strip shows Infinity Edge can be bought." width="680" />
  <br /><sub>Buy the Tear early. Swap an item once the build is full. Keep only the strip while you fight.</sub>
</p>

## Play Arena for the top four

<p align="center">
  <img src="assets/overlay/arena.png" alt="Jax's Arena panel. Trinity Force is next at +5.4 top-4 points and can be bought. Beside it, its record and the next team with its items, augments and damage types." width="680" />
</p>

In Arena, the number is what a pick adds to your chance of a **top-four finish**. Riemann ranks augments, legendary and prismatic items and stat anvils, and gives extra weight to the team you face next.

Teams that survive longer buy more items, so late purchases look stronger than they are. Riemann shows an item's record and estimates separately what it gains you if you buy it **now**.

<p align="center">
  <img src="assets/overlay/stats.png" alt="Three stat shards. Attack speed is the best option, from 1.10 to 1.34 for 17% more damage. Health adds 14%. Critical strike adds nothing because the chance is already at 100%." width="860" />
  <br /><sub>A stat anvil: what each shard changes on your champion right now.</sub>
</p>

**Stat anvils** show what the stat does to your champion with the items and augments you have: here attack speed goes from 1.10 to 1.34, which is 17% more damage. When a stat is already at its limit, the badge says so.

Press <kbd>Tab</kbd> to update the augments and levels visible on the scoreboard.

<details>
<summary><b>Is a reroll worth it?</b></summary>

Each card has its own reroll. Riemann compares the best augment on screen with what you would have after rerolling it: **a fresh card or the second best on screen, whichever is better**. Imagine the second best is worth 1 point and four cards remain, with scores of 0, 1, 2 and 3 points.

```math
\text{After the reroll}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

With a best card worth 1.5 points, Riemann would suggest rerolling it. With 2, it would keep it. You can reroll the other two cards without losing the best one, so Riemann reminds you to do that first when it adds at least 1 point on average. [See the calculation for a full pool](MATH.md#offers-and-rerolls).

</details>

## Quick start

You need **Windows 10 or 11** and League in **Borderless** mode at **1920×1080** or **2560×1440**.

1. [Download Riemann](https://github.com/koobzaar/Riemann/releases/download/v0.3.1/Riemann_0.3.1_x64-setup.exe) and run the installer. It installs for your user account. Windows may show a SmartScreen warning because the installer has no Windows publisher certificate.
2. Open Riemann. Its window tells you whether the overlay is on, and it stays in the system tray after you close it. Language, theme and the size of the overlay are there too.
3. Queue for **ARAM: Mayhem** or **Arena**. The overlay appears when the match loads.

Riemann speaks **English**, **Portuguese** and **Simplified Chinese**. It checks GitHub for updates on startup and every 30 minutes, verifies their signature and installs them while League is closed. If your version is older than v0.2.1, install the current one once.

<details>
<summary>Card titles aren't being read</summary>

Riemann reads the cards with the text recognition built into Windows, in the language of your game. Its window warns you if that language pack is missing. To add it, run the line for your language in an administrator PowerShell window.

```powershell
Add-WindowsCapability -Online -Name 'Language.OCR~~~en-US~0.0.1.0'
Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'
Add-WindowsCapability -Online -Name 'Language.OCR~~~zh-CN~0.0.1.0'
```

If a card still can't be read, type its name in the Riemann window.

</details>

<details>
<summary>Playing on Tencent's servers</summary>

Riemann knows the Chinese names and looks for the game where Tencent's client keeps it. **It hasn't been tested on Tencent's servers yet**, including alongside their anti-cheat. If you try it, [open an issue](https://github.com/koobzaar/Riemann/issues) and tell us how it went.

</details>

## How it works

1. **Read the match.** The open-source Windows client reads your champion, inventory, gold, stats and both teams through Riot's local Live Client Data API. Windows text recognition reads the card titles. In Arena, the client also reads the round, team health and scoreboard.
2. **Rank the choices.** The client sends your match state to the backend, which combines patch 16.24 match results with the mechanics of your build. It follows stat conversions like mana into health, and checks which augment trios have worked together in real games.
3. **Show the evidence.** Every number on screen comes with its reasons, sample size and margin of error.

The client contacts the backend, Riot's local API, CommunityDragon for icons and GitHub for updates. It never reads or modifies game memory. Player names stay on your PC. The overlay asks Windows to leave it out of screen captures.

## Development

The Windows client lives in [`client/`](client/). See the [architecture](client/ARCHITECTURE.md) and [contributor guide](client/AGENTS.md). The recommendation engine is private. Run the following from the repository root.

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
# Output: client/target/release/bundle/nsis/Riemann_0.3.1_x64-setup.exe
```

</details>

For maintainers, [build-release.ps1](client/scripts/build-release.ps1) builds the hosted version and signs the installer with the private update key. Attach the installer, its signature and `latest.json` to the same versioned GitHub release.

## Data attribution and legal

ARAM: Mayhem augment win-rate statistics and empirical augment trios are powered by [aramgg.com](https://aramgg.com) via the ARAMGG Developer API (Community Attribution tier). Game assets, champions, items and augments come from [CommunityDragon](https://communitydragon.org), and item / Core build and Arena statistics come from [OP.GG](https://op.gg).

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
