FAIL

R30.81、R30.82 的装机脚本，第 2 轮，范围 20015da5..60c5c024，2026-12-25。第 1 轮的九处都有对应修复。

1. `scripts/machine-arm.sh`：同时跑两份会共用 `target/dockerd.pid`，先退出的停掉另一份在用的 dockerd。
2. 同上：rustup 由系统包装在 `/usr/bin`、没有 `~/.cargo/bin` 时，换上 huacnlee/cargo 的 `mv` 失败。
3. 同上：nvm 的旧 Node 排在 `/usr/bin` 之前时，装了新版仍找到旧版，每次重跑都败。
4. `scripts/machine-linux.sh`：有完整归档后本机丢一份 OCR 数据，重新下载的时间不同，`compare` 每次都败。
5. 同上：`--reuse` 只看内核编号与归档散列，引擎里的 Git 丢了也跳过解包、编译与测试，退出 0。
