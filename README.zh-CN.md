<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/header-zh-CN-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/readme/header-zh-CN-light.svg" />
  <img src="assets/readme/header-zh-CN-light.svg" alt="Riemann。数学宅打造，献给数学宅。" width="760" />
</picture>

<h3>强度榜不知道你出了什么装备，Riemann 知道。</h3>

<p>这一局该选哪个强化符文，下一件该买什么，直接显示在游戏画面上。<br />
适用于英雄联盟的<b>海克斯大乱斗</b>（ARAM: Mayhem）和<b>斗魂竞技场</b>（Arena），Windows 平台。</p>

<p><a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.1/Riemann_0.3.1_x64-setup.exe"><img src="assets/readme/download-zh-CN.svg" alt="下载 Windows 版" height="54" /></a></p>

<p><sub>免费 · 无需账号和 API 密钥 · 6 MB · 16.24 版本 · <a href="#快速开始">快速开始</a> · <a href="MATH.md">数学原理（英文）</a> · <a href="https://github.com/koobzaar/Riemann/releases/latest">所有版本</a></sub></p>

<p><sub><a href="README.md">English</a> · <a href="README.pt-BR.md">Português</a> · <b>简体中文</b> · <a href="README.ko.md">한국어</a></sub></p>

</div>

## 同一个英雄，同样三张牌，三个正确答案

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/pick-narrow.webp" />
    <img src="assets/overlay/zh-CN/pick.webp" alt="卡莎在三局里遇到同样的三张牌。只看胜率：物理转魔法 +0.8，注魔 +0.5，点亮他们！ −0.1。攻击特效出装时，注魔最好，+4.0。AP 出装时，物理转魔法最好，+2.6。AP 出装加上另外两个强化符文时，点亮他们！最好，+7.6。" width="1062" />
  </picture>
</p>

你在玩卡莎，刷出了这三个银色强化符文。只看胜率的话，每一局都该拿物理转魔法。Riemann 会先看你手里有什么，于是这三张牌各有一局是正确答案。

<b>点亮他们！</b>的历史战绩是三张里最差的，只有 −0.1。如果你已经有了虚幻武器和循环往复，它就值 **+7.6**。

<sub>本页的对局都是示例。数字来自 2026 年 12 月 26 日的线上服务器（16.24 版本），面板由覆盖层自己绘制。在海克斯大乱斗中，数字表示胜率的百分点。</sub>

## 和强度榜放在一起看

| | 强度榜 | Riemann |
| :-- | :-- | :-- |
| 你的装备、金币和强化符文 | 看不到 | 从对局中读取 |
| 答案 | 每个英雄一个 | 随你的出装变化 |
| 依据 | 一个字母或一个胜率 | 每个原因一行，加起来就是总数 |
| 有多大把握 | 很少说明 | 误差范围，以及胜过第二选择的可能性 |
| 两个选择很接近 | 照样分出先后 | 直接说几乎持平 |
| 护甲、魔抗还是生命值 | 自己判断 | 面对这支队伍，同样的金币各能防多少 |
| 斗魂竞技场的刷新 | 自己判断 | 拿你最好的牌和刷新的平均结果比较 |
| 在哪里看 | 通常要切到别的窗口 | 就在游戏画面上 |

## 每个数字都列出算式

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/offer-narrow.webp" />
    <img src="assets/overlay/zh-CN/offer.webp" alt="点亮他们！被标为最佳选择，+7.6。旁边是加起来等于这个数字的各行、误差范围、对出装的影响，以及与另外两张牌的比较。" width="968" />
  </picture>
</p>

每张牌上方有一个数字和一个理由。旁边的面板列出计算过程，每一行加起来就是总数。“点亮他们！”从 −0.1 起步，来自 4,893 场对局。虚幻武器加 4.5，循环往复加 4.0，额外伤害加 0.9。最后减去 1.7，因为那些对局里已经算进了一部分，得到 +7.6。

每个估计还有误差范围：这一个最差 +3.5，最好 +11.6。两个选择接近到分不出高下时，Riemann 会直接说几乎持平。

<details>
<summary><b>+7.6 对我的胜算意味着什么？</b></summary>

Riemann 让每个选择都从 50% 起算，方便放在同一把尺子上比较。一个价值 +7.6 个百分点的强化符文，在这把尺子上就是 **57.6%**。你的实际胜算还取决于玩家水平、双方阵容和局势。

[了解模型如何结合历史对局与你的出装（英文）](MATH.md#mayhem)。

</details>

## 复活之前就知道该买什么

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/build-narrow.webp" />
    <img src="assets/overlay/zh-CN/build.webp" alt="出装面板。下一件是界弓，+7.5，还差 790 金币，下面是三个备选，以及同样金币下防护更多的属性。旁边是选界弓的理由和敌方队伍的伤害。最下面是战斗时留在屏幕上的小横条。" width="812" />
  </picture>
</p>

阵亡时面板会自动展开，回到战斗后收成一条小横条。下一件装备周围的圆环随你的金币填满，买得起时变成绿色。

- **出装跟着对局走。** 你刚拿到的注魔给界弓加了 3.7 个百分点。如果某个强化符文让另一件装备变得更好，Riemann 会替换它并说明原因。点击**撤销**可以换回原来的装备。它还会提示何时该提前买女神之泪，以及出装成型后该换掉哪一件。
- **差距小就如实显示。** 横条表示每个估计可能偏差多少。界弓有 75% 的可能优于纳什之牙。低于 60% 时，Riemann 会说两者几乎持平。
- **防御按这支敌方队伍计算。** 计入影流之主的穿甲和光辉女郎的法术穿透后，你的 62 点护甲相当于 53 点，41 点魔法抗性相当于 37 点。在这一局，同样的金币买生命值防护更多。

拖动标签可以移动面板，拉动右下角可以调整大小。Riemann 会记住你的布局。

## 斗魂竞技场：以前四为目标

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/arena-narrow.webp" />
    <img src="assets/overlay/zh-CN/arena.webp" alt="武器大师的斗魂竞技场面板。下一件是三相之力，前四率 +9.3 个百分点，现在就能买。旁边是它的战绩，以及下一支队伍的装备、强化符文和伤害类型。" width="746" />
  </picture>
</p>

数字表示一个选择能为你的**前四率**增加多少。Riemann 会给强化符文、传说装备、棱彩装备和属性锻造器排序，并更看重你下一个要面对的队伍。

活得越久的队伍买的装备越多，所以后期装备的数据看起来比实际更强。Riemann 会显示装备的战绩，并单独估计**现在**买它能带来多少提升。

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/stats-narrow.webp" />
    <img src="assets/overlay/zh-CN/stats.webp" alt="暴走萝莉的三张属性碎片。生命值是最佳选择，从 2,380 提高到 2,755，增加 16%。攻击速度从 1.42 提高到 1.64，伤害增加 12%。暴击几率已达 100% 上限，不再有提升。" width="920" />
  </picture>
</p>

**属性锻造器**会结合你现有的装备和强化符文，显示每项属性对你的英雄有什么作用。图中的暴走萝莉暴击几率已经是 100%，再拿一个暴击碎片也不会有提升，牌上方的标签会直接写明。

按 <kbd>Tab</kbd> 可以更新计分板上能看到的强化符文和等级。

<details>
<summary><b>值得刷新吗？</b></summary>

每张卡牌都有自己的刷新次数。Riemann 会把屏幕上最好的强化符文，与刷新它之后你会拥有的结果作比较：**新卡牌和屏幕上第二好的那张，取更好的一个**。假设第二好的价值 1 点，卡池还剩四张，分别是 0、1、2、3 点。

```math
\text{刷新之后}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

如果最好的那张价值 1.5 点，Riemann 会建议刷新它；如果是 2 点，就建议留下。另外两张可以放心刷新，不会失去最好的那张。因此，当刷新它们平均至少能增加 1 点时，Riemann 会提醒你先这样做。[查看完整卡池的计算（英文）](MATH.md#offers-and-rerolls)。

</details>

## 写给数学宅

ARAM 是 All Random, All Mid 的缩写。我们跟这个 *Random* 较上劲了。

一个选择的得分，等于过去的对局对它的评价（$`A`$）加上你的出装带来的变化（$`M`$）。每个选择都从 ½ 起算，黎曼猜想认为他那个函数的非平凡零点也全都落在这条线上。我们这条更容易验证。

```math
S=A+M,\qquad \Delta=100\left(\sigma(S)-\tfrac{1}{2}\right)
```

以第一张图最后一行的“点亮他们！”为例，$`A=-0.004`$，$`M=0.311`$。

```math
\Delta=100\left(\sigma(0.307)-\tfrac{1}{2}\right)=7.6
```

其余内容都在 [MATH.md](MATH.md)（英文）里：强化符文的混合先验、针对冷门装备的选择偏差修正、用 Shapley 值分配功劳，以及刷新的期望值。如果发现错误，欢迎[提交 issue](https://github.com/koobzaar/Riemann/issues)。

<details>
<summary><b>这个标志是什么意思？</b></summary>

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/logo.svg" />
  <img src="assets/logo.svg" alt="Riemann 标志：三张牌扣成一个环，其中一张是绿色" width="96" />
</picture>

三张牌互相扣住，因为只看其中一张判断不出好坏。绿色的那张就是你的选择。

</details>

## 快速开始

需要 **Windows 10 或 11**，英雄联盟设为**无边框**模式，分辨率 **1920×1080** 或 **2560×1440**。

1. [下载 Riemann](https://github.com/koobzaar/Riemann/releases/download/v0.3.1/Riemann_0.3.1_x64-setup.exe) 并运行安装程序。它只为当前用户安装。安装程序没有 Windows 发布者证书，所以 Windows 可能会弹出 SmartScreen 警告。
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
# Output: client/target/release/bundle/nsis/Riemann_0.3.1_x64-setup.exe
```

</details>

## 数据来源与法律声明

海克斯大乱斗的强化符文胜率统计和三件套数据由 [aramgg.com](https://aramgg.com) 通过 ARAMGG Developer API（Community Attribution 等级）提供。游戏素材、英雄、装备和强化符文来自 [CommunityDragon](https://communitydragon.org)，装备 / 核心出装和斗魂竞技场统计来自 [OP.GG](https://op.gg)。

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
