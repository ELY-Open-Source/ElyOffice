FAIL
# R30-bb 第 2 轮：R30.107，组件库 b9ea75c1..6c2c32c4，记录 533a0abe

reviewer（codex，gpt-6.3-astra）：上轮的清单已改对，条目与首轮审查记录如实；打回一处，属实。只读，未编译，未跑测试。

1. 组件库 html_block 的 `references_and_long_runs_read_as_a_browser_reads_them`：用户 2026-12-10 定下保留 256 KiB、2 秒的上限（组件库 T83 与其验收记录），改成数步后，html5ever 内部变慢时仍会通过。改：测试与清单退回原样，只留拆文件；超时记进组件库的任务表并报告用户。
