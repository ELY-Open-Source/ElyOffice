# R30-ap 第 1 轮：R30.87，46c83204..7267fa85

reviewer（codex，gpt-6.3-astra）：打回三处。只读，未编译，未跑测试。

1. `scripts/README.md` 第 8、13 行把 HTTP 5xx 整类写成会重试；`curl --retry` 不重试 501、505。
2. `tasks/TASKS.md` 写 MuPDF 走 `git clone`；`scripts/fetch-references.sh` 用的是 `git init`、`git fetch`、`checkout` 与子模块更新。
3. R30.76 已标 `[!]`，完成标准已移到 R30.87，却还留着“CI 为绿即勾选”的待办。

重试的代码与散列核对无缺陷；`pr.yml` 的构建下载里只有这两个脚本用 curl 取远端文件。
