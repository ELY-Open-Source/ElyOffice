# R30.90 装机脚本六处修复 第 1 轮，R30.110 第 2 轮：FAIL

审查者：Lody reviewer，2026-12-25T22:01Z，范围 32e49d7f..ff5fa086，只读，未编译、未跑测试。

## 共同

1. `scripts/build-libreoffice.sh:109–124`：`git init` 中断留下没有 HEAD 的 `.git` 时，`git -C` 向上找到 ElyOffice 仓库，误认 HEAD 有效，跳过重取，并改写外层仓库的配置。
2. `scripts/build-libreoffice.sh:119–120`、`scripts/machine-linux.sh:98–101`：检出被强制终止留下 `.git/index.lock`，重跑的 `checkout -f` 仍失败。

## R30.110（Windows）

3. `scripts/machine-windows.sh:150–158`：旧版 `git clone` 先写 HEAD 再检出，检出失败后 HEAD 相符而文件缺失，新版只核 HEAD，每次重跑都失败。
4. `scripts/machine-windows.sh:100–107`：Cygwin 数据库登记着 `curl` 而文件已丢，检查能发现，`-P` 不会重装同版本的包，每次重跑都失败。

## 其余核对

- 删内核编号的时机正确，对 Mac 两棵发布树没有发现破坏；Linux 五个跳过条件已删；ARM 的 Node 先核散列再解包。
