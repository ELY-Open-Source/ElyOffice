FAIL
# R30-av 第 2 轮：R30.97 的字体名，8d65e945..fc1ecb4e，组件库 f387c1b9..1ddb7fc2

reviewer（codex，gpt-6.3-astra）：第 1 轮的七处除搜索名外皆已改好，另打回三处，皆属实。只读，未编译，未跑测试。
- `crates/ely-ui/src/settings/fonts/names.rs`：有三种以上语言名字的字体只留标签与一个注，其余名字搜不到。
- 组件库 `Combobox`：聚焦时改名、重新选中同一行、再改名，框内文字被当成搜索词，`free` 模式失焦后不跟随。
- 组件库 `Combobox`：`free` 模式下，用户自填的文字恰与新标签相同时，再次改名会覆盖它。
