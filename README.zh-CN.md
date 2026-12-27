<p align="center">
  <a href="https://office.elygpui.com">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-zh-dark.webp">
      <source media="(prefers-color-scheme: light)" srcset=".github/assets/hero-zh-light.webp">
      <img src=".github/assets/hero-zh-light.webp" width="100%" alt="Ely Office —— 七个桌面应用，断网也能用。">
    </picture>
  </a>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3d7fe5.svg" alt="MIT 许可" /></a>
  <a href="https://github.com/ELY-Open-Source/ElyOffice/actions/workflows/pr.yml"><img src="https://github.com/ELY-Open-Source/ElyOffice/actions/workflows/pr.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/ELY-Open-Source/ElyOffice/releases/latest"><img src="https://img.shields.io/github/v/release/ELY-Open-Source/ElyOffice?label=%E7%89%88%E6%9C%AC&color=3d7fe5" alt="最新版本" /></a>
  <a href="https://office.elygpui.com"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Foffice.elygpui.com%2Frelease.json&query=%24.downloads&label=%E6%80%BB%E4%B8%8B%E8%BD%BD&color=3d7fe5" alt="总下载量" /></a>
</p>

<p align="center">
  <strong><a href="https://office.elygpui.com">下载</a></strong> &nbsp;·&nbsp; <a href="https://github.com/ELY-Open-Source/ElyOffice/releases/latest">全部版本</a> &nbsp;·&nbsp; <a href="docs/help.md">使用帮助</a> &nbsp;·&nbsp; <a href="CONTRIBUTING.md">参与贡献</a>
</p>

Ely Office 是一套**离线优先的桌面办公套件，基于 Rust 与 GPUI 构建**。

- **文件留在你自己的文件夹里。** 无需注册账号，不依赖云服务，不强制同步。
- **原生界面，低开销响应。** 文档引擎运行在独立工作进程中，编辑、保存与滚动不阻塞界面线程。
- **一个安装包，七个应用。** 文档、表格、演示、PDF、邮件、Git 与 Markdown 打包在一起，支持 macOS、Windows 与 Linux。

## 一眼看懂 Ely Office

| 应用 | 用途 | 引擎 |
| --- | --- | --- |
| **ElyDoc** | 信件、报告、书稿。打开并保存 DOCX 与 ODT 文件。 | LibreOfficeKit |
| **ElyTable** | 公式、筛选、数据透视表、图表。打开并保存 XLSX、ODS 与 CSV 文件。 | LibreOfficeKit |
| **ElyShow** | 幻灯片、动画、演讲者视图、倒计时与记分牌。打开 PPTX 与 ODP 文件。 | LibreOfficeKit、系统原生媒体 |
| **ElyPDF** | 阅读、批注、签名、填表，并支持通过 OCR 在扫描件里查字。 | MuPDF、Tesseract |
| **ElyMail** | 将 Gmail、Outlook、iCloud、IMAP 与 POP3 收在一个收件箱。断网也能读信与搜索。 | 自研 IMAP/POP3、mail-send、SQLite FTS5 |
| **ElyTree** | 按行暂存、提交、查看 Blame 与提交图。不用终端的 Git 客户端。 | Git CLI |
| **ElyMark** | 写的就是看到的 Markdown。公式、Mermaid 图表与 PDF 导出就地完成。 | pulldown-cmark、RaTeX、mermaid-rs-renderer、MuPDF |
| **ElyAgent** | 第二批发布（当前暂缓）。 | Kigi CLI |

<details>
<summary>邮件登录方式、语言与外观</summary>

- **ElyMail 登录：** Microsoft 走 OAuth，Gmail 与 iCloud 走应用专用密码，QQ 邮箱、163 与 126 邮箱走授权码。网络连接跟随系统代理。
- **界面语言：** 英文与简体中文为已校对源语言；西班牙语、法语、德语、日语、韩语与越南语以“预览”形式提供。
- **外观与主题：** 内置六套主题（默认 `Ely`，存在 Omarchy 时随其配色），深色底为 `#252525`（不用纯黑）。文档、表格、幻灯片与 PDF 页面保持文件原色，仅四周界面随深浅色切换。

</details>

## 实机演示

点击下方任意预览图即可播放演示视频，无需安装。

<p align="center">
  <a href="https://office.elygpui.com/film/ely-office.mp4"><img src="https://office.elygpui.com/film/poster.jpg" width="100%" alt="Ely Office 总览视频"></a>
</p>

<table>
<tr>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/doc.mp4"><img src="https://office.elygpui.com/clips/doc.jpg" width="100%" alt="ElyDoc 演示视频"></a><br><b>ElyDoc</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/table.mp4"><img src="https://office.elygpui.com/clips/table.jpg" width="100%" alt="ElyTable 演示视频"></a><br><b>ElyTable</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/show.mp4"><img src="https://office.elygpui.com/clips/show.jpg" width="100%" alt="ElyShow 演示视频"></a><br><b>ElyShow</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/pdf.mp4"><img src="https://office.elygpui.com/clips/pdf.jpg" width="100%" alt="ElyPDF 演示视频"></a><br><b>ElyPDF</b></td>
</tr>
<tr>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/mail.mp4"><img src="https://office.elygpui.com/clips/mail.jpg" width="100%" alt="ElyMail 演示视频"></a><br><b>ElyMail</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/tree.mp4"><img src="https://office.elygpui.com/clips/tree.jpg" width="100%" alt="ElyTree 演示视频"></a><br><b>ElyTree</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/mark.mp4"><img src="https://office.elygpui.com/clips/mark.jpg" width="100%" alt="ElyMark 演示视频"></a><br><b>ElyMark</b></td>
</tr>
</table>

## 本地优先，原生响应

- **断网照常工作。** 所有应用离线启动不弹登录，崩溃恢复点与本地搜索索引仅保存在本机数据目录。
- **隔离的文档引擎。** LibreOfficeKit 与 MuPDF 通过仅限当前用户的本地套接字或命名管道在独立工作进程中运行，渲染与解析不拖慢界面。
- **命令行读写已打开文档。** 支持用 `ely-doc`、`ely-table`、`ely-show` 与 `ely-mark` 直接修改当前打开的文档，每次改动记为一步撤销，不打断光标与选区。详见 [docs/help.md](docs/help.md)。
- **实验性 R 宏。** ElyTable 可对选中区域运行本机 `Rscript` 宏，支持读写数值、表头格式与列宽。详见 [docs/r-macros.md](docs/r-macros.md)。

## 下载

**macOS（Apple 芯片与 Intel）· Windows x64 · Linux x86_64 与 arm64**

[office.elygpui.com](https://office.elygpui.com) · [GitHub Releases](https://github.com/ELY-Open-Source/ElyOffice/releases/latest)

每个平台提供一份包含七个应用的完整安装包（macOS `.pkg`、Windows 安装程序、Linux AppImage，以及适用于 Debian 11 / Ubuntu 20.04 及更新系统的 `ely-office` deb、rpm、Arch 与 Nix 包），整套更新。macOS 版本均已签名并公证。Linux arm64 包自 0.1.23 起提供（Nix 仍只有 x86_64）。Windows 不提供 arm64 版本。

<h3 align="center">Star 趋势</h3>

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ElyOffice/stargazers">
    <picture>
      <source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="https://raw.githubusercontent.com/ELY-Open-Source/ElyOffice/readme-star-history/stars-dark-mobile.svg">
      <source media="(max-width: 600px)" srcset="https://raw.githubusercontent.com/ELY-Open-Source/ElyOffice/readme-star-history/stars-light-mobile.svg">
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ELY-Open-Source/ElyOffice/readme-star-history/stars-dark.svg">
      <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/ELY-Open-Source/ElyOffice/readme-star-history/stars-light.svg">
      <img src=".github/assets/star-history/stars-light.svg" width="100%" alt="Ely Office GitHub Star 历史">
    </picture>
  </a>
</p>
<p align="center"><sub>公开聚合统计，每六小时更新一次。</sub></p>

---

## 开发者指南

### 仓库结构

| 路径 | 说明 |
| --- | --- |
| `apps/` | 八个桌面应用二进制 |
| `crates/` | 共享 UI、平台适配、IPC、文件读写、LOK、PDF、邮件、启动与登录 crate |
| `patches/` | 随源码发行的上游补丁序列（LibreOffice、MuPDF、GPUI） |
| `packaging/` | macOS、Windows 与 Linux 打包脚本、`apps.tsv` 与 `types.tsv` |
| `site/` | 官网（`office.elygpui.com`）与发布下载 Worker |
| `scripts/` | 构建、检查、依赖与发布脚本（[scripts/README.md](scripts/README.md)） |
| `tests/` | 脚本测试、引擎测试、性能基准与共用样本（[tests/scripts/README.md](tests/scripts/README.md)） |
| `docs/` | 帮助、兼容性、测试报告、决策记录、发布记录与基准数据 |

### 构建

先通过 [rustup](https://rustup.rs) 安装 Rust（版本钉在 `rust-toolchain.toml`），再安装系统依赖。各平台还需 Git、Python 3、curl、Node.js 22.18 及以上（运行官网 TypeScript 测试）与 pnpm（`check.sh` 与 `site/` 使用）。

Linux 依赖（按发行版选一行，再安装 pnpm；引擎经 `packaging/linux/container.sh` 构建，AlmaLinux 8 宿主机直接执行，其余系统用 Docker）：

```sh
sudo apt install build-essential pkg-config git curl python3 docker.io libdbus-1-dev libfontconfig-dev libxcb1-dev libxkbcommon-x11-dev
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash - && sudo apt install nodejs
sudo dnf install gcc make pkgconf-pkg-config git curl python3 nodejs npm moby-engine dbus-devel fontconfig-devel libxcb-devel libxkbcommon-x11-devel
sudo pacman -S --needed base-devel git curl python nodejs npm docker dbus fontconfig libxcb libxkbcommon-x11
sudo npm install -g pnpm
```

用 `scripts/doctor.sh` 检查当前系统环境：

```sh
scripts/doctor.sh                 # 工具链版本检查
scripts/fetch-references.sh       # 拉取钉住提交的上游源码
scripts/build-openssl.sh          # Linux 与 Intel macOS：MuPDF 静态 OpenSSL
scripts/build-mupdf.sh            # 构建带补丁的 MuPDF 1.28.5
scripts/build-git.sh && scripts/fetch-git-lfs.sh
scripts/fetch-tessdata.sh
scripts/build-libreoffice.sh      # 构建带补丁的 LibreOffice 26.2.6.3（16 核约 21 分钟）
export PKG_CONFIG_PATH=$PWD/engines/openssl/lib/pkgconfig   # Linux 与 Intel macOS
cargo build -p ely-lok --bins -p ely-pdf-worker
cargo run -p ely-doc              # 或 ely-table、ely-show、ely-pdf、ely-mail、ely-tree、ely-mark
```

<details>
<summary>各平台构建说明（macOS、Windows、Linux 容器与 Microsoft OAuth）</summary>

- **macOS：** 安装 Xcode（gpui 启动时编译 Metal 着色器，无需单独安装 Metal 工具链），并在含 Homebrew 的 `PATH` 下运行 `brew install cmake ninja pkg-config openssl make gnu-sed bison flex gettext autoconf automake node pnpm bash`（脚本需要 bash 5）。Apple 芯片通过 `pkg-config` 链接 Homebrew 的 OpenSSL；Intel 使用 `scripts/build-openssl.sh`，并通过 `scripts/build-bash.sh` 将 x86_64 bash 5 构建至 `~/ely-share/bash-x86_64`。
- **Windows：** 安装 Visual Studio 2022（含 C++ 工作负载、Windows SDK、CMake、Ninja）及 `clang-cl`（“C++ Clang 工具”组件或 `C:\Program Files\LLVM`）；gpui 使用 `fxc.exe` 编译着色器。在 Git for Windows 的 bash 中运行脚本。MuPDF 链接 `engines/vcpkg` 下的静态 OpenSSL：`git clone --depth 1 --branch 2026.07.29 https://github.com/microsoft/vcpkg.git engines/vcpkg`，随后运行 `engines/vcpkg/bootstrap-vcpkg.bat -disableMetrics` 与 `engines/vcpkg/vcpkg install openssl:x64-windows-static`。Windows 上 `scripts/build-git.sh` 拉取 MinGit；LibreOffice 按其 [Windows 构建指南](https://wiki.documentfoundation.org/Development/BuildingOnWindows) 在 `C:\cygwin64`（或 `ELY_CYGWIN`）的 Cygwin 下构建；MuPDF 使用 MSBuild 构建。
- **Linux 容器：** 引擎构建脚本经 `packaging/linux/container.sh` 执行（如 `packaging/linux/container.sh scripts/build-mupdf.sh`），以保持产物兼容 glibc 2.28。本机为 AlmaLinux 8 时直接执行，无需 Docker；其余系统在 AlmaLinux 8 Docker 容器内执行，Cargo 在宿主机运行。
- **ElyMail Microsoft 登录：** 构建时须提供客户端 ID，可写入仓库根目录 `cred.txt`（已加入 gitignore）的 `ELY_MICROSOFT_CLIENT_ID=<id>` 或设为环境变量。未配置时本地仍可编译，但 `scripts/ci.sh` 发布构建会拒绝执行。

</details>

<details>
<summary>测试与发布流程</summary>

- **测试：** 运行 `cargo test --workspace`、`tests/scripts` 下的脚本测试（见 [tests/scripts/README.md](tests/scripts/README.md)）、性能基准（`tests/perf/bench.py`、`tests/perf/folder-search.rs`）、安装后首次打开记录（`tests/perf/firsts.py`）、常驻空闲引擎检查（`tests/perf/idle.py`）以及负载测试（`tests/perf/load.py`、`tests/perf/pdfs.py`，Linux 经 `tests/perf/linux.sh`）。详见 [docs/qa.md](docs/qa.md)、[docs/test-map.md](docs/test-map.md) 与 [docs/compatibility.md](docs/compatibility.md#已知限制)。
- **发布：** 推送 `v*` 标签触发 `.github/workflows/release.yml`，在维护者的 Mac 上构建、签名并上传 macOS（arm64，Rosetta 下的 Intel）。Windows x64 与 Linux x86_64、arm64（AlmaLinux 8 中）在维护者的其他机器上构建并测试，无签名密钥；再手动触发 `.github/workflows/publish.yml`，在 Mac 上核对文件散列、签名更新清单并上传。各端用 [huacnlee/cargo](https://huacnlee.github.io/cargo/) 执行 `scripts/ci.sh`。打包前过发布门禁（`scripts/release-gate.py`、`tests/perf/baseline.py` 与 `scripts/release-tests.sh`）；`pr.yml` 须已在该提交上通过，macOS 在构建前核对，Windows 与 Linux 在上传前核对。

</details>

### 文档索引

| 文档 | 说明 |
| --- | --- |
| [PRD.md](PRD.md) | 产品需求 |
| [AGENTS.md](AGENTS.md) | 技术栈、规则与常用命令（单一事实来源） |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 提交 Pull Request 指南 |
| [docs/help.md](docs/help.md) | 使用说明：文件、面板、恢复、命令行、邮件与 Git |
| [docs/compatibility.md](docs/compatibility.md) | 格式兼容列表与已知限制 |
| [docs/r-macros.md](docs/r-macros.md) | ElyTable 实验性 R 宏说明 |
| [docs/qa.md](docs/qa.md) | QA-01 至 QA-28 测试报告 |
| [docs/test-map.md](docs/test-map.md) | 需求项与任务、测试映射表 |
| [docs/accessibility.md](docs/accessibility.md) | 无障碍与多语言审查记录 |
| [docs/decisions.md](docs/decisions.md) | 按日期整理的决策记录 |
| [docs/gaps.md](docs/gaps.md) | 组件库缺口与内建实现位置 |
| [docs/acceptance.md](docs/acceptance.md) | 审计验收记录 |
| [docs/perf/](docs/perf/) | 性能基准记录 |
| [docs/licenses.md](docs/licenses.md) | 许可与上游源码清单 |
| [patches/UPSTREAM.md](patches/UPSTREAM.md) | 可回馈上游的补丁说明 |
| [scripts/README.md](scripts/README.md) | 全部构建、检查、打包与发布脚本 |
| [tests/scripts/README.md](tests/scripts/README.md) | 全部测试脚本与运行条件 |
| [tests/fixtures/README.md](tests/fixtures/README.md) | 共用测试样本说明 |
| [tasks/TASKS.md](tasks/TASKS.md) | 任务进度 |

## 许可

自有代码采用 MIT 许可（[LICENSE](LICENSE)）。第三方组件保留各自许可，详见 [docs/licenses.md](docs/licenses.md)。
