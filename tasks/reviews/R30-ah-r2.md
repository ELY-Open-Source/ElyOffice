# R30-ah 第 2 轮：R30.72（发布的 Windows、Linux 两端在台式机上直接跑）

reviewer（codex，gpt-6.3-astra）：打回，5 处，都在 `scripts/release-here.sh`。只读，按时序推演；`timeout 0` 不限时一处实跑核过。

- 恰到 09:00 时剩余为 0，`timeout` 的 0 等于不限时。
- Linux 端的剩余秒数在 Windows 上算，Ubuntu 冷启动的时间没有扣掉。
- 检查与占用分两步，两份同时启动都能通过。
- `wsl.exe` 先死而 Ubuntu 里的构建仍在时，会允许再起一份。
- 正常结束后留下的 pid 若被别的进程占用，会一直误报正在发布。

第 1 轮记录与回报相符。
