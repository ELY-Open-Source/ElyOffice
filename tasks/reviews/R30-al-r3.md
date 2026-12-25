# R30-al 第 3 轮：R30.76，796bf4c3..46c83204

reviewer（codex，gpt-6.3-astra）：打回一处。只读，未编译，未跑测试。

1. `scripts/README.md` 第 8、13 行没有写两个下载脚本新加的重试，违反 `AGENTS.md` 与该文件第 3 行“改了脚本，改这里”。

其余通过：GitHub 日志与记录一致，散列核对仍在，仓库内没有现行脚本调用 `scripts/engines-key.sh`，已建的引擎与 CI 缓存不受影响。
