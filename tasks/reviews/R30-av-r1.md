FAIL
# R30-av 第 1 轮：R30.97 的字体名，6307d532..8d65e945，组件库 8756fcc6..f387c1b9

reviewer（codex，gpt-6.3-astra）：打回七处，皆属实。只读，未编译，未跑测试。
- `crates/ely-ui/src/settings/fonts/names.rs`：读取途中再次要求读即丢弃；同一家族的多个字面只取先遇到的名字表；界面语言不是中文时丢掉中文别名，搜不到。
- `crates/ely-office/src/panel.rs`：原有的字体框测试没有装 `I18n` 却读本机字体，装有 `SimSun` 的机器上会 panic。
- 组件库 `Combobox`：聚焦时换标签会取消全选；按 Escape 关掉的列表自行重开；选中值从外部改变时覆盖聚焦中的文字。
