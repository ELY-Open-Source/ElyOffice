FAIL
# R30-az 第 1 轮：R30.102，cabae700..353925fc

reviewer（codex，gpt-6.3-astra）：三处 pin 一致，锁文件只换 31 条源行，新用例覆盖目标回归；打回一处，在记录里，属实。只读，未编译，未跑测试。

1. `tasks/TASKS.md`：把新用例写成“内核收到”，实际由测试替身记下 `format.font` 命令，没有调用真内核。
