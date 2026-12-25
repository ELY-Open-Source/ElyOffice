FAIL
# R30-as 第 2 轮：R30.96，9145f55b..8efb13c8

reviewer（codex，gpt-6.3-astra）：打回两处，皆属实；第 1 轮 5 处已修正。只读，未编译，未跑测试。
- `scripts/ci.sh`、`scripts/upload.sh`：漏了 `GH_TOKEN`、`GITHUB_TOKEN`，构建与测试读得到；删去的 release-here.sh 原来会清掉它们。`tests/scripts/ci-upload.sh` 同样漏查。
- `docs/standing.md` 续做协议：上传中断留下半传的同名资产时，`upload.sh` 必然拒绝，协议却一直叫重新触发，到不了人工更正。
