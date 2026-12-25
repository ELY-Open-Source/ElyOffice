FAIL
# R30-au 第 1 轮：R30.81 的 container.sh，901eff38..96c31204

reviewer（codex，gpt-6.3-astra）：打回三处，皆属实。只读，未编译，未跑测试。
- `tests/scripts/container-rules.sh`：第一次调用读真实的 `/etc/os-release` 却必须走 Docker，在真的 AlmaLinux 8 上误报。
- `scripts/doctor.sh` 与两份 README：仍把 Docker 列为 Linux 构建必需，AlmaLinux 8 上没有 Docker 时 `doctor.sh` 报缺。
- `tasks/TASKS.md`：R30.98 的待办仍说 `container.sh` 只认 Docker，R30.81 的标题仍要它自己进用户命名空间；实际由云机器的 `enter` 进 AlmaLinux。
