# 测试与验收

## 已执行

2026-12-14，Windows，Node 26.13.1。使用上游 8fce3f1 的 db.rs 与 stats.rs 原文，运行下列命令。两次迁移成功，空库 0、区间裁剪 110 秒、7 次按键及 3 次左击、排除后清零，共 6 项断言通过。仅验证 SQL，不覆盖 Rust 绑定或 GUI。

```sh
node macos/sql-smoke.cjs
```

## 待执行 · Apple Silicon

安装 Xcode Command Line Tools 和稳定版 Rust，在仓库根目录运行。工作流 .github/workflows/macos.yml 针对开发分支推送，需 fork 已启用 Actions。自动化仅覆盖无窗口阶段。

```sh
set -eu
test "$(uname -m)" = arm64
sw_vers
rustc -Vv
cargo test --locked -p echo-core
cd macos
cargo test
cargo build --locked
file target/debug/echo-macos
target/debug/echo-macos --smoke
export ECHO_DATA_DIR="$(mktemp -d)/Echo Preview"
target/debug/echo-macos
test -f "$ECHO_DATA_DIR/echo.db"
```

1. 要求 Mach-O arm64、测试全绿、打印 Echo SQLite OK。保留 macos/Cargo.lock、提交号和完整日志。
2. 首启检查系统标题栏、波波、中文与三项零值，无输入监控或辅助功能弹窗。切换缩放、拖动及关闭后确认进程退出。再开同目录确认无异常。
3. 使用隔离目录，禁止指向生产数据库。测试不可写目录应报错退出，不回退到其他目录。离线启动应可用，检查应用进程无外连。
4. M5 记录系统版本、截图、冷启动耗时、空闲 10 分钟 CPU 与内存，和后续同配置版本比较。没有测量前不声称满足资源目标。

记录格式为日期、提交、设备、OS、步骤、预期、实际、证据链接、结论。任一项未执行保持待验收。
