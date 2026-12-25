FAIL
# R30-at 第 1 轮：R30.98，30d4eedd..f1243480

reviewer（codex，gpt-6.3-astra）：打回两处，皆属实。只读，未编译，未跑测试。
- `docs/standing.md` 续做协议：macOS 人工补齐要求 `dist` 里每一件都在发布里，但 `dist` 还留着 `.app` 与 `Kernel` 文件夹，`upload.sh` 只传普通文件，条件永远不满足。
- `docs/standing.md` 续做协议、`tasks/TASKS.md` 的 R30.90：转正式前的核对只要 `.sig` 在，没要求验签，与 R30.90 的完成标准不一致。
