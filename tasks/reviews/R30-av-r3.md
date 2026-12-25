FAIL
# R30-av 第 3 轮：R30.97 的字体名，fc1ecb4e..2d55a7c3，组件库 1ddb7fc2..2cddc064

reviewer（codex，gpt-6.3-astra）：第 2 轮的三处皆已改好，另打回两处，皆属实；三轮用满，修复见 R30.99。只读，未编译，未跑测试。
- `crates/ely-ui/src/settings/fonts/names.rs`：同一家族的字面各有部分译名时，只有当前字面里的名字得到新名；列表用中文名时缺粗体字面才有的日文名。
- 组件库 `Combobox`：`free` 模式下两行标签相同，点选另一行后属主未接受，原行改名会覆盖用户刚选的文字。
