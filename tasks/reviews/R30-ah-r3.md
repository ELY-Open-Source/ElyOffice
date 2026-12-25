# R30-ah 第 3 轮：R30.72（发布的 Windows、Linux 两端在台式机上直接跑）

reviewer（codex，gpt-6.3-astra）：打回，3 处，都在 `scripts/release-here.sh`。只读；前两处以 Git Bash 重放 `grep` 核过，第 3 处按时序推演。三轮用满，修复见 R30.73。

- Windows 端按子串找标记，别的进程参数里含同样的字即误报在构建。
- 查询失败时按不在构建放行。
- 启动的占位在构建起来后就放掉，迟到的旧脚本会把上次的 EXIT 写进新日志。

第 2 轮记录与回报相符。
