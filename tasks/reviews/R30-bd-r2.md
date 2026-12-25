FAIL

R30.80（缺字体清单里的界面字体）第 2 轮，范围 c610fd08..096addaf，2026-12-25。

1. `crates/ely-lok/src/interface.rs:10-11`、`crates/ely-lok/src/client/tests.rs:206`：按当前界面字体过滤，会略过测试明确要核的字体。界面字体为 `Malgun Gothic` 或 `Inter` 时，`client/tests/fonts.rs` 与 ElyDoc 的 `free_fonts.rs` 会误过。

其余核对通过：`events.rs` 与原提交逐字节相同，发行构建不启用 `test-support`，两遍测试总数按新口径自洽。只读审查，未编译、未跑测试。
