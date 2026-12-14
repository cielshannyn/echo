# Echo for macOS

面向 Apple Silicon，首选 M5 MacBook Air 验收。上游 [Mystic-Stars/echo](https://github.com/Mystic-Stars/echo) 0.1.1，基线 8fce3f16bf29651e2c8abe91fc60e6ae93a2e9d3。继承 GPL-3.0-only。William 负责产品取舍、设计审查和真机验收，开发侧负责实现、回归和记录。

当前为源码预览，尚无 macOS 编译证据。设计目标为本地、无遥测、按需打开界面。禁止持久化输入内容、按键序列、剪贴板与窗口标题。首阶段无采集，空库显示零。后续采集必须可暂停、排除和删除，拒权时保留统计浏览。

[架构](ARCHITECTURE.md) · [依赖审查](macos/WINDOWS-AUDIT.md) · [路线](ROADMAP.md) · [任务](TASKS.md) · [变更](CHANGELOG.md) · [验收](TESTING.md)

## 同步

保持 main 与上游同步。开发分支从固定基线演进，每次在临时分支合并 upstream/main，审查 schema、Slint 接口和依赖变化，分别运行 Windows 原 CI 和 ARM64 验收后再合回。禁止用覆盖式同步替换开发分支。发布前保留 LICENSE、原作者与第三方声明，复核插画及字体授权，随二进制提供对应源码。
