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
    <a href="https://github.com/koobzaar/Riemann/releases/download/v0.2.1/Riemann_0.2.1_x64-setup.exe"><b>⬇ 下载 Windows 安装包 (v0.2.1)</b></a>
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

## 推荐示例（16.24 版本）

以下示例将样例出装重新提交给在线推荐服务，并将游戏内的面板并排展示，方便比较。

### 1. 增伤最高，为什么瑞兹还要放弃它？

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="瑞兹的三个强化符文中，Overflow 以 +6.1 pp 排在第一，下一件推荐装备是 Actualizer。" width="820" />
</p>

**Jeweled Gauntlet** 的模拟增伤高达 **+96%**，预估胜率变化却是 **−2.5 个百分点（pp）**。再看 **Overflow**，35,757 场有效样本给出的基础估计为 **+4.1 pp**。瑞兹已经买了 Rod of Ages 和 Archangel's Staff，两件装备各贡献约 1 pp，让 Overflow 以 **+6.1 pp** 排在第一。选中它后，下一件推荐装备是 **Actualizer**。

### 2. 金克丝该先买哪一件？

<p align="center">
  <img src="assets/overlay/build-why.png" alt="金克丝的装备推荐。Infinity Edge 以 +6.3 pp 领先 Runaan's Hurricane 1.6 个百分点。" width="820" />
</p>

金克丝选了 **Big Shot** 和 **It's Critical**。**Infinity Edge（+6.3 pp）** 领先 **Runaan's Hurricane（+4.7 pp）** 1.6 个百分点。但在这个装备栏位购买 Infinity Edge 的样本只有 214 场，两件装备的预估范围有重叠。买下 Infinity Edge 后，下一件推荐的正是 Runaan's Hurricane。

### 3. 伊泽瑞尔买护甲比堆生命值划算多少？

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="伊泽瑞尔的三条开局路线和防御面板。每金币带来的防御收益以生命值为 1，护甲为 1.38，魔抗为 0.38。" width="820" />
</p>

三条路线都从 **Tear of the Goddess** 起步。预计承受的伤害有 **82%** 是物理伤害。逐个计入敌人的穿甲效果后，85 点护甲平均相当于 68.2 点。即便如此，花同样的金币买护甲，增加的有效生命值仍比买生命值 **多 38%**。

## 下载与快速开始

旧版用户请先手动安装一次 **v0.2.1**。此后，Riemann 会在启动时及每隔 30 分钟检查 GitHub 更新。游戏结束且控制面板关闭后，程序会验证更新包的签名和版本，自动安装并重启。重复启动会使用现有实例。

需要 **Windows 10 或 11**，**无需访问密钥或账号**。

### 1. 下载并安装

1. 点击 **[下载 Riemann_0.2.1_x64-setup.exe](https://github.com/koobzaar/Riemann/releases/download/v0.2.1/Riemann_0.2.1_x64-setup.exe)**（或前往 **[Releases 页面](https://github.com/koobzaar/Riemann/releases/latest)** 在 **Assets** 中下载 `Riemann_0.2.1_x64-setup.exe`）。
2. 双击运行 `Riemann_0.2.1_x64-setup.exe` 完成安装（按用户安装，无需管理员权限）。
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
# 输出：client/target/release/bundle/nsis/Riemann_0.2.1_x64-setup.exe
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
