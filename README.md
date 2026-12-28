<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/header-en-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/readme/header-en-light.svg" />
  <img src="assets/readme/header-en-light.svg" alt="Riemann. Made by the nerds, for the nerds." width="760" />
</picture>

<p>An overlay for League of Legends <b>ARAM: Mayhem</b> and <b>Arena</b>.<br />
It reads the match you're in and shows which augment to take and what to buy next.</p>

<p><a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.2/Riemann_0.3.2_x64-setup.exe"><img src="assets/readme/download-en.svg" alt="Download for Windows" height="54" /></a></p>

<p><sub>Windows · Free · No account · Patch 16.24 · <a href="#install">Install</a> · <a href="MATH.md">Math</a> · <a href="https://github.com/koobzaar/Riemann/releases/latest">Releases</a></sub></p>

<p><sub><b>English</b> · <a href="README.pt-BR.md">Português</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ko.md">한국어</a></sub></p>

</div>

## Augments

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pick-narrow.webp" />
    <img src="assets/overlay/pick.webp" alt="The same offer on Ashe with three builds. Her record with each card: Magic Missile 0.0, BEES!!! +1.5, Critical Rhythm +2.2. With ability power Magic Missile is best, +3.0. With on-hit items BEES!!! is best, +5.4. With crit Critical Rhythm is best, +5.7." width="1062" />
  </picture>
</p>

Ashe on three builds, offered the same three cards. The top row is each card's record with her. The others are what Riemann shows once it has read her items and augments.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/offer-narrow.webp" />
    <img src="assets/overlay/offer.webp" alt="BEES!!! marked as the best option at +5.4. Beside it, the rows that add up to that number, its margin of error and how it compares with Critical Rhythm." width="657" />
  </picture>
</p>

The panel next to the cards breaks the number down, for the best card or the one under your mouse. BEES!!! starts at +1.5 from 26,105 games with Ashe. The bees apply on-hit effects, so Blade of The Ruined King and Kraken Slayer add to it. Those games already include what the bees add to her usual builds, so 0.9 comes off.

The damage column is how much more she deals before dying, as a share of Ashe with no items. When the best card has less than a 60% chance of being better than the second, the badge says they're nearly tied.

<sub>Numbers are points of win rate. The matches on this page are made up. Their numbers came from the live server on December 26, 2026, patch 16.24.</sub>

## Items

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/build-narrow.webp" />
    <img src="assets/overlay/build.webp" alt="The build panel. Terminus is next at +7.5 with 790 gold to go, followed by three alternatives and what protects more per gold. Beside it, the reasons for Terminus and the enemy team's damage. Below, the small strip that stays during fights." width="812" />
  </picture>
</p>

The panel opens when you die and folds into a strip when you're back in the fight. The ring around the next item fills with your gold and turns green when you can buy it.

This Kai'Sa has just taken Juiced, which adds 3.7 to Terminus. When an augment puts another item ahead, the panel swaps it, says why and leaves an **Undo**. The bars are margins of error: Terminus has a 75% chance of being better than Nashor's Tooth.

Defense is worked out against the enemy team. After Zed's lethality and Lux's magic penetration, 62 armor works like 53 and 41 magic resist like 37. Here, health protects more per gold.

It also says when to buy Tear of the Goddess early and which item to swap once the build is full. Drag the tab to move a panel, or its corner to resize it.

## Arena

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/arena-narrow.webp" />
    <img src="assets/overlay/arena.webp" alt="Jax's Arena panel. Trinity Force is next at +9.3 top-4 points and can be bought. Beside it, its record and the next team with its items, augments and damage types." width="746" />
  </picture>
</p>

In Arena, the number is what a pick adds to the chance of a top-four finish. It covers augments, legendary and prismatic items and stat anvils. The team you face next weighs more than the others.

Teams that last longer buy more items, so late purchases look better in the records than they are. The panel shows the record and works out separately what the item is worth if you buy it now.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/stats-narrow.webp" />
    <img src="assets/overlay/stats.webp" alt="Three stat shards on Jinx. Health is the best option, from 2,380 to 2,755 for 16% more. Attack speed goes from 1.42 to 1.64 for 12% more damage. Critical strike adds nothing because the chance is already at 100%." width="920" />
  </picture>
</p>

Stat anvils are worked out on your champion as it stands. This Jinx already has 100% critical chance, so the crit shard is worth 0%.

Press <kbd>Tab</kbd> to update the augments and levels shown on the scoreboard.

<details>
<summary>Rerolls</summary>

Each card has its own reroll. Riemann compares the best augment on screen with what you would have after rerolling it: a fresh card or the second best on screen, whichever is better. Say the second best is worth 1 point and four cards remain, worth 0, 1, 2 and 3 points.

```math
\text{After the reroll}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

With a best card worth 1.5 points, it suggests the reroll. With 2, it keeps the card. The other two can be rerolled without losing the best one, so it suggests doing that first when it adds at least 1 point on average. [The calculation for a full pool](MATH.md#offers-and-rerolls) is in MATH.md.

</details>

## Math

Every pick starts at ½, which is also where Riemann expected his zeros to be. Its score is what past games say about it ($A$) plus what your build changes ($M$).

```math
S=A+M,\qquad \Delta=100\left(\sigma(S)-\tfrac{1}{2}\right)
```

For BEES!!! on the on-hit build, $A=0.061$ and $M=0.154$.

```math
\Delta=100\left(\sigma(0.215)-\tfrac{1}{2}\right)=5.4
```

On that scale, +5.4 is 55.4%. The odds of a real match also depend on the players, the teams and how it's going.

[MATH.md](MATH.md) has the rest: mixture priors for augments, a selection correction for items few players buy, Shapley values to split the credit, and the expected value of a reroll. If you find a mistake in it, [open an issue](https://github.com/koobzaar/Riemann/issues).

## Install

You need **Windows 10 or 11** and League in **Borderless** mode, at **1024×768** or larger. Riemann is measured at **1920×1080** and **2560×1440**. At any other size or shape it finds the cards where the game's own layout puts them, and in Arena it does not read the round, team health or scoreboard.

1. [Download the installer](https://github.com/koobzaar/Riemann/releases/download/v0.3.2/Riemann_0.3.2_x64-setup.exe) and run it. It installs for your user account. Windows may show a SmartScreen warning because the installer has no Windows publisher certificate.
2. Open Riemann. Its window says whether the overlay is on, and it stays in the system tray after you close it. Language, theme and the size of the overlay are there too.
3. Queue for **ARAM: Mayhem** or **Arena**. The overlay appears when the match loads.

Riemann is in English, Portuguese and Simplified Chinese. It checks GitHub for updates on startup and every 30 minutes, verifies their signature and installs them while League is closed. If your version is older than v0.2.1, install the current one once.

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

1. The Windows client, which is open source, reads your champion, items, gold, stats and both teams through Riot's local Live Client Data API. Windows text recognition reads the card titles. In Arena, the client also reads the round, team health and scoreboard.
2. It sends the match state to the backend, which combines the results of patch 16.24 with the mechanics of your build, such as mana that turns into health or three augments that have worked together in real games.
3. The answer comes back with its reasons, sample sizes and margins, and the overlay draws it over the game.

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
# Output: client/target/release/bundle/nsis/Riemann_0.3.2_x64-setup.exe
```

</details>

For maintainers, [build-release.ps1](client/scripts/build-release.ps1) builds the hosted version and signs the installer with the private update key. Attach the installer, its signature and `latest.json` to the same versioned GitHub release.

## Data attribution and legal

ARAM: Mayhem augment win-rate statistics and empirical augment trios are powered by [aramgg.com](https://aramgg.com) via the ARAMGG Developer API (Community Attribution tier). Game assets, champions, items and augments come from [CommunityDragon](https://communitydragon.org), and item / Core build and Arena statistics come from [OP.GG](https://op.gg).

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
