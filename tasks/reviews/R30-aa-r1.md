# R30-aa 第 1 轮：R30.65（找空盘符的测试）

reviewer（codex，gpt-6.3-astra）：打回，1 处新增。只读，未跑 cargo；本机只读调用核过位图。

- `crates/ely-files/src/save/tests/volume.rs`：`GetLogicalDrives` 失败时返回 0，未与有效位图区分，会当成所有盘符都空闲。
- 位的算法、同一会话的映射盘、windows-sys 的特性与条目的措辞无误。
