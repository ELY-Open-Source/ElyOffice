# R30-aj 第 1 轮：R30.74（核补丁改快）

reviewer（codex，gpt-6.3-astra）：打回，4 处，都在 `scripts/apply-lo-patches.sh`。只读，部分以 Git Bash 重放核过，未跑完整脚本。

- `checkout-index` 仍跑检出过滤器，过滤器自己加上的改动会被当成相符。
- 读钉住提交的步骤中途失败被吞掉，漏掉的文件不再核对，不带 `--check` 时会先改动实树。
- 写清单失败未拦，两个空清单相等即通过。
- 调用者设了 SHA-256 为默认散列时，完整的树被拒。
