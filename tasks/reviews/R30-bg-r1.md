FAIL

R30.81、R30.82 的装机脚本，第 1 轮，范围 4bd5ff0a..20015da5，2026-12-25。

1. `scripts/machine-arm.sh`：已有 dockerd 而当前用户够不着时，会另起一个，退出时按公共的 pid 文件停掉原有的。
2. `scripts/machine-linux.sh`：空机没有 `/workspace/boot`，引擎打包后移不过去，必败。
3. 同上：引擎块移到位后才写头文件归档，中断后每次重跑都败。
4. 同上：克隆失败而另一任务已建 `target/`，重跑时 `git clone` 拒绝非空目录。
5. 同上：参数指定的提交与脚本所在检出可以不同，cargo 与包名单取自后者。
6. 同上：HEAD 相符而跟踪文件有改动时照样编译并报成功。
7. `scripts/machine-arm.sh`：已有 Node 18 时不装新版，随后被 `scripts/doctor.sh` 挡住；没有 npm 时装不了 pnpm。
8. 两份脚本：已有旧版 huacnlee/cargo 时只核品牌，不换版本。
9. `tasks/TASKS.md`：R30.90 仍写发版当晚必新开 Linux 机器重建，与“只作备用”的决定冲突。

其余通过：三份包名单的 3、58、394 条与原脚本一致；恢复 aarch64 构建没有新增发布任务或更新清单。只读审查，未编译、未跑脚本或测试。
