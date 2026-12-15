<div align="center">
  <img src="branding/app-icon.png" width="88" height="88" alt="AntiGravity Switch 应用图标">
  <h1>AntiGravity Switch</h1>
  <p>集中管理 Antigravity 账号，快捷切换，随时查看额度和用量。</p>
  <p><a href="README.md">English</a> · <a href="#安装">安装方法</a> · <a href="https://github.com/anglee0323/agy-switch/releases/latest">下载</a> · <a href="docs/cli.md">命令行指南</a></p>
</div>

## 能做什么

本分支将登录交给官方客户端。主界面、托盘和终端共用本地账号列表。已发布的旧安装包可能仍使用旧流程。

- 添加邮箱、编辑备注、拖动排序，查看本机用量和费用估算。
- 在 Windows 上按邮箱匹配 Chrome 个人资料。重复匹配可在编辑备注时指定。
- 手动查询当前官方 CLI 的额度。历史选择仅供参考，停用后台批量刷新和自动切换。

[账号与登录说明](docs/account-scopes.md) · [Windows 使用说明](docs/windows.md#integrated-chrome-sign-in)

以下截图展示旧版本的布局，部分操作已调整。

<table>
  <tr>
    <td width="72%" valign="top"><strong>用量首页</strong><br><img src="docs/screenshots/2026-10-06/dashboard-zh.png" alt="用量首页"></td>
    <td width="28%" valign="top"><strong>macOS 菜单栏</strong><br><img src="docs/screenshots/2026-10-06/menu-bar-zh.png" alt="macOS 菜单栏"></td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%" valign="top"><strong>账号列表</strong><br><img src="docs/screenshots/2026-10-06/accounts-list-zh.png" alt="账号列表"></td>
    <td width="50%" valign="top"><strong>账号卡片</strong><br><img src="docs/screenshots/2026-10-06/accounts-cards-zh.png" alt="账号卡片"></td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%" valign="top"><strong>设置</strong><br><img src="docs/screenshots/2026-10-06/settings-zh.png" alt="设置"></td>
    <td width="50%" valign="top"><strong>命令行看板</strong><br><img src="docs/screenshots/2026-10-06/cli-zh.png" alt="命令行看板"></td>
  </tr>
</table>

图库展示的是 macOS 4.9.0，后续变化见下文及相关指南。菜单栏的用量和额度为展示用示例数据，账号备注保留用户输入的语言。[截图来源](docs/screenshots/2026-10-06/README.md)

## 安装

从 **[GitHub Releases](https://github.com/anglee0323/agy-switch/releases/latest)** 下载对应平台的安装包，当前版本为 **4.10.20**。应用全名是 AntiGravity Switch，仓库和命令行使用 `agy-switch`。

| 平台 | 桌面安装方式 | 命令行入口 |
| --- | --- | --- |
| macOS · Apple Silicon | Homebrew 或 macOS ARM64 ZIP | Homebrew 安装自带 |
| Windows · x64 | Windows x64 安装程序 | 安装程序自带，也可单独下载命令行 ZIP |
| Linux · x64 | Linux AMD64 deb | deb 自带，也可单独下载命令行 tar.gz |

目前不提供 Intel Mac、Windows ARM 和 Linux ARM 安装包。Linux 桌面包以 Ubuntu 22.04 为构建基线；命令行无需显示环境，但仍需要 GTK3/WebKitGTK 运行库。

### macOS

通过 Homebrew 同时安装应用和命令行：

```sh
brew tap anglee0323/agy-switch https://github.com/anglee0323/agy-switch.git
brew install --cask anglee0323/agy-switch/agy-switch
```

Homebrew 7 及以上版本在信任 tap 之前会拒绝加载第三方 cask。若提示 untrusted tap，请先确认仓库来源，再执行 `brew trust --tap anglee0323/agy-switch`（或按 Homebrew 提示的命令）后重试。这是 Homebrew 自身的检查，不会改变 macOS 的签名或 Gatekeeper 行为。

也可以下载 **macOS ARM64 ZIP**，解压后将应用移入 Applications（应用程序）目录。[Homebrew 安装与升级](docs/homebrew.md)

### Windows

下载并运行 **Windows x64 安装程序**（`agy-switch-<版本>-windows-x64-setup.exe`）。安装程序支持中文和英文，安装到当前用户目录。

如果只用命令行，解压 **Windows x64 命令行 ZIP**，在该目录打开 PowerShell：

```powershell
.\agy-switch.exe
```

[Windows 安装与故障排查](docs/windows.md)

### Linux

下载 **Linux AMD64 deb**，使用实际文件名安装：

```sh
sudo apt install ./agy-switch-4.10.20-linux-amd64.deb
agy-switch-desktop       # 桌面应用
agy-switch              # 命令行看板
```

如果只用命令行，可以下载 **Linux AMD64 命令行 tar.gz**。桌面托盘是否可用取决于桌面环境。[Linux 依赖与安装](docs/linux.md)

**系统信任检查：** 当前 macOS 安装包尚无 Developer ID 签名和公证，Windows 安装程序尚无 Authenticode 签名，系统可能阻止启动或提示安全确认。Homebrew 不会绕过这些检查。发布清单列出安装包的 SHA-256，更新源包含更新签名。[安装包验证与当前限制](docs/maintainers/4.10.20-public-acceptance.md)

## 第一次使用

1. 在账号页添加邮箱。已有账号可直接使用。
2. 点击“前往官方登录”。Windows 检测到匹配的 Chrome 配置时会尝试发起官方 agy 登录。请核对 Google 页面显示的邮箱。如需授权码，只输入到官方 agy 终端。
3. 在 Antigravity 内核对实际登录账号。CLI 登录和 App 登录可能不同。
4. 点击“查当前 CLI 额度”或托盘右上角的刷新按钮。查询前后登录邮箱一致且唯一匹配本地账号时，更新该行的 5 小时和每周额度。其他账号需在官方 CLI 登录后各查一次。

启用可选的 [StatusLine 同步](docs/cli.md#passive-quota-updates) 后，正常使用交互式 CLI 时会自动记录对应账号的额度。「刷新全部缓存」只读取本机记录，未使用的账号仍显示上次记录，已到重置时间的数值会隐藏。

语言和主题设置只作用于 Switch 本身。此版本不再读取旧版的 App 汉化设置。

## 日常操作

| 想做什么 | 在哪里操作 |
| --- | --- |
| 查看近期用量和模型费用 | 首页，选择统计范围，再切换 Token 用量或预估费用 |
| 查看近期首字延迟和正文速度 | 首页，跨模型汇总桌面端与 CLI 最近最多 10 次有效正文回复的中位数，并注明样本数（[说明](docs/response-performance.md)） |
| 选择首页卡片并调整顺序 | 设置 > 常规偏好 > 首页卡片，勾选显示内容、拖动调整位置，修改自动保存 |
| 比较 5 小时和每周额度 | 账号管理，选择额度周期及列表或卡片视图 |
| 估算额度对应的费用 | 账号管理，在设置中开启配额价值后查看已用与剩余的美金/人民币金额及等效 Token（[说明](docs/quota-valuation.md)） |
| 修改账号备注或调整顺序 | 账号管理，编辑备注或拖动账号排序 |
| 配置网络代理 | 设置 > 常规偏好 > 网络代理，默认跟随系统，修改自动应用（[路由说明](docs/account-scopes.md#network-routing)） |
| 不打开主窗口就查看额度和切换 | macOS 菜单栏，或 Windows/Linux 托盘看板 |
| 选择快捷看板显示的模型系列 | 设置，选择 Gemini、Claude/GPT 或两组系列 |
| 显示重置倒计时 | 设置，选择悬浮显示、始终显示或隐藏 |
## 命令行使用

```sh
agy-switch accounts list
agy-switch quota user@example.com
agy-switch refresh --json
agy-switch switch user@example.com
```

命令行语义见[命令行指南](docs/cli.md)。

## 额度、费用与更新

### 额度数据

记录的额度及重置时间只代表上一次观测。重置时间到达后请手动重新查询。

接口返回的 Gemini 4 Argon 周额度或 Gemini 4 Carbon 额度会独立展示，不混入普通 Gemini 共享池；是否可见取决于账号接口实际返回的数据。[数据来源与限制](docs/quota-pools.md)

通过官方 agy login --status 核对身份，agy usage --json 只查当前会话。无法确认归属时仅展示本次结果。

### 费用估算

费用估算根据已知模型价格，计算本机用量按 API 计费时对应的费用，不是实际订阅账单。`gemini-3.8-flash-exp-b`、`Gemini 3.8 Flash (High)` 等实验和推理标签，按同版本基础型号估算；Gemini 4 Carbon/Hydrogen 的档位与 Claude 5.5 的档位按各自型号计价；报价表有完全匹配的价格时优先使用。Flash Lite 和媒体型号独立计价。未知或冲突的价格标记为未计价，不计入预估合计。价格每天从 Google Gemini 与 Anthropic Claude 官方价格页解析一次；解析不到时回退到内置价格表并给出提示。桌面应用会刷新价格缓存，命令行读取本机缓存。[计价规则](docs/dashboard-overview.md)

### 本地用量刷新

首页在可见时每分钟扫描一次，回到窗口时立即重扫。扫描时间和最新用量记录时间分别显示：模型回复结束后，后台脚本仍可继续运行，这段时间可能没有新增 Antigravity Token。刷新会重新读取本地记录。[首页数据说明](docs/dashboard-overview.md)

### 运行中的任务

Switch 不会为切号强制关闭任务或退出客户端。已运行的任务可能沿用原会话。

### 更新

在应用中检查更新，有新版本时选择**下载并安装**。安装仍受系统权限和信任检查限制；4.9.1 起，Mac 当前安装未通过系统信任检查时，会在下载前打开发布页并提示手动更新；无感自动安装仍受上述签名限制影响。Homebrew 用户也可以执行：

```sh
brew update
brew upgrade --cask anglee0323/agy-switch/agy-switch
```

命令行只检查更新，不执行安装。[各平台更新方式](docs/software-updates.md)

### 本机数据

数据默认保存在 ~/.antigravity_tools，可通过 ABV_DATA_DIR 指定其他位置。旧记录可能包含敏感凭据，请妥善保管。

## 更多文档与开发

[命令行参考](docs/cli.md) · [macOS/Homebrew](docs/homebrew.md) · [Windows](docs/windows.md) · [Linux](docs/linux.md) · [平台验证记录](docs/maintainers/native-gui-acceptance.md) · [发布检查清单](docs/maintainers/release-checklist.md)

从源码运行需要 Node.js 22+、Rust stable，以及平台指南中列出的依赖：

```sh
npm ci
npm run tauri dev
```

`main` 可能包含比最新公开版本更新的维护改动。源码构建在准备 release 前保留当前版本号，请用 `git rev-parse HEAD` 记录实际构建的代码。

macOS 使用 [Apple Silicon 源码构建步骤](docs/homebrew.md#build-from-source)，Windows 使用 `./scripts/build-windows.ps1`，Linux 使用 `./scripts/build-linux-deb.sh --native` 或 `--docker`。原生窗口、命令行和安装包的验证记录见上方链接；构建成功不代表所有真实账号操作和桌面集成场景均已验证。

基于 [lbjlaq/Antigravity-Manager](https://github.com/lbjlaq/Antigravity-Manager) 衍生，采用 [CC BY-NC-SA 4.0](LICENSE) 许可。

## 社区

[LINUX DO 社区](https://linux.do)
