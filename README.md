# SoundSwap

**An unofficial add-on (plugin) for [BatteryHub](https://github.com/ferloom/Wireless-Device-Battery-Monitor) — the open-source Windows taskbar battery and device monitor.** SoundSwap switches your Windows playback and recording devices from the taskbar.

- **Host project — BatteryHub:** https://github.com/ferloom/Wireless-Device-Battery-Monitor
- **This add-on — SoundSwap:** https://github.com/SkyblueeeLabs/BatteryHub-SoundSwap

A double-click (or hotkey) rotates the default output between the devices you choose; with a calm, macOS-inspired manager you can pick which devices take part, give them human names, and classify them as speakers, headphones or a monitor so BatteryHub draws the right icon. Changes apply live — there is no Save button to forget.

**Version 0.1.0** · Windows 10/11 (x64) · BatteryHub v3.0 / v3.1+ · GPL-3.0

English | [简体中文](README.zh-CN.md)

![SoundSwap cover — headphone mode ↔ speaker mode, double-click or hotkey](docs/screenshots/cover.jpg)

## Why SoundSwap — what it is for

Windows lets only one playback device and one recording device be the default at a time, and switching them means opening Sound settings, scrolling to the right page and picking the device by its often cryptic name. SoundSwap turns that into one gesture from the taskbar and keeps all audio switching in one place:

**Where it comes from:** a PC tends to collect a pile of small utilities — audio switchers, battery monitors, quick launchers — until the taskbar and system tray are crowded with them. BatteryHub already supports add-ons, so instead of running yet another always-on audio switcher, this frequent job was built as a BatteryHub add-on: switching lives in BatteryHub's taskbar widget, right-click menu, shortcut actions and Add-ons page, with no extra background app to babysit.

| Scenario | How SoundSwap helps |
|---|---|
| **Desk speakers ↔ wireless headset** | Double-click the SoundSwap taskbar icon, or press a hotkey / mouse macro button, to rotate between the two. |
| **Monitor / HDMI audio, speakers, DAC, headset** | Pick exactly which outputs take part in rotation — leave out the one you never use. |
| **Meetings and calls** | Bind a hotkey to switch the microphone (or playback *and* recording together) to the headset before joining. |
| **Confusing Windows names** | Rename `扬声器 (High Definition Audio Device)` to `桌面音响` with the pencil button; the real driver name stays as the subtitle. Notes also help auto-classification ("耳机", "音响", "显示器" keywords). |
| **Wrong icon on the taskbar** | Classify each output as Speaker (`音响`), Headphone (`耳机`) or Monitor (`显示器`) with the chip in each row; the BatteryHub widget follows. |
| **G502 and other macro mice** | Every switch action is a BatteryHub shortcut action: switch playback, switch recording, switch both, or open the panel. |
| **Want to know whether an update exists** | The footer / right-click menu has a manual **Check for updates** — it only reads `version.txt` and never modifies installed files behind your back. |

## Screenshots

| Manager — Light | Manager — Dark |
|---|---|
| ![Light](docs/screenshots/manager-light.png) | ![Dark](docs/screenshots/manager-dark.png) |

Hovering a row highlights it; the pencil and the type chip explain themselves with a small tooltip:

![Hover tooltip](docs/screenshots/manager-hover.png)

Update check stays in a small focused card instead of opening the whole manager:

![Update card](docs/screenshots/update-card.png)

The add-on page inside BatteryHub — the manager switch, output/input master switches, taskbar click mode, audio role, shortcut actions (here playback switching is bound to `Ctrl+Alt+F11`) and widget options all live on one page:

<img src="docs/screenshots/addon-page.png" width="720" alt="SoundSwap add-on page in BatteryHub: manager switch, master switches, click mode, shortcuts and widget options">

## Features

- **One-click device manager** — open it from the add-on page switch, the taskbar right-click menu, or set a taskbar click to open it directly.
- **Selective rotation** — per-device switches choose which outputs / microphones are cycled; click anywhere on a row to toggle it; at least one device stays on. All switches on means "all active devices".
- **Output and input, fully isolated** — separate sections, separate settings, separate master switches. Turn the microphone section off if you only switch speakers.
- **Human names (备注)** — alias any device; the original Windows name is kept as the subtitle.
- **Speaker / headphone / monitor classification** — per output device, with automatic detection from the Windows form factor and note keywords as fallback.
- **Apple-style switches, light & dark themes** — custom-drawn HiDPI GDI canvas, no external UI toolkit; the window adapts its height to the visible list and filter tab.
- **Native-speed double-click** — BatteryHub drops the second click of a fast double-click (`CLICK_REST` 300 ms), so SoundSwap watches the mouse button itself and still reacts to fast double-clicks. Four click modes: single-click switch, double-click switch (default), click opens the manager, clicks disabled.
- **Global hotkeys / actions** — switch playback, switch recording, switch both, open the manager.
- **One-to-one state binding** — the "Open audio device manager" switch on the add-on page stays ON while the panel is open and returns to OFF when you close it (Done, X or Esc); turning it off there closes the panel.
- **Settings that survive reinstalls** — kept in the add-on's `settings.ini` and mirrored to `%LOCALAPPDATA%\SoundSwap\settings.ini`.
- **Manual update check** — tiny WinHTTP GET of `version.txt` through the Windows system proxy; never installs anything.
- **Bilingual UI** — follows BatteryHub's language (简体中文 / English).

## Requirements

- Windows 10 or Windows 11, x64.
- [BatteryHub](https://github.com/ferloom/Wireless-Device-Battery-Monitor) v3.0 or v3.1+.

## Install

### From the repository link (recommended)

1. Open BatteryHub → **Add-ons (插件)** → **Unofficial (非官方)**.
2. Paste `https://github.com/SkyblueeeLabs/BatteryHub-SoundSwap` into **Add link (添加链接)**.
3. Click **Install (安装)** on the SoundSwap entry and accept the warning.
4. Switch **SoundSwap (音频切换)** on.

BatteryHub keeps a fingerprint of the accepted files and compares a linked add-on with GitHub at start-up — if the repository changes, it tells you once instead of updating silently.

### From a file

1. Download or clone this repository.
2. BatteryHub → **Add-ons** → **Unofficial** → **From a file... (从文件...)** → pick `addon.json` from the folder.
3. Accept the warning and switch **SoundSwap** on.

## How to use

### Opening the manager

- On the SoundSwap page in BatteryHub, flip **打开音频设备管理面板 / Open audio device manager** (the first switch). The panel opens at once. The switch mirrors the panel window: it stays ON while the panel is open and flips back to OFF when you close the panel (Done, the X button, or Esc). Flipping it OFF on the page while the panel is open closes the panel too.
- Or right-click the SoundSwap taskbar icon → **配置音频设备... / Configure devices...**.
- Or set **任务栏图标点击方式 / Taskbar click** to **打开设备管理面板 / Open device manager**: a single click on the taskbar icon then opens the panel directly.
- Hotkey: bind **Configure audio devices** in the add-on's **Shortcuts (快捷键)** section.

### Inside the manager

- **全部 / 输出 / 输入** (All / Output / Input) at the top filters the list; the window resizes to fit.
- **Row switch or click the row** includes/excludes the device from rotation. The section header shows `已选 2 / 3` or `全部 3 个`. Turning off the last remaining device is refused — an empty selection would mean "all devices" and contradict the switches.
- **使用中 / In use** badge marks the current Windows default device.
- **Pencil button** edits the note (alias); Enter saves, Esc cancels, clicking elsewhere saves too. Rows with a note show an accent-coloured pencil.
- **音响 / 耳机 / 显示器 chip** cycles the output device's type.
- **启用 / Enable** in a section header is the master switch for that direction. A disabled section is dimmed and cannot be edited; its selection is kept.
- **全部参与 / Select all** resets both sections to "all active devices participate".
- **v0.1.0 · 检查更新** runs the manual update check; the result appears as a slim inline banner (and a small update card when triggered from the taskbar menu).
- **完成 / Done**, X or Esc closes the panel.

### Taskbar click modes

| Taskbar click setting | Behaviour on the SoundSwap taskbar icon |
|---|---|
| 单击切换 / Single-click | One click switches the output device immediately. |
| 双击切换 / Double-click **(default)** | Fast double-click switches the output device (native watcher, works even below 300 ms). A lone single click does nothing. |
| 打开设备管理面板 / Open device manager | One click opens the manager. |
| 关闭点击 / Disabled | Clicks do nothing; hotkeys and the right-click menu still work. |

### Right-click menu

Configure devices…, Check for updates, then every output device (with the current one checked) and, when recording switching is enabled, every input device.

### Shortcuts

In BatteryHub's **Add-ons → SoundSwap → Shortcuts**, bind any of: Switch playback device, Switch recording device, Switch playback and recording, Configure audio devices.

## The experience — one-thumb switching with a multi-button mouse (G502 and friends)

In daily use, SoundSwap sits on the taskbar: a quick double-click flips between the desk speakers and the headset. If your mouse has thumb buttons — a Logitech G502, for example — you can put a SoundSwap shortcut on one of them and switch devices with **one press of your thumb**, without moving the mouse or aiming at the taskbar icon.

Set it up once:

1. **Bind the action to a hotkey**: BatteryHub → Add-ons → SoundSwap → Shortcuts, set **Switch playback device** to a rarely used combination (e.g. `Ctrl+Alt+F9`; bind **Switch playback and recording** or **Configure audio devices** to other keys the same way).
2. **Make the mouse macro send that combo**: in Logitech G HUB (or your mouse's driver) select the G502 → a thumb button → create a new macro → record the key combination → save (storing it in onboard memory keeps it on any PC).
3. **Try it**: press the thumb button during music or a meeting and the default output flips at once; the SoundSwap taskbar icon and hover card follow along.

The gestures are yours to mix: single/double-click on the taskbar icon keep working, and the mouse macro simply adds a smoother entry for full-screen games, remote meetings or whenever you would rather not move the mouse — some prefer the direct double-click, others the one-button thumb switch, and the two never conflict.

## Settings reference

| Key in `settings.ini` | Meaning |
|---|---|
| `OpenManager` | 1 while the manager window is open; written by the add-on and cleared when the window closes. |
| `EnableOutput` | Master switch for the playback section (default 1). |
| `EnableInput` | Master switch for the recording section (default 0). |
| `ClickMode` | 0 single-click switch · 1 double-click switch (default) · 2 open manager on click · 3 disabled. |
| `SwitchRole` | 0 set Default + Communications (default) · 1 set Default only. |
| `OutputDevices` / `InputDevices` | Comma-separated device IDs taking part in rotation. Absent or empty = every active device. |
| `Note.<id>` | Your alias for a device. |
| `Kind.<id>` | `speaker` / `headphone` / `monitor` type override; absent = automatic. |

The add-on writes `settings.ini` in its installed folder (`%LOCALAPPDATA%\BatteryHub\Addons\soundswap`) and keeps a backup in `%LOCALAPPDATA%\SoundSwap\settings.ini` so uninstalling and installing again (for example to update from a file) keeps your devices, notes and shortcuts.

## How it is built

- One self-contained `soundswap.exe` (~370 KB, Rust, only the `windows` crate) speaking BatteryHub's line-based JSON protocol over stdin/stdout.
- The manager is a single offscreen 32-bit DIB rendered with hand-written anti-aliased SDF shapes and blitted atomically in `WM_PAINT` — no flicker, HiDPI-aware, Light/Dark palettes, GDI ClearType text.
- Window state is owned exclusively by the UI thread (`GWLP_USERDATA`); no `RefCell` or global mutable locks in rendering or input handling.
- Device enumeration uses WASAPI/MMDevice; switching uses the `IPolicyConfig` COM interface the same way Windows' own Settings app does. Setting both Default and Communications roles is optional.
- Double-click detection is a short-lived `GetAsyncKeyState` watcher armed per BatteryHub `click` (≤ 650 ms, no hooks, no idle CPU).

## Build and test

Requires Rust (stable, edition 2024; developed with 1.101) and the MSVC toolchain on Windows.

```powershell
cargo test
cargo build --release
Copy-Item target\release\soundswap.exe soundswap.exe -Force
.\soundswap.exe --check                 # list devices, set the current defaults (IPolicyConfig self-test)
.\soundswap.exe --check-update          # manual version check, prints local/remote result
.\soundswap.exe --config                # open the manager standalone (no BatteryHub needed)
.\soundswap.exe --render-preview out.bmp [--dark] [--hover note|kind|toggle|tab] [--banner]
.\soundswap.exe --render-update-preview out.bmp [--dark]
```

Repository layout:

```
addon.json, lang/zh-CN.txt, icons/   BatteryHub manifest, translations, widget group icons
soundswap.exe                        prebuilt release binary (the file BatteryHub copies)
src/main.rs                          BatteryHub protocol, settings, update check, click handling
src/apple_ui.rs                      manager window, update card, custom GDI renderer
src/logic.rs                         settings model, cycling, click gate, manifest tests
src/audio.rs, src/policy_config.rs   device enumeration and IPolicyConfig switching
src/double_click.rs                  native fast double-click watcher
src/updater.rs                       manual WinHTTP version check
docs/screenshots/                    images used in this README
```

## Status and roadmap

- **v0.1.0** is the first public baseline: rewritten manager UI, state-bound add-on page switch, first-click close fix, and cleaned-up entry points. Earlier internal prototypes are not published.
- SoundSwap is an **unofficial** add-on: it runs as its own process and speaks BatteryHub's documented add-on protocol; it has not been reviewed by BatteryHub's author.
- Next step: port SoundSwap into BatteryHub's official in-process DLL add-on format and submit it upstream so it can be installed from **Add-ons → Official** like Components, Music, Microphone and Ping. The standalone add-on stays available here regardless.

## License

[GPL-3.0](LICENSE). SoundSwap is not affiliated with or endorsed by BatteryHub or its author; "BatteryHub" is used only to describe compatibility. Icons are glyphs of the Segoe Fluent Icons font rendered at runtime by Windows.
