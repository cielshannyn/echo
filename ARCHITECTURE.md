# 架构与决策

## 首个切片

macos/Cargo.toml 自成工作区，通过路径直接依赖 echo-core，构建时导入上游 theme.slint 和 home-cards.slint，嵌入其引用的波波等资源。保留系统标题栏，winit 软件渲染，关闭持续眨眼动画。独立工作区避免 Windows 构建脚本进入目标依赖图，代价是需要单独维护 Cargo.lock。首轮解析后应提交经验证的锁文件。

应用读取 ECHO_DATA_DIR 或 ~/Library/Application Support/Echo。缺库用 Db::open 初始化，已有库用 Db::open_readonly，不自动升级旧库。启动时取一次过去 86400 秒快照，focus 按交集计秒，输入按分钟桶起点计入，展示整分钟。尚无刷新和后台服务。原型不启动上游 Windows 界面、更新器或 daemon。

## 下一步

拆出平台事件源，接口只交付激活应用 ID、时刻、会话状态和聚合增量。AppKit 回调留在主线程，队列交给单写者，按上游 FlushBatch 提交。先抽离 recorder、scheduler 与 counts 对平台类型的依赖，保留统计、提醒、报告算法。睡眠、锁定、暂停或排除时关闭区间，恢复时重新取样，丢弃失效时间段。禁止将事件流、输入字符或按键顺序写入队列日志。

UI 后续只读数据库，通过私有 IPC 请求内存增量，沿用 core 的查询与配置。数据库升级由单写者执行，先备份再迁移。新平台键位和身份规则须版本化，旧数据不就地改写。逐项映射见 [清单](macos/WINDOWS-AUDIT.md)。
