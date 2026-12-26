<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/header-en-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/readme/header-en-light.svg" />
  <img src="assets/readme/header-en-light.svg" alt="Riemann. Made by the nerds, for the nerds." width="760" />
</picture>

<h3>Your tier list doesn't know what you've built. Riemann does.</h3>

<p>It shows which augment to take and what to buy next in the match you're playing, right over the game.<br />
For League of Legends <b>ARAM: Mayhem</b> and <b>Arena</b>, on Windows.</p>

<p><a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.1/Riemann_0.3.1_x64-setup.exe"><img src="assets/readme/download-en.svg" alt="Download for Windows" height="54" /></a></p>

<p><sub>Free · No account, no API key · 6 MB · Patch 16.24 · <a href="#quick-start">Quick start</a> · <a href="MATH.md">The math</a> · <a href="https://github.com/koobzaar/Riemann/releases/latest">All releases</a></sub></p>

<p><sub><b>English</b> · <a href="README.pt-BR.md">Português</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ko.md">한국어</a></sub></p>

</div>

## Same champion, same three cards, three right answers

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/pick-narrow.webp" />
    <img src="assets/overlay/pick.webp" alt="The same offer on Kai'Sa in three matches. By win rate alone: ADAPt +0.8, Juiced +0.5, Light 'Em Up! −0.1. On an on-hit build Juiced is best at +4.0. On a mage build ADAPt is best at +2.6. On the mage build with two other augments, Light 'Em Up! is best at +7.6." width="1062" />
  </picture>
</p>

You're Kai'Sa and these three silver augments come up. Go by win rate alone and you take ADAPt in every match. Riemann reads what you're holding first, and each card turns out to be right in a different match.

**Light 'Em Up!** has the worst record of the three, −0.1. Once you hold Ethereal Weapon and Recursion, it's worth **+7.6**.

<sub>The matches on this page are examples. The numbers came from the live server on December 26, 2026, patch 16.24, and the overlay drew the panels. In Mayhem, they're points of win rate.</sub>

## Riemann next to a tier list

| | A tier list | Riemann |
| :-- | :-- | :-- |
| Your items and augments | Can't see them | Reads them from the match |
| The answer | One per champion | Changes with your build |
| Where it comes from | A letter or a win rate | One row per cause, and the rows add up |
| How sure it is | Rarely says | A margin, and the chance of beating the runner-up |
| Two close picks | Ranks them anyway | Calls it a tie |
| Armor, magic resist or health | Up to you | What each one protects per gold against this team |
| A reroll in Arena | Up to you | Your best card against the average reroll |
| Where you read it | Often another window | Over the game |

## Every number shows its work

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/offer-narrow.webp" />
    <img src="assets/overlay/offer.webp" alt="Light 'Em Up! marked as the best option at +7.6. Beside it, the rows that add up to that number, its margin of error, what happens to the build and the comparison with the other two cards." width="968" />
  </picture>
</p>

Above each card there's one number and one reason. The panels beside them show the calculation, and the rows add up. Light 'Em Up! starts at −0.1 from 4,893 games. Ethereal Weapon adds 4.5, Recursion adds 4.0 and the extra damage adds 0.9. Then 1.7 comes off, because those games had already counted part of it. That leaves +7.6.

Each estimate has a margin too: this one could be as low as +3.5 or as high as +11.6. When two picks are too close to separate, Riemann calls it a tie.

<details>
<summary><b>What does +7.6 mean for my chances?</b></summary>

Riemann starts every pick at 50% so you can compare them on the same scale. An augment worth +7.6 percentage points lands at **57.6%** on that scale. Your actual odds also depend on the players, the teams and how the game is going.

[See how the model combines match history and your build](MATH.md#mayhem).

</details>

## Know what to buy before you respawn

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/build-narrow.webp" />
    <img src="assets/overlay/build.webp" alt="The build panel. Terminus is next at +7.5 with 790 gold to go, followed by three alternatives and what protects more per gold. Beside it, the reasons for Terminus and the enemy team's damage. Below, the small strip that stays during fights." width="812" />
  </picture>
</p>

The panel opens by itself when you die and folds into a strip when you're back in the fight. The ring around the next item fills with your gold and turns green when you can buy it.

- **The build follows the match.** Juiced, the augment you just took, adds 3.7 points to Terminus. When an augment makes another item better, Riemann swaps it and says why. **Undo** brings the old one back. It also says when to buy Tear of the Goddess early and which item to swap once the build is full.
- **Close calls look close.** The bars show how far off each estimate could be. Terminus has a 75% chance of beating Nashor's Tooth. Under 60%, Riemann calls it a tie.
- **Defense is measured against this team.** After Zed's lethality and Lux's magic penetration, your 62 armor works like 53 and your 41 magic resist like 37. Here, health protects more per gold.

Drag the tab to move a panel and pull its corner to resize it. Riemann remembers how you left it.

## In Arena, play for the top four

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/arena-narrow.webp" />
    <img src="assets/overlay/arena.webp" alt="Jax's Arena panel. Trinity Force is next at +9.3 top-4 points and can be bought. Beside it, its record and the next team with its items, augments and damage types." width="746" />
  </picture>
</p>

The number is what a pick adds to your chance of a **top-four finish**. Riemann ranks augments, legendary and prismatic items and stat anvils, and gives extra weight to the team you face next.

Teams that survive longer buy more items, so late purchases look stronger than they are. Riemann shows an item's record and estimates separately what it gains you if you buy it **now**.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/stats-narrow.webp" />
    <img src="assets/overlay/stats.webp" alt="Three stat shards on Jinx. Health is the best option, from 2,380 to 2,755 for 16% more. Attack speed goes from 1.42 to 1.64 for 12% more damage. Critical strike adds nothing because the chance is already at 100%." width="920" />
  </picture>
</p>

**Stat anvils** show what each stat does to your champion with the items and augments you have. This Jinx already has 100% critical chance, so another crit shard would add nothing, and the badge says so.

Press <kbd>Tab</kbd> to update the augments and levels visible on the scoreboard.

<details>
<summary><b>Is a reroll worth it?</b></summary>

Each card has its own reroll. Riemann compares the best augment on screen with what you would have after rerolling it: **a fresh card or the second best on screen, whichever is better**. Imagine the second best is worth 1 point and four cards remain, with scores of 0, 1, 2 and 3 points.

```math
\text{After the reroll}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

With a best card worth 1.5 points, Riemann would suggest rerolling it. With 2, it would keep it. You can reroll the other two cards without losing the best one, so Riemann reminds you to do that first when it adds at least 1 point on average. [See the calculation for a full pool](MATH.md#offers-and-rerolls).

</details>

## For the nerds

All Random, All Mid. We took the *random* personally.

A pick's score adds what past matches say about it ($A$) to what your build changes ($M$). Every pick starts at ½, the line where Bernhard Riemann expected to find all the interesting zeros of his function. Ours is easier to check.

```math
S=A+M,\qquad \Delta=100\left(\sigma(S)-\tfrac{1}{2}\right)
```

For Light 'Em Up! at the end of the first picture, $A=-0.004$ and $M=0.311$.

```math
\Delta=100\left(\sigma(0.307)-\tfrac{1}{2}\right)=7.6
```

[MATH.md](MATH.md) has everything else: mixture priors for augments, a selection correction for items few players buy, Shapley values to split the credit, and the expected value of a reroll. If you find a mistake in it, [open an issue](https://github.com/koobzaar/Riemann/issues).

<details>
<summary><b>What's the logo?</b></summary>

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
  <img src="assets/logo.svg" alt="The Riemann logo: three cards locked in a ring, one of them green" width="96" />
</picture>

Three cards that hold each other in place, because you can't judge one without the others. The green one is your pick.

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
