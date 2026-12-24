# R30-ad 第 1 轮：R30.68（慢存盘的日志）

reviewer（codex，gpt-6.3-astra）：打回，2 处新增。只读，未跑 cargo；本机以探针核过 FILETIME 换算。

- `crates/ely-lok/src/worker/stages.rs`：存盘时计数读取失败，警告说成启动计数；Windows 上只有 CPU 时间读不到时，已读到的缺页与读取量也一并丢掉。
- `tasks/TASKS.md` 的 R30.68：Windows 的读取量含管道，不能叫读盘；CPU 时间是各线程合计，不能单凭它断定存盘线程在算还是在等。
