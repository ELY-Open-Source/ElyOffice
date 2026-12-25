FAIL
# R30-ba 第 1 轮：R30.103，abb51669..c21631d8

reviewer（codex，gpt-6.3-astra）：厂商名只经 `include/default.rc` 进资源，更新时间不使补丁与共享引擎检查误判；ElyDoc 的行标记与断言成立；R30.85 的演练记录与 #276 的关闭属实；打回一处，属实。只读，未编译，未跑测试。

1. `scripts/lo-resources.sh`：停建的目标（如 `updchk`）遗留的 `default.res` 始终比配置旧，每次构建都重编全部资源。
