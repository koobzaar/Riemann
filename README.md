<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p>Augment and item picks for League of Legends ARAM: Mayhem,<br />ranked for the exact match you are in.</p>

  <p><i>made by the math nerds</i></p>

  <p>
    <a href="https://github.com/koobzaar/Riemann/releases/latest/download/Riemann_0.2.0_x64-setup.exe"><b>⬇ Download for Windows (v0.2.0)</b></a>
    ·
    <a href="https://github.com/koobzaar/Riemann/releases/latest">All Releases</a>
  </p>

  <p><sub><b>English</b> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a></sub></p>
</div>

Riemann reads your live ARAM: Mayhem match and tells you which augment to pick and what to buy next — in win-rate percentage points (**pp**), with the math and evidence open to check on hover. Tuned on patch **16.24**.

> **Private backend, open to play:** This repository contains the open-source Windows overlay client. The recommendation engine runs on our private backend (developed in a private repository), hosted publicly at **`https://35-211-234-65.sslip.io`** — **anyone can connect for free with no access key required.**

## What makes Riemann different

Most overlays show static tier lists or generic item popularity. ARAM: Mayhem breaks static builds because a single augment can invert how stats, cooldowns, crits and items scale on your champion.

- **Every augment, champion kit and synergy mapped:** We mapped the mechanics of every ARAM: Mayhem augment, champion kit and item effect from patch 16.24 — including stat-conversion chains (such as attack speed → crit damage, mana → health/AP, AD ↔ AP, crit overflow and item haste) — and wired them directly into the recommender.
- **Mechanics + empirical win rates together:** Each pick combines real 16.24 match outcomes and verified empirical augment trios with mechanistic modeling of your current build, chosen augments and enemy team, catching "looks insane on paper, loses in game" traps.
- **Transparent, auditable math:** Hover any augment or item to inspect sample size, 90% win-rate interval, mechanical power comparison, bias sensitivity and enemy penetration math.

## Real match examples (Patch 16.24)

### 1. Augments ranked by real win impact (`pp`), per-partner synergies & mechanical power

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="Real Ryze 16.24 augment offer overlay with per-synergy pp breakdown" width="820" />
</p>

Real **Ryze** offer (holding *Rod of Ages*, *Archangel's Staff* and *Mind to Matter*): **Overflow** climbs to **+9.4 pp** (**Base +4.4 pp · Synergies +5.1 pp**, Top 5%, 16,526 effective games) with every synergy shown line by line in **`pp`** (*Mind to Matter +3.0 pp*, *Archangel's Staff +1.0 pp*, *Rod of Ages +1.0 pp*) and **`%` mechanical power** (*+19% Archangel's*, *+16% RoA*, *+3.5% Mind to Matter*). Meanwhile **Jeweled Gauntlet** shows **+96%** raw damage on paper yet sits at **−2.6 pp** in real 16.24 games — caught immediately.

### 2. Augment-driven item pivots with line-by-line `pp` and mechanical power ledgers

<p align="center">
  <img src="assets/overlay/build-why.png" alt="Real Jinx 16.24 adaptive build panel and item ledger in pp" width="740" />
</p>

Real **Jinx** match (holding *Yun Tal Wildarrows* with **Big Shot** and **It's Critical**): **Infinity Edge** jumps to **+9.1 pp** (**+1.2 pp** base win rate + **+8.0 pp** synergies), with every single augment, owned item and enemy factor broken down in **`pp`** (*Big Shot +4.0 pp*, *It's Critical +2.0 pp*, *Amplifies crit +1.3 pp*, *With Yun Tal +0.3 pp*) alongside its **+186% Mechanical Power** breakdown, matchup boots (*Plated Steelcaps* into 2 enemy marksmen) and live defensive value per gold.

### 3. Multi-route opening picker & post-penetration defense math

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="Real Ezreal 16.24 opening route picker and post-penetration defense ledger" width="740" />
</p>

Real **Ezreal** opening routes (**Tear of the Goddess → Trinity Force → Manamune → Serylda's Grudge** at **+0.17** vs **Tear → Hextech Gunblade → Lich Bane → Manamune** at **+0.06**) paired with the live **Defense** ledger: Enemy damage split (`72% Physical / 28% Magic`), your effective Armor and MR **after** every enemy's actual `%` armor pen, Lethality and magic pen (*Caitlyn 35% Armor*, *Zed 36 Lethality*, *Lux 12 flat MR*), and exact effective health per gold (`Armor 1.18×` > `Health 1.00×` > `MR 0.61×`).

## Download & Quick start

You need **Windows 10 or 11**. No access key or account is required.

### 1. Download and install

1. Click **[Download Riemann_0.2.0_x64-setup.exe](https://github.com/koobzaar/Riemann/releases/latest/download/Riemann_0.2.0_x64-setup.exe)** (or open the **[Releases page](https://github.com/koobzaar/Riemann/releases/latest)** and download `Riemann_0.2.0_x64-setup.exe` under **Assets**).
2. Double-click the downloaded `Riemann_0.2.0_x64-setup.exe` to install (installs per user, no admin rights needed).
   - *If Windows SmartScreen shows "Windows protected your PC" (because the indie installer is unsigned), click **More info** → **Run anyway**.*
3. That's it — the installer already comes pre-configured to connect to our public backend (`https://35-211-234-65.sslip.io`).

<details>
<summary>Want to build it from source instead?</summary>

You need [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 22.18+ and the [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **"Desktop development with C++"** workload:

```powershell
cd client/app
npm ci
$env:RIEMANN_DEFAULT_BACKEND = "https://35-211-234-65.sslip.io"
npx tauri build
# Output: client/target/release/bundle/nsis/Riemann_0.2.0_x64-setup.exe
```

</details>

### 2. Connect and play

1. Launch **Riemann** — it runs quietly in the Windows notification area (system tray, near the clock).
2. If you installed the pre-built setup, it is already connected to **`https://35-211-234-65.sslip.io`**.
3. If you are updating from an older build or running from source:
   - Click the **Riemann** icon in the system tray to open the **Controls** window.
   - Set **Backend address** to:
     ```
     https://35-211-234-65.sslip.io
     ```
   - Leave **Access key** blank.
   - Click **Save** and wait for the status indicator to turn connected.
4. Queue up for **ARAM: Mayhem** — the overlay appears automatically once the match loads.

**Display & OCR requirements:**
- Play **Borderless** at **1920×1080** or **2560×1440**. At other resolutions Riemann reads nothing and shows no recommendations.
- Augment card titles are read via Windows OCR in **English** or **Portuguese**. Pick your game language in the Controls window.
- If the Windows OCR pack for your language is missing, the Controls window tells you which command to run in an admin PowerShell (for example, `Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'`).

## How it works

1. Our private backend syncs patch champions, items and augments from CommunityDragon, item/core build stats from OP.GG, and ARAM: Mayhem augment win/game counts and empirical trios from [aramgg.com](https://aramgg.com), then fits the win-rate + mechanistic effects model into an atomic snapshot.
2. During a match, the Windows client reads your champion, inventory, gold, stats and both teams from Riot's local Live Client Data API. When an augment offer appears, Windows OCR reads the card titles on screen and resolves them against the catalog.
3. The client sends your match state to `https://35-211-234-65.sslip.io` and renders the ranking in a click-through overlay excluded from screen capture (invisible in recordings and streams).

The client talks only to the configured backend, to the local Riot Live Client API on your machine, and to CommunityDragon for item and augment icons. It never reads or modifies game memory.

## Development

The open-source Windows client lives in `client/` ([AGENTS.md](client/AGENTS.md) has the rules, [ARCHITECTURE.md](client/ARCHITECTURE.md) the design). The backend is maintained in a private repository.

```powershell
cargo test --workspace
cd app; npm ci; npm run check; npm test
npx tauri dev
```

## Data attribution and legal

ARAM: Mayhem augment win-rate statistics and empirical augment trios are powered by [aramgg.com](https://aramgg.com) via the ARAMGG Developer API (Community Attribution tier). Game assets, champions, items and augments come from [CommunityDragon](https://communitydragon.org), and item / Core build statistics come from [OP.GG](https://op.gg).

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
