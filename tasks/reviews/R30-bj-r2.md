# R30.90 装机脚本待办 第 2 轮，R30.110 第 3 轮（末轮）：皆 FAIL

审查者：Lody reviewer，2026-12-26T02:08Z，范围 ff5fa086..b83081cd，只读，未编译、未跑测试。上轮四处的原始情形均已修。

1. `scripts/machine-windows.sh:101–114`（只 R30.110）：下载镜像之前就写下 `C:\ely\.cygwin`。下载失败后有人另装了 Cygwin，重跑时凭这个标记把整个 `C:\cygwin64` 删掉。
2. `scripts/build-libreoffice.sh:109–126、145`、`scripts/apply-lo-patches.sh:57–63`、`scripts/machine-linux.sh:85–105`（两项）：检出时个别文件写不出，Git 仍会更新 HEAD；重跑只核 HEAD，不再检出，其后每次都败，也没说要删哪个目录。
3. `scripts/fetch-references.sh:28–31、45–46、54–58`、`scripts/machine-linux.sh:209–216`、`scripts/build-mupdf.sh:14–15、44–46`（两项）：同因，MuPDF 主仓库检出不全仍算取好，重跑一直复用残缺的源码。

Windows 空机整跑仍欠、打印测试败因未定，未据此打回。
