# R30.81、R30.82 第 3 轮（末轮），R30.110 第 1 轮：FAIL

审查者：Lody reviewer，2026-12-25T21:50Z，只读，未编译、未运行脚本或测试。上轮五处均已修复。

## R30.110（Windows）

1. `scripts/machine-windows.sh:157–160、177`：`ok_kernel` 把补丁已应用、二进制未重编的内核判为完成。应用新补丁后在 `make` 完成前中断，旧的 `ely-kernel-id` 仍在，`scripts/share-check.sh:19–26` 不核二进制与补丁的对应，重跑即跳过编译。
2. `scripts/machine-windows.sh:100–107、123–125`：`ok_cygwin` 没查后面要用的 Cygwin `curl.exe` 与 `shasum`，缺了也跳过安装。
3. `scripts/machine-windows.sh:148–155`：`engines/vcpkg/.git` 存在即跳过克隆，不核提交；克隆中断后重跑会执行不存在的 `bootstrap-vcpkg.bat`。

## R30.81（Linux x86_64）

4. `scripts/machine-linux.sh:248–249、264–265`：`ok_mupdf` 只查 `libmupdf.a` 与 `.flags`，漏 `libmupdf-third.a`、`libmupdf-pkcs7.a`；`ok_openssl` 漏 `lib/pkgconfig/libcrypto.pc`。

## 三端共用

5. `scripts/build-libreoffice.sh:108–125`：`git init` 后 `fetch` 失败，留下没有有效 HEAD 的 `.git`，重跑跳过下载，三份脚本都不能续做。

## R30.82（Linux arm64）

6. `scripts/machine-arm.sh:46–48`：NodeSource 安装脚本未核散列或签名即交给 `sudo -E bash`，下载中断时已收到的部分也可能先以 root 执行。该分支未经实机验证。

## 其余核对

- `visual-studio.ps1:20–46`：未发现新增受信任根或关闭校验。
- 并发锁、rustup 来源、Node 路径检查、删除归档复用、每次重跑工作区与测试均已落实。
- 三端记录的阶段数、测试合计与 Windows 四次试跑的说明自洽；原始日志未独立复核。
