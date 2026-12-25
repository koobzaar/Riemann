<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
    <img src="assets/logo.svg" alt="Riemann logo" width="88" />
  </picture>

  <h1>Riemann</h1>

  <p><b>哪个强化符文适合你的出装，下一件该买什么，一眼看清。</b><br />
  英雄联盟的 Windows 实时覆盖层</p>

  <p>
    <a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.0/Riemann_0.3.0_x64-setup.exe"><b>⬇ 下载 Windows 版 (v0.3.0)</b></a>
    ·
    <a href="#快速开始">快速开始</a>
    ·
    <a href="MATH.md">数学原理（英文）</a>
    ·
    <a href="https://github.com/koobzaar/Riemann/releases/latest">所有版本</a>
  </p>

  <p><sub>海克斯大乱斗（ARAM: Mayhem）与斗魂竞技场（Arena） · 免费 · 无需账号 · 16.24 版本 · <i>made by the math nerds</i></sub></p>

  <p><sub><a href="README.md">English</a> · <a href="README.ko.md">한국어</a> · <b>简体中文</b></sub></p>
</div>

<p align="center">
  <img src="assets/overlay/zh-CN/offer.png" alt="三张强化符文卡牌，上方各有一个结论。升级：收集者是最佳选择，+6.1；歌利亚巨人是热门陷阱，−2.5。两侧面板显示它对出装的影响以及数字的来源。" width="960" />
  <br /><sub>选择强化符文时的覆盖层。本文图片均使用示例数据。</sub>
</p>

## 选对强化符文

答案就在每张卡牌上方：一个数字，一个理由。图中的**升级：收集者**能提高 **6.1** 个百分点的胜率，因为它与你已有的育恩塔尔荒野箭配合良好。**歌利亚巨人**很多人选，却会让胜率下降 2.5 个百分点。

两侧的面板回答接下来的两个问题。

- **我的出装会怎么变？** 收集者会提前到无尽之刃之前。再拿到灵魂虹吸，就能凑齐一组胜率 58% 的三件套。
- **为什么选它？** 对局结果、你的装备和强化符文本身，各自贡献了多少，都列得清清楚楚。

<details>
<summary><b>+6.1 对我的胜算意味着什么？</b></summary>

Riemann 让每个选择都从 50% 起算，方便放在同一把尺子上比较。一个价值 +6.1 个百分点的强化符文，在这把尺子上就是 **56.1%**。你的实际胜算还取决于玩家水平、双方阵容和局势。

[了解模型如何结合历史对局与你的出装（英文）](MATH.md#mayhem)。

</details>

## 阵亡时就知道该买什么

<p align="center">
  <img src="assets/overlay/zh-CN/build.png" alt="出装面板。下一件是无尽之刃，+6.3，还差 620 金币，下面是三个备选、鞋子和防御。旁边是选无尽之刃的理由和敌方队伍的伤害。" width="720" />
</p>

阵亡时面板会自动展开，回到战斗后收成一条小横条。下一件装备周围的圆环随你的金币填满，买得起时变成绿色。

拖动标签可以移动面板，拉动右下角可以调整大小，想看理由时点开**详情**。Riemann 会记住你的布局。

- **出装跟着对局走。** 如果某个强化符文让另一件装备变得更好，Riemann 会替换它并说明原因。点击**撤销**可以换回原来的装备。金币多少不会改变出装计划。
- **差距小就如实显示。** 横条表示每个估计可能偏差多少。有 64% 的可能优于收集者，只能算略占上风；低于 60% 时，Riemann 会直接说两者不相上下。
- **防御按这支敌方队伍计算。** 计入敌方穿透后，78 点护甲在这里相当于 61 点；即便如此，同样的金币买护甲，防护效果仍是生命值的 1.6 倍。

<p align="center">
  <img src="assets/overlay/zh-CN/moments.png" alt="另外三个时刻：先买女神之泪再合时光之杖；出装完成后卖掉育恩塔尔荒野箭，换成卢安娜的飓风；小横条提示现在就能买无尽之刃。" width="680" />
  <br /><sub>尽早买女神之泪。出装完成后替换装备。战斗时只留一条小横条。</sub>
</p>

## 斗魂竞技场：以前四为目标

<p align="center">
  <img src="assets/overlay/zh-CN/arena.png" alt="武器大师的斗魂竞技场面板。下一件是三相之力，前四率 +5.4 个百分点，现在就能买。旁边是它的战绩，以及下一支队伍的装备、强化符文和伤害类型。" width="680" />
</p>

在斗魂竞技场中，数字表示一个选择能为你的**前四率**增加多少。Riemann 会给强化符文、传说装备、棱彩装备和属性锻造器排序，并更看重你下一个要面对的队伍。

活得越久的队伍买的装备越多，所以后期装备的数据看起来比实际更强。Riemann 会显示装备的战绩，并单独估计**现在**买它能带来多少提升。

<p align="center">
  <img src="assets/overlay/zh-CN/stats.png" alt="三张属性碎片。攻击速度是最佳选择，从 1.10 提高到 1.34，伤害 +17%。生命值 +14%。暴击几率已达 100% 上限，不再有提升。" width="860" />
  <br /><sub>属性锻造器：每张碎片现在会给你的英雄带来什么变化。</sub>
</p>

**属性锻造器**会结合你现有的装备和强化符文，显示每项属性对你的英雄有什么作用：图中攻击速度从 1.10 提高到 1.34，相当于伤害提高 17%。如果某项属性已经到了上限，也会直接标明。

按 <kbd>Tab</kbd> 可以更新计分板上能看到的强化符文和等级。

<details>
<summary><b>值得重随吗？</b></summary>

每张卡牌都有自己的重随次数。Riemann 会把屏幕上最好的强化符文，与重随它之后你会拥有的结果作比较：**新卡牌和屏幕上第二好的那张，取更好的一个**。假设第二好的价值 1 点，卡池还剩四张，分别是 0、1、2、3 点。

```math
\text{重随之后}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

如果最好的那张价值 1.5 点，Riemann 会建议重随它；如果是 2 点，就建议留下。另外两张可以放心重随，不会失去最好的那张。因此，当重随它们平均至少能增加 1 点时，Riemann 会提醒你先这样做。[查看完整卡池的计算（英文）](MATH.md#offers-and-rerolls)。

</details>

## 快速开始

需要 **Windows 10 或 11**，英雄联盟设为**无边框**模式，分辨率 **1920×1080** 或 **2560×1440**。

1. [下载 Riemann](https://github.com/koobzaar/Riemann/releases/download/v0.3.0/Riemann_0.3.0_x64-setup.exe) 并运行安装程序。它只为当前用户安装。安装程序没有 Windows 发布者证书，所以 Windows 可能会弹出 SmartScreen 警告。
2. 打开 Riemann。窗口会告诉你覆盖层是否已开启；关闭窗口后，它仍留在系统托盘中。语言、主题和覆盖层的大小也在这里设置。
3. 进入**海克斯大乱斗**或**斗魂竞技场**。对局加载后，覆盖层就会出现。

Riemann 支持**简体中文**、**英语**和**葡萄牙语**。它在启动时和每隔 30 分钟检查 GitHub 上的更新，验证签名，并在英雄联盟关闭时安装。如果你的版本早于 v0.2.1，请手动安装一次当前版本。

<details>
<summary>卡牌名称没有被识别</summary>

Riemann 使用 Windows 自带的文字识别，按你的游戏语言读取卡牌。如果缺少对应的语言包，窗口会提醒你。要添加语言包，请在管理员 PowerShell 窗口中运行你的语言对应的那一行。

```powershell
Add-WindowsCapability -Online -Name 'Language.OCR~~~en-US~0.0.1.0'
Add-WindowsCapability -Online -Name 'Language.OCR~~~pt-BR~0.0.1.0'
Add-WindowsCapability -Online -Name 'Language.OCR~~~zh-CN~0.0.1.0'
```

如果某张卡牌还是读不出来，请在 Riemann 窗口中输入它的名称。

</details>

<details>
<summary>在腾讯服务器上使用</summary>

Riemann 认识中文名称，也会在腾讯客户端的安装位置寻找游戏。但它**还没有在腾讯服务器上测试过**，也没有测试过与其反作弊系统同时运行的情况。如果你试用了，欢迎[提交 issue](https://github.com/koobzaar/Riemann/issues) 告诉我们结果。

</details>

## 工作原理

1. **读取对局。** 开源的 Windows 客户端通过 Riot 的本地 Live Client Data API 读取你的英雄、装备、金币、属性和双方队伍。Windows 文字识别负责读取卡牌名称。在斗魂竞技场中，客户端还会读取回合、队伍生命值和计分板。
2. **给选择排序。** 客户端把对局状态发送给后端，后端将 16.24 版本的对局结果与你出装的机制结合起来。它会计算法力转生命值这类属性转化，并查看哪些强化符文三件套在真实对局中配合得好。
3. **给出依据。** 屏幕上的每个数字都附有理由、样本数和误差范围。

客户端会连接后端、Riot 的本地 API、提供图标的 CommunityDragon 和提供更新的 GitHub。它从不读取或修改游戏内存。玩家名称不会离开你的电脑。覆盖层会请求 Windows 不将它录入屏幕截图和录像。

## 开发

Windows 客户端位于 [`client/`](client/)。请参阅[架构说明](client/ARCHITECTURE.md)和[贡献指南](client/AGENTS.md)（均为英文）。推荐引擎是私有的。在仓库根目录运行以下命令。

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
<summary>从源码构建 Windows 安装程序</summary>

需要 [Rust](https://rustup.rs)（stable）、[Node.js](https://nodejs.org) 22.18+ 和 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)，并选择**使用 C++ 的桌面开发**工作负载。

```powershell
cd client/app
npm ci
$env:RIEMANN_DEFAULT_BACKEND = "https://35-211-234-65.sslip.io"
npx tauri build
# Output: client/target/release/bundle/nsis/Riemann_0.3.0_x64-setup.exe
```

</details>

## 数据来源与法律声明

海克斯大乱斗的强化符文胜率统计和三件套数据由 [aramgg.com](https://aramgg.com) 通过 ARAMGG Developer API（Community Attribution 等级）提供。游戏素材、英雄、装备和强化符文来自 [CommunityDragon](https://communitydragon.org)，装备 / 核心出装和斗魂竞技场统计来自 [OP.GG](https://op.gg)。

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
