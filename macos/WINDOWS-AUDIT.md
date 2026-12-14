# Windows 移植清单

基线 [Mystic-Stars/echo@8fce3f1](https://github.com/Mystic-Stars/echo/tree/8fce3f16bf29651e2c8abe91fc60e6ae93a2e9d3)。按三个 crate 入口、mod 声明、path 属性和构建脚本追踪 119 个 Rust 文件，27 个直接命中 Windows 引用。下表列首次命中与命中行数，后附间接依赖。范围不含对 spikes、tools、安装器脚本及第三方依赖内部的穷举。新增模块、动态链接及纯字符串依赖需要复查。

| 文件 | 首行 | 行数 |
|---|---:|---:|
| [daemon/src/app.rs](../crates/echo-daemon/src/app.rs#L11) | 11 | 6 |
| [daemon/src/appinfo.rs](../crates/echo-daemon/src/appinfo.rs#L6) | 6 | 7 |
| [daemon/src/client.rs](../crates/echo-daemon/src/client.rs#L8) | 8 | 5 |
| [daemon/src/dnd.rs](../crates/echo-daemon/src/dnd.rs#L12) | 12 | 1 |
| [daemon/src/events.rs](../crates/echo-daemon/src/events.rs#L8) | 8 | 9 |
| [daemon/src/foreground.rs](../crates/echo-daemon/src/foreground.rs#L7) | 7 | 5 |
| [daemon/src/idle.rs](../crates/echo-daemon/src/idle.rs#L5) | 5 | 11 |
| [daemon/src/input.rs](../crates/echo-daemon/src/input.rs#L6) | 6 | 6 |
| [daemon/src/main.rs](../crates/echo-daemon/src/main.rs#L36) | 36 | 8 |
| [daemon/src/pipe.rs](../crates/echo-daemon/src/pipe.rs#L7) | 7 | 6 |
| [daemon/src/rituals.rs](../crates/echo-daemon/src/rituals.rs#L17) | 17 | 1 |
| [daemon/src/toast.rs](../crates/echo-daemon/src/toast.rs#L13) | 13 | 5 |
| [daemon/src/tray.rs](../crates/echo-daemon/src/tray.rs#L5) | 5 | 4 |
| [daemon/src/tz.rs](../crates/echo-daemon/src/tz.rs#L7) | 7 | 2 |
| [daemon/src/win.rs](../crates/echo-daemon/src/win.rs#L4) | 4 | 2 |
| [ui/src/card/mod.rs](../crates/echo-ui/src/card/mod.rs#L20) | 20 | 3 |
| [ui/src/card/win.rs](../crates/echo-ui/src/card/win.rs#L17) | 17 | 9 |
| [ui/src/ipc_client.rs](../crates/echo-ui/src/ipc_client.rs#L13) | 13 | 7 |
| [ui/src/pages/home.rs](../crates/echo-ui/src/pages/home.rs#L20) | 20 | 1 |
| [ui/src/pages/report/export.rs](../crates/echo-ui/src/pages/report/export.rs#L6) | 6 | 6 |
| [ui/src/pages/settings.rs](../crates/echo-ui/src/pages/settings.rs#L563) | 563 | 4 |
| [ui/src/placement.rs](../crates/echo-ui/src/placement.rs#L7) | 7 | 4 |
| [ui/src/protocol.rs](../crates/echo-ui/src/protocol.rs#L16) | 16 | 3 |
| [ui/src/single_instance.rs](../crates/echo-ui/src/single_instance.rs#L5) | 5 | 3 |
| [ui/src/theme.rs](../crates/echo-ui/src/theme.rs#L7) | 7 | 2 |
| [ui/src/update/http.rs](../crates/echo-ui/src/update/http.rs#L10) | 10 | 1 |
| [ui/src/window.rs](../crates/echo-ui/src/window.rs#L20) | 20 | 10 |

## 平台边界与验收

下列替换均为设计，除标明有原型者外尚未实现。

| 优先级 / 上游位置 | Windows 依赖 | macOS 方案与验收 |
|---|---|---|
| P0 工作区、daemon 与 ui 清单 | windows-sys、windows、embed-resource、rc.exe、manifest、ICO、windows_subsystem | 独立工作区原型仅依赖 core 与 Slint。ARM64 构建不调用 Windows SDK，后续将旧依赖移入 cfg(windows) |
| P0 core/paths、log、config | LOCALAPPDATA、管道/互斥体后缀 | 原型使用 Application Support/Echo，保留 ECHO_DATA_DIR。测试含空格路径、不可写目录、并行实例隔离 |
| P0 ui/window、placement、theme、fonts、home | HWND、DWM、DPI、可见性、注册表、字体与启动 exe | 原型用 winit 标准窗口、苹方。后续 NSAppearance、屏幕可见区、缩放与唤醒重绘。验证多屏拔插、浅深主题 |
| P1 daemon/main、app、win、events | 隐藏窗口、消息泵、WTS、电源广播 | 主线程 AppKit 通知，工作线程串行落库。睡眠和会话离开截断，状态不明停止计时。验证锁屏、快速切换用户、合盖 |
| P1 foreground、appinfo、core/model、db、config | HWND、进程路径、AppX、文件描述、GDI 图标、NOCASE | NSWorkspace 激活通知与前台快照，使用 bundle ID 加命名空间，缺失先跳过。图标按需缓存。测试同名不同 ID、排除项和无 ID |
| P1 idle、dnd、tz、daytime | WinRT Media_Control、全屏判断、输入空闲、Windows 时区 | 以系统空闲时长与显式暂停为先，媒体例外延后。按时间戳转换本地时区，测夏令时与跨日。勿扰不可判断时不主动弹窗 |
| P1 pipe、client、ipc_client、single_instance、core/ipc | 命名管道、Mutex、事件等待 | 用户私有目录 Unix socket 与文件锁，限制消息长度并校验对端。复用消息类型。测崩溃重连、重复启动和越权拒绝 |
| P2 input、keys、counts、stats/keyboard、pages/keyboard | Raw Input、VK、Win 键、滚轮与 DPI 换算 | 另行授权后只累计计数，先做总量。Apple 键位另建映射版本，禁止把原始 keycode 当 VK。测拒权、撤权、自动重复、触控板。里程未校准前不显示 |
| P2 tray、toast、rituals、card、protocol、ipc/uri | 托盘、WinRT Toast、AUMID、卡片窗口、注册表 URI | NSStatusItem、UserNotifications、原生面板及应用 URL 声明。测通知拒权、暂停、退出与深链参数校验 |
| P2 settings、app_picker、report/export、home | Shell、COM 文件选择器、exe 子进程、开机启动 | NSSavePanel、NSOpenPanel、SMAppService；复用报告渲染。测试取消导出、中文路径、自启撤销 |
| P3 update/http、core/update、installer、CI | WinHTTP、Setup.exe、Windows 发布工作流 | 原型无更新请求。后续签名公证 .app，独立产物与校验，禁止运行 Windows 安装包 |

## 清单声明的 Windows features

"Win32_Foundation"、"Win32_Globalization"、"Win32_Graphics_Dwm"、"Win32_Graphics_Gdi"、"Win32_Networking_WinHttp"、"Win32_Security"、"Win32_Storage_FileSystem"、"Win32_System_Com"、"Win32_System_Console"、"Win32_System_Diagnostics_Debug"、"Win32_System_IO"、"Win32_System_LibraryLoader"、"Win32_System_Memory"、"Win32_System_Pipes"、"Win32_System_Power"、"Win32_System_ProcessStatus"、"Win32_System_RemoteDesktop"、"Win32_System_Registry"、"Win32_System_Shutdown"、"Win32_System_StationsAndDesktops"、"Win32_System_SystemInformation"、"Win32_System_SystemServices"、"Win32_System_Threading"、"Win32_System_Time"、"Win32_System_WindowsProgramming"、"Win32_UI_Accessibility"、"Win32_UI_HiDpi"、"Win32_UI_Input"、"Win32_UI_Input_KeyboardAndMouse"、"Win32_UI_Shell"、"Win32_UI_Shell_PropertiesSystem"、"Win32_UI_WindowsAndMessaging"、"Data_Xml_Dom"、"Foundation"、"UI_Notifications"、"Win32_Storage_Packaging_Appx"、"Win32_System_WinRT"、"Media_Control"

## 复查

在仓库根目录运行以下命令，新增命中须补入表中。注释、测试夹具与真实调用分开判断。

```sh
git grep -nE 'windows_sys|windows::|std::os::windows' -- 'crates/**/*.rs'
git grep -niE 'LOCALAPPDATA|\.exe|Win32|VK_|windows_subsystem|embed-resource|Microsoft YaHei|HWND' -- crates Cargo.toml .github installer
```

<details><summary>本次读取文件索引</summary>

- crates/echo-core/src/achievements/celebrate.rs
- crates/echo-core/src/achievements/eval.rs
- crates/echo-core/src/achievements/mod.rs
- crates/echo-core/src/achievements/tests.rs
- crates/echo-core/src/config.rs
- crates/echo-core/src/convert/lines.rs
- crates/echo-core/src/convert/mod.rs
- crates/echo-core/src/convert/tests.rs
- crates/echo-core/src/daytime.rs
- crates/echo-core/src/db.rs
- crates/echo-core/src/export.rs
- crates/echo-core/src/export/tests.rs
- crates/echo-core/src/festival.rs
- crates/echo-core/src/ipc.rs
- crates/echo-core/src/ipc/uri.rs
- crates/echo-core/src/lib.rs
- crates/echo-core/src/log.rs
- crates/echo-core/src/model.rs
- crates/echo-core/src/notifications.rs
- crates/echo-core/src/paths.rs
- crates/echo-core/src/reminder/card.rs
- crates/echo-core/src/reminder/copy.rs
- crates/echo-core/src/reminder/mod.rs
- crates/echo-core/src/reminder/ritual.rs
- crates/echo-core/src/reminder/snooze.rs
- crates/echo-core/src/reminder/tests.rs
- crates/echo-core/src/reminder/usage.rs
- crates/echo-core/src/report/extras.rs
- crates/echo-core/src/report/mod.rs
- crates/echo-core/src/report/tests.rs
- crates/echo-core/src/stats.rs
- crates/echo-core/src/stats/app_detail.rs
- crates/echo-core/src/stats/ext_tests.rs
- crates/echo-core/src/stats/keyboard.rs
- crates/echo-core/src/stats/period.rs
- crates/echo-core/src/stats/together.rs
- crates/echo-core/src/testutil.rs
- crates/echo-core/src/update.rs
- crates/echo-daemon/build.rs
- crates/echo-daemon/src/app.rs
- crates/echo-daemon/src/appinfo.rs
- crates/echo-daemon/src/client.rs
- crates/echo-daemon/src/counts.rs
- crates/echo-daemon/src/dnd.rs
- crates/echo-daemon/src/events.rs
- crates/echo-daemon/src/foreground.rs
- crates/echo-daemon/src/idle.rs
- crates/echo-daemon/src/input.rs
- crates/echo-daemon/src/keys.rs
- crates/echo-daemon/src/main.rs
- crates/echo-daemon/src/pipe.rs
- crates/echo-daemon/src/png.rs
- crates/echo-daemon/src/recorder.rs
- crates/echo-daemon/src/recorder_tests.rs
- crates/echo-daemon/src/rituals.rs
- crates/echo-daemon/src/scheduler.rs
- crates/echo-daemon/src/toast.rs
- crates/echo-daemon/src/tray.rs
- crates/echo-daemon/src/tz.rs
- crates/echo-daemon/src/win.rs
- crates/echo-ui/build.rs
- crates/echo-ui/src/app.rs
- crates/echo-ui/src/card/content.rs
- crates/echo-ui/src/card/mod.rs
- crates/echo-ui/src/card/win.rs
- crates/echo-ui/src/clock.rs
- crates/echo-ui/src/fonts.rs
- crates/echo-ui/src/ipc_client.rs
- crates/echo-ui/src/main.rs
- crates/echo-ui/src/pages/achievement.rs
- crates/echo-ui/src/pages/achievement/festival.rs
- crates/echo-ui/src/pages/achievement/view.rs
- crates/echo-ui/src/pages/achievement/view_tests.rs
- crates/echo-ui/src/pages/app_picker.rs
- crates/echo-ui/src/pages/home.rs
- crates/echo-ui/src/pages/home/data.rs
- crates/echo-ui/src/pages/home/png.rs
- crates/echo-ui/src/pages/home/view.rs
- crates/echo-ui/src/pages/home/view_tests.rs
- crates/echo-ui/src/pages/keyboard.rs
- crates/echo-ui/src/pages/keyboard/data.rs
- crates/echo-ui/src/pages/keyboard/layout.rs
- crates/echo-ui/src/pages/keyboard/view.rs
- crates/echo-ui/src/pages/keyboard/view_tests.rs
- crates/echo-ui/src/pages/mod.rs
- crates/echo-ui/src/pages/notifications.rs
- crates/echo-ui/src/pages/notifications/fill.rs
- crates/echo-ui/src/pages/notifications/view.rs
- crates/echo-ui/src/pages/report.rs
- crates/echo-ui/src/pages/report/cards.rs
- crates/echo-ui/src/pages/report/data.rs
- crates/echo-ui/src/pages/report/export.rs
- crates/echo-ui/src/pages/report/long.rs
- crates/echo-ui/src/pages/report/long_tests.rs
- crates/echo-ui/src/pages/report/period.rs
- crates/echo-ui/src/pages/report/png_out.rs
- crates/echo-ui/src/pages/report/render.rs
- crates/echo-ui/src/pages/report/view.rs
- crates/echo-ui/src/pages/report/view_charts.rs
- crates/echo-ui/src/pages/report/view_tests.rs
- crates/echo-ui/src/pages/screen.rs
- crates/echo-ui/src/pages/screen/charts.rs
- crates/echo-ui/src/pages/screen/convert.rs
- crates/echo-ui/src/pages/screen/data.rs
- crates/echo-ui/src/pages/screen/detail.rs
- crates/echo-ui/src/pages/screen/period.rs
- crates/echo-ui/src/pages/screen/view.rs
- crates/echo-ui/src/pages/settings.rs
- crates/echo-ui/src/pages/timeline.rs
- crates/echo-ui/src/placement.rs
- crates/echo-ui/src/protocol.rs
- crates/echo-ui/src/single_instance.rs
- crates/echo-ui/src/snapshot.rs
- crates/echo-ui/src/theme.rs
- crates/echo-ui/src/ui_state.rs
- crates/echo-ui/src/update/http.rs
- crates/echo-ui/src/update/mod.rs
- crates/echo-ui/src/update/page.rs
- crates/echo-ui/src/window.rs
</details>
