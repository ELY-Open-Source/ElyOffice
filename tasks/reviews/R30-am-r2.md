# R30-am 第 2 轮：R30.77，426946ba..ebf258ce

reviewer（codex，gpt-6.3-astra）：打回一处。只读，未跑测试。

1. `docs/agent-text.md:126–128` 把“门禁”“规则”“自进化”的行号改为 160–168、170–185、187–189，但 `AGENTS.md` 只有 160 行，三节已于 2026-12-08 删去（`docs/decisions.md:1836`）。`scripts/agent-text.py` 只核现有内容行的覆盖，不查越界行段，检查仍过。须从归类表移除这三行。

第 1 轮三处均已修正，无其他必须修复项。
