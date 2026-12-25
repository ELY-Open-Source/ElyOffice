# R30-ag 第 1 轮：R30.90（发布改到台式机与 WSL Ubuntu）

reviewer（codex，gpt-6.3-astra）：打回，3 处。只读，未跑 cargo，实跑了 `tests/scripts/workflows.py`。

- `tests/scripts/workflows.py`：仍断言 Linux 跑在 `omarchy-amd64`，与 `.github/workflows/release.yml` 冲突，脚本报 FAIL。
- `.github/workflows/release.yml` 与 `docs/standing.md`：从 Windows 环境直接起运行器时，PATH 里第一个 bash 是 WSL 的，Windows 任务会在 WSL 里跑而失败；启动规定没有写这个条件。
- `docs/standing.md` 的审查一条仍要求全量测试跑 Omarchy，与下一条冲突。

`scripts/lo-configured.sh` 的改动未见问题：配置在别处的树仍会拒绝。
