FAIL
# R30-aw 第 2 轮：R30.99，2d55a7c3..7d1fdf09，组件库 2cddc064..b0e858d0

reviewer（codex，gpt-6.3-astra）：打回两处，皆属实。只读，未编译，未跑测试。组件库未见问题。

1. `crates/ely-ui/src/settings/fonts/names.rs`：常规字面有 SimSun 与宋体，粗体只有宋体时，粗体单独成一家，内核列“宋体”的那一行在英文界面仍显示中文，也搜不到 SimSun。
2. 同一文件：`fontdb` 只把美国英文名放到首位。两个字体首名同为一个中文名、只有不同的英国英文名时仍被合并。
