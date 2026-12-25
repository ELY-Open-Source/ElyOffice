# R30-ah 第 1 轮：R30.72（发布的 Windows、Linux 两端在台式机上直接跑）

reviewer（codex，gpt-6.3-astra）：打回，8 处。只读，未跑构建，未读凭据。

- `scripts/release-here.sh`：限时只包住 `ci.sh`，取代码等准备不计，可跑过 09:00；钟面相减漏掉夏令时，换时那天多一小时。
- 同文件：同一端可以并发起两份；第一次用时日志目录不存在，起不来也没有记录；调用者另以 GH_TOKEN、GITHUB_TOKEN 导出的令牌仍传给构建。
- `tasks/TASKS.md` 的 R30.90 完成标准、`README.zh-CN.md`、`scripts/README.md`：仍按四个 GitHub 任务或只按 EXIT=0 判断，与现状或 `docs/standing.md` 不符。

`tasks/reviews/R30-ag-r3.md` 与回报相符。
