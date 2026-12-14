<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p>为英雄联盟 ARAM: Mayhem<br />按你正在进行的这一局给强化符文和装备排序。</p>

  <p><i>made by the math nerds</i></p>

  <p><sub><a href="README.md">English</a> · <a href="README.ko.md">한국어</a> · <b>简体中文</b></sub></p>
</div>

Riemann 读取你的对局，告诉你该选哪个强化符文、下一件买什么。每个判断都会给出统计和机制两部分，方便你自己核对。目前仍在开发中，针对 16.24 版本。

> **私有后端：** 本仓库仅包含开源 Windows 覆盖层客户端。推荐结果由托管在独立私有仓库中的私有后端提供，需要向维护者获取访问密钥才能使用。

覆盖层界面和强化符文卡片识别（OCR）目前只支持英语和葡萄牙语，无法读取韩语或中文客户端中的强化符文名称。本文中的英雄、装备和强化符文名称均采用英文客户端的写法。

## 实际效果

<p align="center">
  <img src="assets/overlay/augment-offer.png" alt="三张强化符文卡片上方的徽章" width="720" />
</p>

<p align="center">每张强化符文卡片都有徽章：该选还是该避开、在该英雄全部强化符文中的排名，以及搭配的装备。</p>

<p align="center">
  <img src="assets/overlay/build-why.png" alt="Build 面板和装备明细" width="720" />
</p>

<p align="center">Build 面板和装备明细：统计、机制、两者之和，以及判断的置信度。</p>

<p align="center">
  <img src="assets/overlay/build-defense.png" alt="防御卡片" width="480" />
</p>

<p align="center">防御行：针对这支敌方队伍，按每金币有效生命值比较护甲、魔法抗性和生命值。</p>

## 快速开始

需要 Windows 10 或 11。推荐来自托管的后端，它只响应持有访问密钥的玩家，请向维护者索取密钥。

### 1. 安装客户端

运行 `Riemann_0.1.0_x64-setup.exe`。安装按用户进行，无需管理员权限。

如需自行构建，需要 [Rust](https://rustup.rs)（stable）、[Node.js](https://nodejs.org) 22.18 以上，以及 Rust 链接时需要的 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)（"使用 C++ 的桌面开发"工作负载）。

```powershell
cd client/app
npm ci
npx tauri build
# client/target/release/bundle/nsis/Riemann_0.1.0_x64-setup.exe
```

构建前设置 `RIEMANN_DEFAULT_BACKEND`，即可把另一个后端地址设为默认值。

### 2. 连接并开始游戏

Riemann 位于通知区域。单击它打开控制窗口，填入后端地址和访问密钥并保存。同一窗口还可以设置语言、更正识别错误的卡片标题。

- 请以 1920×1080 或 2560×1440 分辨率的无边框窗口模式进行游戏。其他分辨率下 Riemann 不读取任何内容，也不显示推荐。
- 卡片标题按英语或葡萄牙语读取。游戏为其他语言时，按控制窗口中设置的语言读取，因此请选择游戏显示的语言。
- Windows 使用该语言的 OCR 语言包读取标题。缺少时控制窗口会提示，可在管理员 PowerShell 中添加，例如 `Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'`

## 工作原理

1. 目录同步从 CommunityDragon 拉取该版本的英雄、装备和强化符文，从 OP.GG 拉取装备/Core 出装统计，从 [aramgg.com](https://aramgg.com) 拉取 ARAM: Mayhem 强化符文的胜场/场次和经验三件套组合，拟合胜率模型和后验分布并写入新的 SQLite 快照。替换是原子操作，同步失败时会保留之前的快照。
2. 对局中，Windows 客户端从 Riot 的 Live Client Data API 读取你的英雄、装备、属性和双方阵容。出现强化符文选择时，它用 Windows OCR 读取游戏窗口中的卡片标题，并与目录匹配。
3. 客户端以该状态向后端请求排序，并把结果绘制在可点击穿透的覆盖层上。覆盖层会将自身排除在屏幕捕获之外，因此不会出现在录像或直播中；页面加载完成之前它也不会显示。

后端运行在服务器上，只响应发送访问密钥的客户端。客户端只与该后端、你电脑上的游戏，以及提供装备图标的 CommunityDragon 通信，从不读取游戏内存。

## 开发

客户端位于 `client/`（规则见 [AGENTS.md](client/AGENTS.md)，设计见 [ARCHITECTURE.md](client/ARCHITECTURE.md)）。后端在私有仓库中开发。

```powershell
cargo test --workspace
cd app; npm ci; npm run check; npm test
npx tauri dev
```

客户端测试用从真实对局录制的画面检验检测器和 Windows OCR，用录制的 Live Client 数据检验引擎，用真实的后端响应检验解析，并用引擎绘制的视图渲染覆盖层组件。

## 数据来源与法律声明

ARAM: Mayhem 强化符文胜率统计和经验三件套组合由 [aramgg.com](https://aramgg.com) 通过 ARAMGG Developer API（Community Attribution 等级）提供。游戏素材、英雄、装备和强化符文来自 [CommunityDragon](https://communitydragon.org)，装备 / Core 出装统计来自 [OP.GG](https://op.gg)。

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.

Riemann 未获得 Riot Games 的认可，不代表 Riot Games 或任何正式参与制作或管理 Riot Games 相关产品人员的观点或意见。Riot Games 及所有相关资产均为 Riot Games, Inc. 的商标或注册商标。
