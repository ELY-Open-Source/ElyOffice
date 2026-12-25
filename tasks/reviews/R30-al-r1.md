# R30-al 第 1 轮：R30.76（`tests/perf/test_firsts.py` 与迁移条目的记录）

reviewer（codex，gpt-6.3-astra）：打回三处。只读，未跑测试。

1. 漏记 Windows 的 verify：运行 51703014047 四个任务都败在同一条测试的 `SystemExit: 2`。
2. `docs/decisions.md` 把 Linux arm64 自 0.1.24 起发、台式机签名写成用户所定，与 `tasks/TASKS.md` 的假设 A、D 矛盾。
3. R30.85 排在 R30.90 之前，却要 0.1.23 发出后才做，成循环依赖。

测试的一行修改正确，没有别处仍用旧参数。
