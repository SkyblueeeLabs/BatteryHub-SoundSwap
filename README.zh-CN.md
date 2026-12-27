# SoundSwap

**这是 [BatteryHub](https://github.com/ferloom/Wireless-Device-Battery-Monitor) 的非官方插件（Add-on）** —— BatteryHub 是一款开源的 Windows 任务栏电量与设备监控工具；SoundSwap 为它加上「从任务栏一键切换播放与录音设备」的能力。

- **宿主项目 BatteryHub：** https://github.com/ferloom/Wireless-Device-Battery-Monitor
- **本插件项目 SoundSwap：** https://github.com/SkyblueeeLabs/BatteryHub-SoundSwap

双击（或按快捷键）即可在选定的输出设备之间轮换默认设备；配合一个清爽的 macOS 风格管理面板，你可以决定哪些设备参与轮换、给它们起好记的中文名，并标记为音响、耳机或显示器，让 BatteryHub 任务栏显示正确的图标。所有改动即时生效并保存，没有需要惦记的「保存」按钮。

**版本 0.1.0** · Windows 10/11（x64）· BatteryHub v3.0 / v3.1+ · GPL-3.0

[English](README.md) | 简体中文

![SoundSwap 封面图 —— 耳机模式 ↔ 音箱模式，双击或快捷键切换](docs/screenshots/cover.jpg)

## 解决什么问题（用途与场景）

Windows 同一时刻只能有一个默认播放设备和一个默认录音设备。平时要切换它们，得打开 Windows 声音设置、翻到对应页面，再从一堆看不懂的设备名里挑。SoundSwap 把这件事变成任务栏上的一个动作，并把所有声音切换集中到一处：

**缘起：** 电脑上用的小工具越装越多（音频切换、电量监控、快捷启动……），任务栏和系统托盘也被越堆越满。后来发现常用的 BatteryHub 本身支持插件（Add-ons），于是把「快速切换音频设备」这个高频需求做成插件整合了进去 —— 声音切换出现在 BatteryHub 的任务栏图标、右键菜单、快捷键动作和插件页里，不再需要为了切音响/耳机额外常驻一个小软件。

| 场景 | SoundSwap 怎么帮你 |
|---|---|
| **桌面音响 ↔ 无线耳机** | 双击任务栏上的 SoundSwap 图标，或按快捷键 / 鼠标宏键，在两者之间轮换默认输出。 |
| **显示器/HDMI 音频、音响、解码器、耳机** | 精确勾选哪些输出参与轮换，不想用的（比如显示器喇叭）直接关掉开关排除。 |
| **开会 / 语音通话** | 给「切换麦克风」或「同时切换声音与麦克风」绑一个快捷键，入会前一键切到耳机麦。 |
| **Windows 设备名看不懂** | 用行尾铅笔把「扬声器 (High Definition Audio Device)」改名为「桌面音响」，原驱动名保留在副标题里。备注里的「耳机 / 音响 / 显示器」关键词也会参与自动分类。 |
| **任务栏图标类型不对** | 每行右侧的分类标签在「音响 / 耳机 / 显示器」之间循环切换，BatteryHub 小部件图标随之改变。 |
| **罗技 G502 等鼠标宏** | 每个动作都是 BatteryHub 的快捷键动作：切声音、切麦克风、同时切换、打开面板，都能绑定。 |
| **想看有没有新版本** | 页脚或右键菜单里的「检查更新」手动检查一次，只读取仓库里的 `version.txt`，绝不改动已安装文件。 |

## 界面截图

| 管理面板 — 浅色 | 管理面板 — 深色 |
|---|---|
| ![浅色](docs/screenshots/manager-light.png) | ![深色](docs/screenshots/manager-dark.png) |

悬停行会整行高亮，铅笔和分类标签有中文提示气泡：

![悬停提示](docs/screenshots/manager-hover.png)

检查更新不会打开整个管理面板，而是在任务栏旁弹出一个小卡片：

![更新卡片](docs/screenshots/update-card.png)

BatteryHub 里的 SoundSwap 插件页 —— 打开面板开关、声音/麦克风总开关、任务栏点击方式、切换作用范围、键盘快捷键（图中已把「切换声音设备（音响/耳机）」绑到 `Ctrl+Alt+F11`）以及小组件/悬停卡片/任务栏位置，全都集中在这一页：

<img src="docs/screenshots/addon-page.png" width="720" alt="BatteryHub 插件页中的 SoundSwap：打开面板开关、总开关、点击方式、快捷键与小部件设置">

## 功能特性

- **一键打开管理面板** —— 插件页开关、任务栏右键菜单，或把任务栏点击方式设为「打开设备管理面板」直接单击打开。
- **按需参与轮换** —— 每行开关决定哪些输出/输入参与轮换；整行都可以点击切换；至少保留一个设备开启；全部开启即「全部活动设备」模式。
- **输入与输出完全隔离** —— 两个分组、两套设置、两个「启用」总开关。只切音响的话可以把麦克风分组整个关掉。
- **设备备注（别名）** —— 给任意设备起中文名，原 Windows 名称自动变成副标题。
- **音响 / 耳机 / 显示器分类** —— 每个输出设备单独可选，自动识别不到时再按备注关键词和 Windows 设备形态兜底。
- **胶囊开关 + 浅色/深色主题** —— 自绘 HiDPI GDI 画布，无第三方 UI 框架；窗口高度随筛选标签和列表数量自适应。
- **原速双击响应** —— BatteryHub 对 300 ms 内的第二下点击有 `CLICK_REST` 冷却，SoundSwap 用自己的短时鼠标监听，因此快速双击也能稳定触发。四种点击方式：单击切换、双击切换（默认）、单击打开面板、关闭点击。
- **全局快捷键 / 动作** —— 切换声音设备、切换麦克风、同时切换声音与麦克风、打开音频设备管理面板。
- **开关 ↔ 面板状态严格绑定** —— 插件页第一行的「打开音频设备管理面板」开关：面板打开期间为 ON，关闭面板（完成 / X / Esc）自动回到 OFF；在插件页把它关掉也会直接关闭面板。
- **重装不丢配置** —— 配置保存在插件目录的 `settings.ini`，并额外镜像备份到 `%LOCALAPPDATA%\SoundSwap\settings.ini`。
- **手动检查更新** —— 通过 Windows 系统代理发一个很小的 WinHTTP 请求读取 `version.txt`，不会自动安装任何东西。
- **中英双语界面** —— 跟随 BatteryHub 的语言设置（简体中文 / English）。

## 环境要求

- Windows 10 或 Windows 11，x64。
- [BatteryHub](https://github.com/ferloom/Wireless-Device-Battery-Monitor) v3.0 或 v3.1+。

## 安装

### 通过仓库链接安装（推荐）

1. 打开 BatteryHub → **插件 / Add-ons** → **非官方 / Unofficial**。
2. 把 `https://github.com/SkyblueeeLabs/BatteryHub-SoundSwap` 粘贴到 **添加链接 / Add link**。
3. 在列表里点 SoundSwap 的 **安装 / Install**，接受提示。
4. 打开 **SoundSwap（音频切换）** 的开关。

BatteryHub 会记录已接受文件的指纹，并在启动时把链接插件与 GitHub 对比：仓库文件有变化会提醒你一次，不会偷偷更新。

### 从本地文件安装

1. 下载或克隆本仓库。
2. BatteryHub → **插件** → **非官方** → **从文件… / From a file...** → 选择目录里的 `addon.json`。
3. 接受提示并打开 **SoundSwap** 开关。

## 使用方法

### 打开管理面板

- 在 BatteryHub 的 SoundSwap 页面，拨动第一行开关 **打开音频设备管理面板 / Open audio device manager** 即可立即打开面板。开关与面板窗口一一对应：面板开着时保持 ON，关闭面板（「完成」、标题栏 X 或 Esc）后自动回到 OFF；面板开着时在插件页把它拨回 OFF 也会关掉面板。
- 或右键任务栏上的 SoundSwap 图标 → **配置音频设备... / Configure devices...**。
- 或把 **任务栏图标点击方式 / Taskbar click** 设置为 **打开设备管理面板 / Open device manager**：之后单击任务栏图标直接打开面板。
- 快捷键：在插件页的 **快捷键 / Shortcuts** 里给「打开音频设备管理面板」绑定一个按键。

### 面板里的操作

- 顶部 **全部 / 输出 / 输入** 分段筛选列表，窗口高度自动跟随。
- **点击行内开关或整行** 即可让该设备参与/退出轮换；分组标题显示「已选 2 / 3」或「全部 3 个」。最后一个开启的设备不允许关掉——空选择会被解释为「全部设备」，会和开关状态矛盾。
- **使用中** 徽标标记当前 Windows 默认设备。
- **铅笔按钮** 编辑备注（别名）：回车保存、Esc 取消、点别处也会保存；有备注的行铅笔显示为主题色。
- **音响 / 耳机 / 显示器 标签** 循环切换该输出设备的类型。
- 分组标题右侧的 **启用** 是该分组的总开关：关闭后整组变灰且不可编辑，已选设备会保留。
- **全部参与** 把两个分组恢复为「全部活动设备参与」。
- **v0.1.0 · 检查更新** 手动检查更新，结果显示为顶部一条细横幅（从任务栏菜单触发时显示为小卡片）。
- **完成**、标题栏 X 或 Esc 关闭面板。

### 任务栏点击方式

| 设置值 | 单击 SoundSwap 任务栏图标的行为 |
|---|---|
| 单击切换 / Single-click | 立即切换到下一个输出设备。 |
| 双击切换 / Double-click（默认） | 快速双击切换输出设备（原生监听，300 ms 以内也能响应）；单独单击无动作。 |
| 打开设备管理面板 / Open device manager | 单击直接打开管理面板。 |
| 关闭点击 / Disabled | 点击无动作；快捷键与右键菜单仍可用。 |

### 右键菜单

配置音频设备…、检查更新，随后是每个输出设备（当前设备带勾选）；启用麦克风切换后还会列出输入设备。

### 快捷键

在 BatteryHub 的 **插件 → SoundSwap → 快捷键** 中可以绑定：切换声音设备、切换麦克风设备、同时切换声音与麦克风、打开音频设备管理面板。

## 使用体验：多键鼠标的一键切换（以 G502 为例）

日常用起来是这样的：桌面上摆着音响和无线耳机，平时用任务栏图标双击就能在两者之间切换；如果你用的是一把带侧键的鼠标（比如罗技 G502），还可以把已经绑好的快捷键交给鼠标宏，**拇指按一下就换设备** —— 手不用离开鼠标，也不用去瞄任务栏图标。

设置一次即可：

1. **先给动作绑快捷键**：BatteryHub → 插件 → SoundSwap → 快捷键，给「切换声音设备（音响/耳机）」设一个不常用的组合键（例如 `Ctrl+Alt+F9`；同理可以再绑「同时切换声音与麦克风」或「打开音频设备管理面板」）。
2. **再让鼠标宏发这个组合键**：在罗技 G HUB（或你鼠标的驱动）里选中 G502 → 侧键 → 新建宏 → 录制刚才那组按键 → 保存（建议写入板载内存，换电脑也能用）。
3. **试一下**：在听音乐或开会时按一下侧键，默认输出立刻在音响和耳机之间切换；任务栏上的 SoundSwap 图标和悬浮提示也会同步显示当前设备。

几种手势随你组合：任务栏图标的单击/双击照旧可用，侧键宏只是给「不想移动鼠标、全屏游戏、远程会议」这些场景多一种更顺手的入口 —— 有人喜欢双击的直观，有人喜欢侧键的「一键切」，两者互不冲突。

## 设置项说明

| `settings.ini` 键名 | 含义 |
|---|---|
| `OpenManager` | 面板打开期间为 1，由插件写入；窗口关闭时自动清除。 |
| `EnableOutput` | 输出分组总开关（默认 1）。 |
| `EnableInput` | 输入分组总开关（默认 0）。 |
| `ClickMode` | 0 单击切换 · 1 双击切换（默认）· 2 单击打开面板 · 3 关闭点击。 |
| `SwitchRole` | 0 同时设置默认设备与通信设备（默认）· 1 仅设置默认设备。 |
| `OutputDevices` / `InputDevices` | 参与轮换的设备 ID，逗号分隔；缺省或为空表示全部活动设备。 |
| `Note.<id>` | 设备备注别名。 |
| `Kind.<id>` | `speaker` / `headphone` / `monitor` 类型覆盖；缺省为自动判断。 |

插件会把 `settings.ini` 写在自己的安装目录（`%LOCALAPPDATA%\BatteryHub\Addons\soundswap`），并在 `%LOCALAPPDATA%\SoundSwap\settings.ini` 留一份备份，因此卸载后重新安装（例如从文件更新）仍会保留设备选择、备注和快捷键。

## 实现说明

- 一个自包含的 `soundswap.exe`（约 370 KB，Rust，只依赖 `windows` crate），通过 stdin/stdout 使用 BatteryHub 的行式 JSON 协议。
- 管理面板是一块离屏 32 位 DIB 画布，用自写的抗锯齿 SDF 图形绘制并在 `WM_PAINT` 中整体贴屏：无闪烁、适配 HiDPI、浅/深两套配色、GDI ClearType 文字。
- 窗口状态只由 UI 线程通过 `GWLP_USERDATA` 独占持有，渲染与输入处理里没有 `RefCell` 或全局可变锁。
- 设备枚举使用 WASAPI/MMDevice；切换默认设备使用与 Windows 设置相同的 `IPolicyConfig` COM 接口，可选是否同时设置通信设备。
- 双击检测在每次 BatteryHub `click` 后用短时 `GetAsyncKeyState` 监听（≤ 650 ms，无全局钩子、空闲零占用）。

## 构建与测试

需要 Rust（stable，edition 2024；开发使用 1.101）与 Windows 上的 MSVC 工具链。

```powershell
cargo test
cargo build --release
Copy-Item target\release\soundswap.exe soundswap.exe -Force
.\soundswap.exe --check                 # 列出设备并设置当前默认设备（IPolicyConfig 自检）
.\soundswap.exe --check-update          # 手动版本检查，打印本地/远程结果
.\soundswap.exe --config                # 不依赖 BatteryHub 直接打开管理面板
.\soundswap.exe --render-preview out.bmp [--dark] [--hover note|kind|toggle|tab] [--banner]
.\soundswap.exe --render-update-preview out.bmp [--dark]
```

仓库结构：

```
addon.json, lang/zh-CN.txt, icons/   BatteryHub 清单、中文翻译、任务栏分组图标
soundswap.exe                        预编译发布二进制（BatteryHub 复制并运行的就是它）
src/main.rs                          BatteryHub 协议、配置、更新检查、点击处理
src/apple_ui.rs                      管理面板窗口、更新卡片、自绘 GDI 渲染
src/logic.rs                         配置模型、轮换逻辑、点击闸门、清单一致性测试
src/audio.rs, src/policy_config.rs   设备枚举与 IPolicyConfig 切换
src/double_click.rs                  原生快速双击监听
src/updater.rs                       手动 WinHTTP 版本检查
docs/screenshots/                    README 使用的界面截图
```

## 当前状态与路线

- **v0.1.0** 是第一个公开基线版本：重做管理界面、插件页开关与面板状态绑定、修复首次点关闭失效、精简入口。更早的内部原型不再发布。
- SoundSwap 目前是**非官方插件**：以独立进程运行，使用 BatteryHub 公开的插件协议，尚未经过 BatteryHub 作者审核。
- 下一步：把 SoundSwap 移植为 BatteryHub 官方插件使用的进程内 DLL 格式并提交上游 PR，目标是让用户能在「插件 → 官方」里像 Components、Music、Microphone、Ping 一样直接安装；无论是否合并，本仓库的独立插件都会继续可用。

## 许可证

[GPL-3.0](LICENSE)。SoundSwap 与 BatteryHub 及其作者没有隶属或背书关系；提及 “BatteryHub” 仅用于说明兼容对象。图标为 Windows 运行时渲染的 Segoe Fluent Icons 字体字形。
