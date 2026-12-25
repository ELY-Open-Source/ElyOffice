# R30-ar 第 1 轮：R30.95，990fbfe7..d87b9d38，兼核 4f8b7fca 的记录

reviewer（codex，gpt-6.3-astra）：打回两处。只读，未编译，未跑测试。

1. `crates/ely-ui/src/stalls/tests.rs`：两条测试以被测的 `thread_waited` 判断系统能力；它若一律回 `Ok(None)`，有 schedstat 的 Linux 上也会接受 `Held` 并跳过饥饿测试。须独立判断有没有 schedstat。
2. `tasks/TASKS.md`：R30.89、R30.93、R30.90、R30.85 仍要求 WSL 与台式机重建、测试、发布或签名，与 R30.96 的新决定矛盾。须写明哪些已被取代。

其余通过：`thread_waited` 的产品调用方只有 `Beat::start` 与 `Beat::end`，缺文件时的处理正确，其他读取错误仍返回；zbus 的参数拼接成立，只跳过 `fdpass_systemd`。
