FAIL
# R30-aw 第 1 轮：R30.99 的字体名，2d55a7c3..40b6302e，组件库 2cddc064..b0e858d0

reviewer（codex，gpt-6.3-astra）：上轮两处皆已修正，组件库未见问题；打回一处，属实。只读，未编译，未跑测试。
- `crates/ely-ui/src/settings/fonts/names.rs`：任一译名相同即合并整个家族，英文名不同、中文名相同的两个字体被并成一个，英文界面标签相同，搜其一可能送出另一个。
