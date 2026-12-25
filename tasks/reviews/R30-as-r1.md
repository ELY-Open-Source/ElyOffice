FAIL
# R30-as 第 1 轮：R30.96，d233d58f..9145f55b

reviewer（codex，gpt-6.3-astra）：打回，5 处，皆属实。只读，未编译，未跑测试。
- `scripts/ci.sh`、`scripts/upload.sh`、`packaging/sign.sh`：签名种子一直导出，macOS 的构建、测试与编译签名程序都读得到；Windows、Linux 的环境里若有上传令牌，也不再取消导出。
- `scripts/ci.sh`、`scripts/upload.sh`：散列清单没写提交与平台，同版本另一提交的包、别的端的包都能过核对而被签。
- `packaging/source.sh`：上游源码的 tar 带文件时间，外部库与字体经链接取目标的时间，内容相同重跑也不同字节。
- `docs/standing.md` 续做协议：Mac 已取回原包而云机器到期时仍叫重建，重建的同名包字节不同，传不上去。
- `AGENTS.md`：仍写四端都由 `ci.sh` 在构建前核 `pr.yml`。
