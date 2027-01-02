# 许可与源码

这是发布检查清单。

## 自有代码

Ely Office 的自有代码以 MIT 发布，全文在仓库根的 `LICENSE`，并随每个应用包放在其许可目录：macOS 为 `.app` 里的 `Resources/Licenses/`，Windows 为安装目录的 `licenses/`，Linux 的 AppImage 为其内的 `usr/bin/licenses/`，deb、rpm、Arch 包装好后为 `/opt/ely-office/<应用>/bin/licenses/`。随包的引擎不随之改许可：ElyPDF 链接的 MuPDF 是 AGPL-3.0，ElyPDF 的发行包整体须按 AGPL 履行（对应源码见上游源码包）；ElyDoc、ElyTable、ElyShow 的 LibreOffice 仍为 MPL-2.0 等；ElyTree 带的 Git 仍为 GPL-2.0。组件库 Ely-GPUI-Components 保留其 MIT/Apache-2.0。

## 每个发行版附带

| 文件 | 内容 | 生成 |
| --- | --- | --- |
| `ElyOffice-<版本>-<提交>-source.tar.gz` | 自有源码、`Cargo.lock`、`rust-toolchain.toml`、上游补丁（`patches/libreoffice`、`patches/mupdf`）、构建与取上游的脚本（各上游钉在提交，脚本里写明地址与散列）、测试、文档 | `packaging/source.sh`（macOS 的 `release.sh` 与 CI 的 Linux 调用，只上传 Linux 的） |
| `ElyOffice-<版本>-<提交>-upstream-source.tar.gz` | 实际编译的 MuPDF 源码（钉住的提交加我们的补丁，AGPL）与随包 Git 的源码（v2.56.0，GPLv2） | 同上；`tests/scripts/release-macos.sh` 核对其中是打过补丁的 MuPDF |
| `ElyOffice-<版本>-<提交>-libreoffice-external-source.tar` | LibreOffice 构建时取的外部库与字体的原样压缩包，四个发布构建（Windows、macOS arm64 与 x86_64、Linux）所取之和，118 个，另附其清单 `lo-tarballs.tsv`（名字、SHA-256、地址）；随内核字体的上游原件在 `fonts/`，附其清单 `SOURCES.tsv` | 同上：清单在 `packaging/lo-tarballs.tsv`，本机构建已取的照用，其余从 LibreOffice 的镜像下载，散列不符或取不到即失败；清单由 `scripts/lo-tarballs.sh` 问各构建自己的 `Makefile.fetch` 得出，`tests/scripts/lo-tarballs.sh` 核对散列与 `download.lst` 一致、本机构建所取都在清单里 |
| 各应用包的许可目录（见上） | Ely 的 MIT 全文；`rust-crates.txt`（链进该应用各二进制的全部 crate 与其许可文件，连同子目录里字体、图标、所带代码的，无许可文件的取标准文本并写明作者）；所带引擎的许可与通知（见下） | `packaging/licenses.sh`，缺任何一份即打包失败 |

## 第三方，按应用

| 依赖 | 许可 | 随包 | 应用 |
| --- | --- | --- | --- |
| LibreOffice 26.2.6.3 | MPL-2.0 等 | LICENSE、NOTICE、CREDITS；修改以补丁形式在源码包里，基于钉住的提交 8221e31；整份源码（数 GB）不随发行，取自该提交；构建所取的外部库在外部库源码包 | Doc、Table、Show |
| 随内核的免费字体：Roboto 3.016、Open Sans、Montserrat、Lato、Source Sans 3 3.052、Inter 4.1（各取常规、斜体、粗体、粗斜体；Roboto 另有细体与中粗），以及思源黑体与思源宋体的简体中文子集（Noto Sans SC、Noto Serif SC，常规与粗体，OTF） | OFL-1.1 | 每个字体一份 OFL（`packaging/libreoffice/fonts/<字体>/OFL.txt`）；字体文件不入库，`scripts/fetch-fonts.sh` 照 `packaging/libreoffice/fonts/SOURCES.tsv` 取自上游并核对 SHA-256，`scripts/build-libreoffice.sh` 放进内核的字体目录 | Doc、Table、Show |
| 英文拼写词典（dictionaries 子模块 9925407） | 见词典目录内许可 | 随词典目录 | Doc、Table、Show |
| MuPDF 1.28.5 | AGPL-3.0 | COPYING，编进去的每个第三方库与每组内嵌字体的许可（按实际构建） | PDF、Mark |
| OpenSSL（libcrypto，静态） | Apache-2.0 | LICENSE.txt | PDF、Mark |
| Tesseract 语言数据（tessdata_fast eng、chi_sim、chi_tra） | Apache-2.0 | 按提交与散列取得 | PDF |
| Great Vibes 字体 | OFL-1.1 | OFL | PDF、Mark |
| Git 2.56.0 | GPL-2.0（部分 LGPL-2.1） | COPYING、LGPL-2.1；源码在上游源码包 | Tree；Linux 的 Mark 自带一份，macOS 与 Windows 的 Mark 用同级 Tree 包内的 |
| git-lfs 3.8.0 | MIT | LICENSE.md（按标签与散列取得） | Tree；Linux 的 Mark |
| KaTeX 字体（随 RaTeX 嵌入） | OFL-1.1 | OFL、FONT_NOTICE | Mark |
| 组件库自带的字体（Inter、JetBrains Mono、IBM Plex Sans）与图标（Lucide，部分来自 Feather） | OFL-1.1、ISC、MIT | 各自的许可原文，在 `rust-crates.txt` 的 `ely-core` 一节 | 全部 |
| 界面连接的系统库（libXau、libxcb、libxkbcommon 及其 x11 一份） | MIT 一类 | `licenses/libraries/`，由 `packaging/linux/lib-licenses.sh` 取自打包系统里同一版本的包；系统的 libxcb 没带原文，用 `packaging/licenses/linux` 里同版本源码的那份 | Linux 全部 |
| 媒体播放 | 系统框架（macOS AVFoundation、Windows Media Foundation、Linux GStreamer），不随包 | — | Show |

## 未尽之处

- ElyAgent 的依赖随第二批补上；ElyMail 的 crate 由 `rust-crates.txt` 收集。
- 三端的许可都由 `packaging/licenses.sh` 收集：Windows 与 Linux 经 `packaging/stage.sh` 调用，macOS 经 `packaging/macos/bundle.sh`；但只有 macOS 包由 `tests/scripts/release-macos.sh` 核对许可齐全，Windows 与 Linux 包里的许可未经测试核对。
- 没有找到 crate 自己的许可原文时，`rust-crates.txt` 用它声明的许可的标准文本，配元数据里的作者；没写作者的写“<包名> developers”。0.1.23 的 Linux x86_64 包里这样的有 38 个，其中自带 `LICENSES/` 的几个自 0.1.24 起改收原文，其余见 R32.14。
