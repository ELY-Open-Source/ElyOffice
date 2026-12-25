FAIL
# R30-as 第 3 轮：R30.96，8efb13c8..a11ada3d

reviewer（codex，gpt-6.3-astra）：打回两处，皆属实；上轮两处与独立检出已修正。只读，未编译，未跑测试。
- `docs/standing.md` 续做协议、`tasks/TASKS.md` 的 R30.90：macOS 传了部分资产后失败，人工补齐后任务仍是 failure；协议不许重跑，又要四端皆 success，发布完不成。
- `docs/standing.md` 扫描第 3 步：`publish.yml` 由 main 手动触发，会被当作 main 的 CI；被取消时扫描直接重跑，绕过续做协议的判断。
