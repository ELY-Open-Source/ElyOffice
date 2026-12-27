# R30.82 Linux arm64 发布端（编号 bw）第 2 轮：FAIL

范围 `b143daba..affc5f92`，2026-12-27T00:50Z。只读，未编译、未跑测试。

1. `docs/standing.md:36`：续做协议仍只列 `windows、linux` 两端，漏了 `linux-arm64`。标签的 `scripts/ci.sh:187` 在雷电芽衣上输出 `ci.sh: linux built from …`，上传工作流用的却是 `linux-arm64`；中断后可能误判为未建而重复构建，或无法续传。须补齐第三端及构建日志与上传端名的对应关系。

其余三处已修正：x86_64 源码打包保留干净检出，五棵引擎树及发布前测试均已列入，Windows 测试机已更新。
