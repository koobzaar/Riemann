<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/header-zh-CN-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/readme/header-zh-CN-light.svg" />
  <img src="assets/readme/header-zh-CN-light.svg" alt="Riemann。数学宅打造，献给数学宅。" width="760" />
</picture>

<p>英雄联盟<b>海克斯大乱斗</b>（ARAM: Mayhem）和<b>斗魂竞技场</b>（Arena）的覆盖层工具。<br />
它读取你正在打的这一局，显示该选哪个强化符文、下一件该买什么。</p>

<p><a href="https://github.com/koobzaar/Riemann/releases/download/v0.3.2/Riemann_0.3.2_x64-setup.exe"><img src="assets/readme/download-zh-CN.svg" alt="下载 Windows 版" height="54" /></a></p>

<p><sub>Windows · 免费 · 无需账号 · 16.24 版本 · <a href="#安装">安装</a> · <a href="MATH.md">数学原理（英文）</a> · <a href="https://github.com/koobzaar/Riemann/releases/latest">所有版本</a></sub></p>

<p><sub><a href="README.md">English</a> · <a href="README.pt-BR.md">Português</a> · <b>简体中文</b> · <a href="README.ko.md">한국어</a></sub></p>

</div>

## 强化符文

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/pick-narrow.webp" />
    <img src="assets/overlay/zh-CN/pick.webp" alt="艾希的三套出装遇到同样的三张牌。每张牌在她身上的战绩：魔法飞弹 0.0，小蜜蜂！！！ +1.5，暴击律动 +2.2。法术强度出装时，魔法飞弹最好，+3.0。攻击特效出装时，小蜜蜂！！！最好，+5.4。暴击出装时，暴击律动最好，+5.7。" width="1062" />
  </picture>
</p>

艾希的三套出装，遇到同样的三张牌。最上面一行是每张牌在她身上的历史战绩，下面几行是 Riemann 读取她的装备和强化符文之后显示的结果。

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/offer-narrow.webp" />
    <img src="assets/overlay/zh-CN/offer.webp" alt="小蜜蜂！！！被标为最佳选择，+5.4。旁边是加起来等于这个数字的各行、误差范围，以及与暴击律动的比较。" width="657" />
  </picture>
</p>

牌旁边的面板列出最佳选择的计算过程；鼠标移到另一张牌上，就显示那一张的。小蜜蜂！！！从 +1.5 起步，来自艾希的 26,105 场对局。蜜蜂会触发攻击特效，所以破败王者之刃和海妖杀手都会加分。那些对局已经包含蜜蜂在她常见出装中的作用，因此再减去 0.9。

“伤害”一列是她在阵亡前能多打出的伤害，以没有任何装备的艾希为基准。如果最好的牌优于第二张的可能性不到 60%，标签会写明两者几乎持平。

<sub>数字表示胜率的百分点。本页的对局都是虚构的，其中的数字来自 2026 年 12 月 26 日的线上服务器（16.24 版本）。</sub>

## 装备

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/build-narrow.webp" />
    <img src="assets/overlay/zh-CN/build.webp" alt="出装面板。下一件是界弓，+7.5，还差 790 金币，下面是三个备选，以及同样金币下防护更多的属性。旁边是选界弓的理由和敌方队伍的伤害。最下面是战斗时留在屏幕上的小横条。" width="812" />
  </picture>
</p>

阵亡时面板会展开，回到战斗后收成一条小横条。下一件装备周围的圆环随你的金币填满，买得起时变成绿色。

图中的卡莎刚拿到注魔，它给界弓加了 3.7。如果某个强化符文让另一件装备排到前面，面板会换上它，说明原因，并保留**撤销**。横条是误差范围：界弓有 75% 的可能优于纳什之牙。

防御按敌方队伍计算。计入影流之主的穿甲和光辉女郎的法术穿透后，62 点护甲相当于 53 点，41 点魔法抗性相当于 37 点。在这一局，同样的金币买生命值防护更多。

它还会提示何时该提前买女神之泪，以及出装成型后该换掉哪一件。拖动标签可以移动面板，拉动右下角可以调整大小。

## 斗魂竞技场

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/arena-narrow.webp" />
    <img src="assets/overlay/zh-CN/arena.webp" alt="武器大师的斗魂竞技场面板。下一件是三相之力，前四率 +9.3 个百分点，现在就能买。旁边是它的战绩，以及下一支队伍的装备、强化符文和伤害类型。" width="746" />
  </picture>
</p>

在斗魂竞技场，数字表示一个选择让前四率增加多少，适用于强化符文、传说装备、棱彩装备和属性锻造器。下一个要面对的队伍权重更高。

活得越久的队伍买的装备越多，所以后期装备的战绩看起来比实际更好。面板会显示战绩，并单独计算现在买它值多少。

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/overlay/zh-CN/stats-narrow.webp" />
    <img src="assets/overlay/zh-CN/stats.webp" alt="暴走萝莉的三张属性碎片。生命值是最佳选择，从 2,380 提高到 2,755，增加 16%。攻击速度从 1.42 提高到 1.64，伤害增加 12%。暴击几率已达 100% 上限，不再有提升。" width="920" />
  </picture>
</p>

属性锻造器按你的英雄当前的状态计算。图中的暴走萝莉暴击几率已经是 100%，所以暴击碎片的价值是 0%。

按 <kbd>Tab</kbd> 可以更新计分板上能看到的强化符文和等级。

<details>
<summary>刷新</summary>

每张牌都有自己的刷新次数。Riemann 会把屏幕上最好的强化符文，与刷新它之后你会拥有的结果作比较：新牌和屏幕上第二好的那张，取更好的一个。假设第二好的价值 1 点，卡池还剩四张，分别是 0、1、2、3 点。

```math
\text{刷新之后}=\frac{1+1+2+3}{4}=1.75\ \text{pp}
```

如果最好的那张价值 1.5 点，它会建议刷新；如果是 2 点，就建议留下。刷新另外两张不会失去最好的那张，所以当这样做平均至少能增加 1 点时，它会建议先刷新它们。[完整卡池的计算](MATH.md#offers-and-rerolls)见 MATH.md（英文）。

</details>

## 数学

每个选择都从 ½ 起算，黎曼当年也猜想他的零点就在那里。得分等于过去的对局对它的评价（$`A`$）加上你的出装带来的变化（$`M`$）。

```math
S=A+M,\qquad \Delta=100\left(\sigma(S)-\tfrac{1}{2}\right)
```

以攻击特效出装下的小蜜蜂！！！为例，$`A=0.061`$，$`M=0.154`$。

```math
\Delta=100\left(\sigma(0.215)-\tfrac{1}{2}\right)=5.4
```

在这把尺子上，+5.4 就是 55.4%。真实对局的胜算还取决于玩家、双方阵容和局势。

其余内容都在 [MATH.md](MATH.md)（英文）里：强化符文的混合先验、针对冷门装备的选择偏差修正、用 Shapley 值分配功劳，以及刷新的期望值。如果发现错误，欢迎[提交 issue](https://github.com/koobzaar/Riemann/issues)。

## 安装

需要 **Windows 10 或 11**，英雄联盟设为**无边框**模式，分辨率不低于 **1024×768**。Riemann 在 **1920×1080** 和 **2560×1440** 下经过实测。在其他分辨率或画面比例下，它按游戏自身的布局来定位卡牌，并且在斗魂竞技场中不读取回合、队伍生命值和计分板。

1. [下载安装程序](https://github.com/koobzaar/Riemann/releases/download/v0.3.2/Riemann_0.3.2_x64-setup.exe)并运行。它只为当前用户安装。安装程序没有 Windows 发布者证书，所以 Windows 可能会弹出 SmartScreen 警告。
2. 打开 Riemann。窗口会显示覆盖层是否已开启；关闭窗口后，它仍留在系统托盘中。语言、主题和覆盖层的大小也在这里设置。
3. 进入**海克斯大乱斗**或**斗魂竞技场**。对局加载后，覆盖层就会出现。

Riemann 支持简体中文、英语和葡萄牙语。它在启动时和每隔 30 分钟检查 GitHub 上的更新，验证签名，并在英雄联盟关闭时安装。如果你的版本早于 v0.2.1，请手动安装一次当前版本。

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

1. Windows 客户端是开源的，通过 Riot 的本地 Live Client Data API 读取你的英雄、装备、金币、属性和双方队伍。Windows 文字识别负责读取卡牌名称。在斗魂竞技场中，客户端还会读取回合、队伍生命值和计分板。
2. 它把对局状态发送给后端，后端将 16.24 版本的对局结果与你出装的机制结合起来，例如法力转化为生命值，或者三个在真实对局中配合得好的强化符文。
3. 结果连同理由、样本数和误差范围一起返回，由覆盖层显示在游戏画面上。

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
# Output: client/target/release/bundle/nsis/Riemann_0.3.2_x64-setup.exe
```

</details>

## 数据来源与法律声明

海克斯大乱斗的强化符文胜率统计和三件套数据由 [aramgg.com](https://aramgg.com) 通过 ARAMGG Developer API（Community Attribution 等级）提供。游戏素材、英雄、装备和强化符文来自 [CommunityDragon](https://communitydragon.org)，装备 / 核心出装和斗魂竞技场统计来自 [OP.GG](https://op.gg)。

Riemann isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
