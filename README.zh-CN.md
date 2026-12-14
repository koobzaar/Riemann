<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p>为英雄联盟 ARAM: Mayhem<br />按你正在进行的这一局给强化符文和装备排序。</p>

  <p><i>made by the math nerds</i></p>

  <p>
    <a href="https://github.com/koobzaar/Riemann/releases/latest/download/Riemann_0.1.0_x64-setup.exe"><b>⬇ 下载 Windows 安装包 (v0.1.0)</b></a>
    ·
    <a href="https://github.com/koobzaar/Riemann/releases/latest">所有版本</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README.ko.md">한국어</a> · <b>简体中文</b></sub></p>
</div>

Riemann 读取你正在进行的 ARAM: Mayhem 对局，以胜率百分点（**pp**）告诉你该选哪个强化符文、下一件买什么；悬停即可核对全部统计与机制依据。针对 **16.24** 版本调校。

> **私有后端，公开免费连接：** 本仓库仅包含开源 Windows 覆盖层客户端。推荐引擎在独立私有仓库中开发，并公开托管于 **`https://35-211-234-65.sslip.io`** —— **所有人均可免费连接，无需访问密钥。**

覆盖层界面和强化符文卡片识别（OCR）目前只支持英语和葡萄牙语，无法读取韩语或中文客户端中的强化符文名称。本文中的英雄、装备和强化符文名称均采用英文客户端的写法。

## Riemann 的核心差异

大多数覆盖层只给静态梯度榜或通用出场率，而在 ARAM: Mayhem 中，一个强化符文就足以彻底改变属性转化和装备联动。

- **完整映射所有强化符文、英雄技能组与协同机制：** 我们从 16.24 版本数据完整映射了所有 ARAM: Mayhem 强化符文、英雄技能机制、装备效果及属性转化链（如攻速 → 暴击伤害、法力 → 生命值/法强、AD ↔ AP、溢出暴击转化、装备急速等），并直接参与推荐计算。
- **机制建模 + 真实胜率结合：** 将真实 16.24 胜率、验证过的强化符文三件套组合与当前出装、已选符文和敌方阵容结合，识破"纸面伤害很高但实战掉胜率"的陷阱。
- **可核验的透明明细：** 悬停任意强化符文或装备即可查看有效样本数、90% 胜率区间、纸面机制伤害对比、样本偏差敏感度以及计入敌方穿透后的防御收益。

## 真实对局示例（16.24 版本）

### 1. 按真实胜率贡献（pp）与逐项协同明细排序

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="真实 Ryze 16.24 强化符文覆盖层" width="820" />
</p>

真实 **Ryze** 对局（已持有 *Rod of Ages*、*Archangel's Staff* 与 *Mind to Matter*）：**Overflow** 达到 **+9.4 pp**（**基础 +4.4 pp · 协同 +5.1 pp**），侧边栏逐行展示每个协同项的 **`pp`** 与 **`%` 机制伤害**（*Mind to Matter +3.0 pp*、*Archangel's Staff +1.0 pp / +19%*、*Rod of Ages +1.0 pp / +16%*），同时识破纸面增伤 **+96%** 但实战 **−2.6 pp** 的 **Jeweled Gauntlet**。

### 2. 强化符文驱动的出装推荐与逐项 pp · 机制伤害明细

<p align="center">
  <img src="assets/overlay/build-why.png" alt="真实 Jinx 16.24 出装面板与装备明细" width="740" />
</p>

携带 **Big Shot** 与 **It's Critical** 的真实 **Jinx** 对局：**Infinity Edge** 达到 **+9.1 pp**（**+1.2 pp** 基础 + **+8.0 pp** 协同），逐行给出每个强化符文、已购装备与敌方因素的 **`pp`** 贡献以及 **+186% 机制伤害**拆解。

### 3. 多路线开局选择与穿透后防御计算

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="真实 Ezreal 16.24 多路线选择器与穿透后防御明细" width="740" />
</p>

真实 **Ezreal** 双路线开局（**Tear of the Goddess → Trinity Force → Manamune → Serylda's Grudge +0.17** 对比 **Hextech Gunblade → Lich Bane → Manamune +0.06**）与穿透后防御明细：完整计入敌方物理/魔法伤害占比与每个敌人的百分比穿甲、穿甲和法穿，实时给出每金币有效生命值排序（`Armor 1.18×` > `Health 1.00×` > `MR 0.61×`）。

## 下载与快速开始

需要 **Windows 10 或 11**，**无需访问密钥或账号**。

### 1. 下载并安装

1. 点击 **[下载 Riemann_0.1.0_x64-setup.exe](https://github.com/koobzaar/Riemann/releases/latest/download/Riemann_0.1.0_x64-setup.exe)**（或前往 **[Releases 页面](https://github.com/koobzaar/Riemann/releases/latest)** 在 **Assets** 中下载 `Riemann_0.1.0_x64-setup.exe`）。
2. 双击运行 `Riemann_0.1.0_x64-setup.exe` 完成安装（按用户安装，无需管理员权限）。
   - *如果 Windows SmartScreen 弹出提示，点击**更多信息** → **仍要运行**即可。*
3. 安装包已默认配置好公开后端 `https://35-211-234-65.sslip.io`，无需任何额外设置。

<details>
<summary>从源码自行编译</summary>

需要 [Rust](https://rustup.rs)（stable）、[Node.js](https://nodejs.org) 22.18+ 与 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)（"使用 C++ 的桌面开发"工作负载）：

```powershell
cd client/app
npm ci
$env:RIEMANN_DEFAULT_BACKEND = "https://35-211-234-65.sslip.io"
npx tauri build
# 输出：client/target/release/bundle/nsis/Riemann_0.1.0_x64-setup.exe
```

</details>

### 2. 连接并开始游戏

1. 启动 **Riemann**，程序会常驻在 Windows 通知区域（系统托盘）。
2. 使用预编译安装包安装时，默认已连接到 **`https://35-211-234-65.sslip.io`**，直接开局即可。
3. 若从旧版本升级或从源码运行：
   - 点击系统托盘中的 **Riemann** 图标打开控制窗口。
   - 将 **Backend address** 填写为 `https://35-211-234-65.sslip.io`。
   - **Access key** 留空。
   - 点击 **Save** 保存后即可进入 ARAM: Mayhem 对局。

- 请使用 **1920×1080** 或 **2560×1440** 的**无边框窗口模式**。
- 卡片标题通过英语或葡萄牙语 Windows OCR 包读取；如缺少语言包，控制窗口会提示管理员 PowerShell 安装命令（例如 `Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'`）。

## 工作原理

1. 私有后端同步 CommunityDragon、OP.GG 与 [aramgg.com](https://aramgg.com) 的数据，拟合胜率与机制效应模型并原子切换快照。
2. 对局中，Windows 客户端通过 Riot Live Client Data API 与 Windows OCR 读取局内状态并请求 `https://35-211-234-65.sslip.io`。
3. 排序结果绘制在可点击穿透且不会被录屏/直播捕获的覆盖层上，从不读取或修改游戏内存。

## 开发

开源客户端位于 `client/`（[AGENTS.md](client/AGENTS.md)、[ARCHITECTURE.md](client/ARCHITECTURE.md)）。后端在私有仓库中维护。

```powershell
cargo test --workspace
cd app; npm ci; npm run check; npm test
npx tauri dev
```

## 数据来源与法律声明

ARAM: Mayhem 强化符文胜率统计和经验三件套组合由 [aramgg.com](https://aramgg.com) 通过 ARAMGG Developer API（Community Attribution 等级）提供。游戏素材、英雄、装备和强化符文来自 [CommunityDragon](https://communitydragon.org)，装备 / Core 出装统计来自 [OP.GG](https://op.gg)。

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
