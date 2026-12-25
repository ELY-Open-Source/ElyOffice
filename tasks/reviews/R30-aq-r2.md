# R30-aq 第 2 轮：R30.88 复审与 R30.93 第 1 轮，16b0d53f..f0b17296

reviewer（codex，gpt-6.3-astra）：R30.88 通过，R30.93 打回两处。只读，未编译，未跑测试。

R30.88：重开前的日志已隔开，`released` 只在页数超过已见最大值时重新计时；上轮两处皆已改正。

R30.93：

1. `scripts/ci.sh`、`packaging/macos/kernel.sh`：发布环境若带着 `ELY_LO_APP`，核对的是 `engines/lo-src`，打包的却是另一棵树，旧账户名仍可能随包发出。须使两处用同一内核。
2. `scripts/share-check.sh`：`grep -qxF` 只要有一行相符即过；版本文件里另有一行旧账户名的 `Vendor=` 也会放行。须拒绝。

内核补丁没有依赖旧厂商名的；新内核与 Windows 的“公司”一栏待重建后核。
