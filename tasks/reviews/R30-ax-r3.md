FAIL
# R30-ax 第 3 轮：R30.100，8eb6f8ad..f59a56df，组件库 b0e858d0..858794e1

reviewer（codex，gpt-6.3-astra）：上轮三处皆已改好；另打回一处，只在测试里，属实。只读，未编译，未跑测试。

1. 组件库 `crates/ely-core/src/forms/tests/choices.rs`：“点选后重开再回车”一例，回车前没有清掉点选留下的结果，回车就算什么都没送出也会通过。

影响范围（reviewer 判定）：仅测试误通过；未发现 ElyOffice 字体框实际选错字体的缺陷，不构成 0.1.23 的产品功能阻塞。
