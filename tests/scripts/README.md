# 测试脚本

每个脚本测什么、要什么条件。加了、改了脚本，同步改本文件。缺工具时报 SKIP，另有说明的除外。

```text
tests/scripts/references-rules.sh  fetch-references.sh 离线：只取所给的上游、不碰别的（MuPDF 的子模块），未知名字先报错
tests/scripts/blank-home.sh    no-home.py --blank 只改编好的程序：仍能运行、再跑零改动，认不准的与签名失败的原样留着
tests/scripts/no-home.sh       no-home.py 认得出各种写法的构建机文件夹
tests/scripts/engine-arch.sh 架构  macOS 引擎里每个 Mach-O 都是该架构（ci.sh 发布前调用）
tests/scripts/review-rules.sh   review.sh 对替身 herdr：审查者以 Pi（K3.1 Pro，思考 high）起，窗格带自己的数据根（提示里点名，别的机器照设），有 `.work/bin/cargo` 时它在 PATH 最前，pi 起不来、2 分钟未开工、阻塞、状态读不出、空结论、窗格关不掉皆败，起不来与开工前读不出状态报出 herdr 的错误码，Pi 经 argv 取提示（替身里打进去的提示一律卡住）、herdr 晚认出 Pi 照等、状态按窗格号读，每步带时刻记进 `.work/<ID>-r<轮次>/start.log`（状态只记变化，失败与阻塞连屏上文字一并记下），审查者空闲而结论晚到照等，CRLF 的 jq 照常，首个窗格在调用者右侧、其后分在该列最高的窗格下面，两半的终端都留 10 行才分（框占 2 行，24 行分得、23 行不分），列满即另开标签页、读完结论关掉、开不出即报，两个调用者同时放也不压到 10 行以下、锁 30 秒不放即报，阻塞 10 次即报出屏上文字并关窗格、短暂阻塞照等，提示要求一切留在 `.work/<ID>-r<轮次>/`，读完结论即关，失败的留到本条下一轮、别条不关（三端可跑）
tests/scripts/lo-patches.sh    补丁序列从中途接着打、再打一次为空操作
tests/scripts/lo-configured.sh 未配置的树、就地配置的树、经链接到达的树都过；配置在别处（SRCDIR 为已删的 C:/ely）的树被拒并点名两处
tests/scripts/lo-source.sh     build-libreoffice.sh 取源码：没配置过的树中断后（文件截断、缺失、补丁留下的新文件）重跑即与提交相同；配置过的不动，缺文件即停
tests/scripts/lo-resources.sh 重新配置过的树重编资源并说明；已重编的树不再重编，停建目标遗留的旧资源也不引起重编；缺 `default.rc` 即败
tests/scripts/vendor-tests.sh  `vendor/` 下各 crate 跑自己的测试（`vendor/Cargo.toml` 是另一个工作区，开发依赖不进应用的锁；先抄应用的 `Cargo.lock`，共有的依赖同版本）：三端都跑 accesskit_atspi_common、mail-parser、pulldown-cmark、xim-ctext；gpui 五个 crate 不在 `vendor/`，其测试归 ely-gpui-pre；arboard 自己的测试都要真的桌面剪贴板，CI 与发布机没有，不跑，由 ely-platform 的 `each_kind_round_trips`（`ELY_CLIPBOARD_TEST=1`）与 `wayland-clipboard.sh` 代为核对
tests/scripts/media-targets.sh 媒体播放接口在本机以外各平台的目标（Linux、Windows msvc、macOS aarch64）可编译：依赖由 `crates/ely-platform/Cargo.toml` 生成，缺的目标报 SKIP 并点名，一个也没有即败；`pr.yml` 在 Ubuntu 上加 msvc、darwin 目标跑它
cargo test -p ely-platform --test media  系统播放器真放 1 秒片段：可播、出帧、播完、循环、暂停守住、坏文件说原因（macOS、Windows 与 Linux）
tests/scripts/linux-idle.sh      真窗口 ElyTree：打开仓库后、Omarchy 换主题与改设置后，空闲时不读主题、设置，不跑 git status；照样跟随换主题、改设置与改文件，经内存映射的写入也跟随
tests/scripts/linux-backends.sh  Linux 构建带 Wayland 与 X11；Hyprland 上 ElyTree 在两者上都映射出窗口、画出页面与起始页文字（截窗口量色，tesseract 读字）
tests/scripts/linux-xim.sh       X11 上的 ElyMark 与 fcitx5 经 XIM 建成输入上下文（`CreateIcReply`，无 XIM 错误）；fcitx5 没在跑才自起、用完即停（缺 X 显示或 fcitx5 时 SKIP；`ELY_MARK_BIN` 指定要测的构建，不设即跑 Cargo 刚建出的那个；握手前退出或超时即报退出码与应用最后的输出）
tests/scripts/xim-rules.sh       linux-xim.sh 对替身（cargo、fcitx5、应用）：跑 Cargo 报出的构建而非 target 里的旧程序，应用握手前退出即报其退出码与错误（只在 Linux）
tests/scripts/wayland-clipboard.sh  无头 sway（无 Xwayland，X11 剪贴板为空）里与 wl-copy、wl-paste 互相复制粘贴文字、HTML、PNG（容器内构建与运行，缺 docker 时 SKIP）
tests/scripts/linux-glibc.sh     Linux 的应用、worker 与引擎要求的 glibc 不高于 2.28，GLIBCXX、CXXABI 不高于 GCC 8（AlmaLinux 8，即发布的构建容器），读版本需求表，`GLIBC_ABI_DT_RELR` 这类 ABI 标记也拒，缺 readelf 即失败、不跳过；ci.sh 在 Linux 打包后于构建容器里调用，不过即不上传
tests/scripts/linux-glibc-rules.sh  linux-glibc.sh 对 glibc 2.30、2.36 的符号与紧凑重定位（`GLIBC_ABI_DT_RELR`）报错，PATH 里没有 readelf 也报错，只要 2.2.5 的通过（现编的 ELF，只在 Linux）
tests/scripts/linux-bundle-rules.sh  bundle.sh 只在三份内核逐文件相同时才合成一份（ElyShow 多出的模板与各自的内核编号除外，合成的那份编号即其本身的）：一份不同、或有一份读不了（悬空链接）都失败且不出包；合成的 AppImage 只含这一份内核、各应用的入口与 apps.tsv，包的卸前脚本在每个用户管理器里跑三个应用的 `engine stop` 再停 `ely-engine@*`，一个停不下即退出码 1、不停单元，管理器不在即跳过（假的 systemctl 与 systemd-run，缺用户管理器时 SKIP），并写出 `ely-office` 与七个旧应用的更新清单（假的包目录与记录调用的 nfpm，只在 Linux）
tests/scripts/linux-apprun.sh  合成 AppImage 的 AppRun（pr.yml 跑，有 SKIP 即败）：首个参数或文件名定应用，否则起选择窗口；菜单项的 Exec 引号转义、随文件移动改写；内核按编号、worker 按散列各只解出一次；选择窗口带着文件；32 个同时启动都起来（有早先 AppImage 的旧单元时也是）；`gio launch` 起得了路径含反斜杠、引号、`$`、反引号、`%` 的菜单项（Exec 经 `/usr/bin/env`）；引擎单元叫 `ely-engine-image@`、从不用包的名字，装了包即不起（`ConditionPathExists`），早先 AppImage 写在包的名字下的单元与其链接删掉、用户自己写的不动（判据与 Rust 同用 `tests/fixtures/engine-units` 的样本），以 `systemd --test` 空跑核对包的名字解析到包的文件（不起任何单元）；引擎单元同样转义、登录要三个文档应用的实例，单元不变不重载，缺了的链接下次补上并重载，`systemd --test` 空跑读出单元的命令行与引号转义后的路径一致；不连用户自己的 systemd（缺 /usr/lib/systemd/systemd 时 SKIP 空跑）（假的 AppDir，只在 Linux，缺 gio 时 SKIP）
tests/scripts/fetch-fonts-rules.sh  fetch-fonts.sh 对假上游（file:// 地址）：取单个文件、从 zip 取成员，再跑一次什么也不取；缓存的上游原件坏了即重取；字体散列不符、包里没有该成员、上游原件散列不符、上游不在都失败、点名，不留半成品与坏原件（三端可跑，pr.yml 跑）
tests/scripts/kernel-id-rules.sh  kernel-id.sh：内容相同编号相同，改一个文件或改一个链接指向即换编号，编号文件本身不计，名字不是 ely-kernel-id 即拒；一个文件读不出、一个链接读不出、内核为空、内核目录不在、标准输出写不进，都失败且不留编号与半成品（旧的也删；PATH 里的替身；Windows 用真链接）（三端可跑）；内核里有构建会裁掉的扩展（别的词典、dict-en 的 Lightproof.py）即拒、点名、不留编号，dict-en 本身照算
tests/scripts/cargo-fork.sh    装机脚本认哪个 huacnlee/cargo：钉住的那版与更新的留着，较旧的、标准 Cargo 换掉；Windows 下载的与 Linux 编的同版
tests/scripts/container-rules.sh  `packaging/linux/container.sh`：别的系统进 Docker，AlmaLinux 8 里就地跑且不带调用者的其他设置，命令失败即失败；`doctor.sh` 也只在别的系统上要 Docker（假 docker；就地一半以用户命名空间换 `/etc/os-release`，不许建命名空间即 SKIP 这一半；只在 Linux）
tests/scripts/licenses.sh       随包的许可：依赖子目录里的许可原文也收（它的测试与例子除外），字体没有许可原文即打包失败；组件库的字体与图标都在内；`packaging/linux/lib-licenses.sh` 给 linuxdeploy 带进的每个库取所属系统包的原文，系统包没带的用 `packaging/licenses/linux` 里同版本的那份，都没有即失败；`pr.yml` 跑它
tests/scripts/elfs-rules.sh      `packaging/linux/elfs.sh`（package.sh 调用）只放行指向包内的 `$ORIGIN` 路径：首尾换行、绝对路径、出包、空项与带符号的 ELF 皆拒，报出包外所需的库（现编的 ELF，须 patchelf，在 container.sh 里跑）
tests/scripts/winget.sh        winget.sh 按假发布只写出 `ZacharyZhang.ElyOffice` 一份，地址、散列、卸载键照安装程序，许可含首批各应用的，`winget validate` 通过（无 winget 时 SKIP），版本不符、只有 0.1.16 的每应用清单即拒
tests/scripts/aur.sh           aur.sh 对假发布（file:// 地址）：PKGBUILD 与 .SRCINFO 的版本、拆开的许可、依赖、conflicts、指向 GitHub 发布的源与整包散列照包，安装脚本即包内的 .INSTALL，PKGBUILD 能被 bash 解析；版本不符、单个应用的包、未知选项即拒（无 zstd 时 SKIP，pr.yml 跑）
tests/scripts/nix.sh           nix.sh 按假清单写出、拒绝版本不符的清单；有本树的 AppImage 时，nixos/nix 容器里入库的 flake 只给 `ely-office` 一个包、其许可是表的并集、ElyMark 在 Xvfb 下画出（缺 AppImage 或 docker 时 SKIP 容器部分）
tests/scripts/ci-share.sh        ci.sh 只经指向 ELY_SHARE 的链接用共享引擎：自建目录、指向别处或目标带换行的链接即拒绝；补丁序列核不过，或设了 `ELY_LO_APP`、`ELY_LO_DIR`，即停、到不了打包；Linux 上 `engines/openssl/glibc` 与容器的 glibc 相符才跑 release-tests.sh，不符或无记录即停在它之前并给容器重建命令
tests/scripts/lo-series.sh       `apply-lo-patches.sh --check`：三个补丁的假序列上（C 与 en_US.UTF-8 各跑一遍，后者排序同 C 时只跑 C），带全者过；缺补丁的拒并点名所缺、不改树；不在钉住提交上、改过的树、序列之外的文件有残留改动的树皆拒（不带 --check 时也拒，不改树）；检出过滤器会自己加上的改动也算改动；调用者的散列格式不影响；git 半途失败即停、不打补丁；不带 --check 照常补齐（不需引擎）
tests/scripts/waits.py           测试里的 `thread::sleep`（测试文件、测试代码以 `mod x;` 引入的文件、`#[cfg(test)]` 模块与 `#[test]` 函数）：在轮询某个条件的循环里（`while`、`loop`、`.any(`，或以自己的 `break`、`return` 出来的 `for _ in`），或上一行、所在循环的上一行以注释写明这段时间代表什么；字符串、字符与注释里的字不算代码（check.sh 调用）
tests/scripts/guides.py          入库代码不用 `on_window_should_close`（关窗询问经 `shell::guard_close`）；`clippy.toml` 禁七个自起 gpui 应用的入口，`#[allow(clippy::disallowed_methods)]` 只许在 `ely-ui` 的 run.rs、pick.rs 与 tests/startup_panic.rs；`packaging/types.tsv` 不含 LibreOffice（check.sh 调用）
tests/scripts/attribution.py     标准输入里的提交信息不得有署名行（`Co-Authored-By:`、`Generated with`、🤖 开头），`pr.yml` 以比较 API 取推送或 PR 的提交
tests/scripts/agent-text-rules.sh agent-text.py 对样例记录：本仓库、worktree、相对路径的 Read 归档，别的仓库与 .work 下的副本不归档，带前缀的 Bash 与 PowerShell 点名计入，`.md/child` 不算；归类表的行段越过文件末尾即被 `--check` 拒
tests/scripts/guides-rules.sh    guides.py 与 attribution.py 对每条破坏规则的样例即败（含应用里的 allow 旁路、clippy.toml 少一个入口、空的提交信息），正常提交信息通过
tests/scripts/banners.py         入库 Rust 代码里的 `Banner::new` 只许 ElyDoc 的 `doc-fonts` 一处，按调用计数，多一处（含第二个 `doc-fonts`）或不带名字即败，`::` 与括号两边可有空白、换行（check.sh 调用）
tests/scripts/release-gate.sh    发布的门的规则：更新日志只许新功能与修复两节；`docs/releases/<版本>.md` 里 `[~]` 的数目须与进度表相符，距上一版不足七天须写原因（`scripts/release-gate.py`）；本系统须有这一版的基准记录与安装后首次打开的记录（`tests/perf/firsts.py`；重启后的不再量，用户 2026-12-24 定），用户 2026-11-20 定的例外（Linux 0.1.17 无安装记录、macOS 与 Linux 0.1.17 沿用 0.1.16 的基准记录）与 2026-11-26 定的（0.1.18 三端沿用上一份全量基准记录，由 `tests/perf/test_baseline.py` 核对）只照字面放行，基准记录带 `void` 即拒，较上一份慢过三成且多出 10 毫秒的各项须写原因（`tests/perf/baseline.py`）（pr.yml 调用）；间隔一行须与说明日期之差相符（数与版本错、无理由、说两次、七天以上仍写、前无发布皆拒）
tests/scripts/records.py         TASKS、BUGS、BugList、decisions 引用的库内文件都在，否则标“（已移除）”；引用 .work/ 须标“（本机，未入库）”；`[x]` 而自己末轮审查是 FAIL 的条目，行里须写明“某编号 复审通过”且那个编号末轮是 PASS；TASKS、BUGS 里 `[x]` 的条目写到自己的某一轮（“第 N 轮 PASS”“RN FAIL”“rN ok”）即须有入库的 `tasks/reviews/<编号>-rN.md`，行里注明“无审查记录”的除外（归属照同一分句里最后点名的编号）（pr.yml 调用）
tests/scripts/test-map-check.py  `test-map.py --check` 的比较：内容相同过，少一行、换成 CRLF、文件不在皆不过；verify 的 `staged`：在 `target/` 下的临时仓库里，索引少一行而工作文件对、工作文件有未暂存的改动、文件未被跟踪皆不过，且不改工作文件；不碰真实的 `docs/test-map.md` 与索引
tests/scripts/share-check-rules.sh  share-check.sh 对假的内核树（替身的配置与补丁核对）：完整的过并报内核编号；缺 `.git`、`config_host.mk`、`workdir`、内核编号、版本文件，编号为空、厂商名不符（不打印那个名字）或另有一行厂商名、配置在别处或补丁序列不齐皆拒；配置与序列的核对都须调到，并给重建命令（三端可跑，pr.yml 跑）
tests/scripts/release-window-rules.sh  release-window.sh 只放行纽约时间 02:30 至 08:59，release.yml 的两个任务都在 ci.sh 前调它
tests/scripts/release-tests-env.sh  release-tests.sh 对替身 cargo：调用方设的 `SSH_ASKPASS`、`GIT_ASKPASS` 不传给 cargo test（三端可跑，pr.yml 跑）
tests/scripts/verify-env.py      verify 的测试一步以替身 cargo 跑：调用方设的 `PKG_CONFIG_PATH`、`ELY_GIT`、`RUST_TEST_THREADS` 原样传给每次 cargo；每次 cargo 收到 `CARGO_BUILD_GC_MAX_SIZE=none` 与 `CARGO_SHARE_WORKSPACE_UNITS=0`，不收到 `CARGO_BUILD_GC_ENABLED`；调用方设的 `CARGO_BUILD_GC_MAX_SIZE` 原样传下；调用方设 `ELY_REQUIRE_ENGINES=0` 时 cargo test 收到的仍是 1；调用方设的 `SSH_ASKPASS`、`GIT_ASKPASS` 不传给 cargo；verify 的 panics 一步让 panics.py 的 clippy 收到同样的 `CARGO_BUILD_GC_MAX_SIZE`、`CARGO_SHARE_WORKSPACE_UNITS` 与 `CARGO_BUILD_JOBS`（19 与核数中较小的）（替身之后 panics.py 找不到 git 而报错，此例只看 clippy 收到的环境）；ely-pdf-worker 建不出即本步失败并点名，不跑测试；verify 的脚本步骤收到 `PYTHONUTF8=1`（调用方设 0 也是），其余环境原样；cargo 报 “could not execute process” 时，verify 只取其后 “Caused by:” 块里的原因（三例：cargo 的两段格式、夹着别的测试的 Running 行、无原因）；每例自设 `ELY_GIT`、清掉两个 worker 路径、`ELY_LOK_DIR` 与 `ELY_REQUIRE_ENGINES`，替身只记参数与断言用的变量；另以真的 ElyPDF 跑 run 一步，调用方设 `ELY_LOG=warn` 时仍须通过（verify 调用）
tests/scripts/pr-steps.py      `scripts/pr-steps.py` 跑到 `pr.yml` 的每条命令，遇认不得的即停（`pr.yml` 跑）
tests/scripts/workflows.py       release.yml 恰为 macos、macos-intel 两个任务，publish.yml 只许手动触发、只有一个在签名 Mac 上的任务、输入不进脚本正文、检出不与发布任务共用、恰以一行调 upload.sh（各带反例），都在自托管机器上，互不等待，提到 ci.sh 的行都整行等于该任务的那条调用（注释、echo、另加一条即败）；ci.sh 先跑 release-tests.sh 再打包；pr.yml 托管的恰为 checks 与 verify 两个任务，另两个是 main-linux、main-windows，verify 的 runs-on 为 `${{ matrix.os }}`、矩阵只有 os 一键，main 的 push 只剩 macos-15，其余恰为 ubuntu-24.04、windows-2025、macos-15（include、exclude 即败），不跑的任务不得叫检查的名字，提到 verify.py 的行都是直接调用（注释、echo 即败），checks 的 runs-on 恰为 ubuntu-24.04、提到 `cargo test` 的行都整行等于以 `tests/engine-crates.txt` 生成排除项的那条命令（注释、echo、另加固定名单即败）、以整行的 `[sudo] apt-get install` 装齐 README 的库、严格模式、panic 数比基线提交（提到 panics.py 的行都整行等于取基线后跑它的那条命令；各带反例）；pr.yml 只有本仓库 main 的 push 能上自有机、Linux 之后才 Windows、只读、没有机密，PR 与手动的全在托管机（各带反例，`pr.yml` 跑）
tests/scripts/pr-passed-rules.sh   pr-passed.sh 对假的运行记录：main 的 push 通过、重跑后通过、自有机没跑成而手动那遍通过的放行；push 失败过、超时、缺项、跳过、别的分支或提交、手动比错基线的都拒（pr.yml 跑）
tests/scripts/lo-tarballs.sh     `packaging/lo-tarballs.tsv` 的散列与 `download.lst` 一致、地址是 LibreOffice 的镜像、本机构建所取都在其中（Windows 经 Cygwin）
tests/scripts/source-rules.sh    source.sh 把已取与下载的外部库、随内核字体的上游原件（同一包只取一次，已在 engines/fonts/.upstream 的不再取）按内容打包，散列不符或取不到即失败、不出包；源文件的时间变了，重跑仍逐字节相同（假 curl）
tests/scripts/mac-ready-rules.sh  mac-ready.sh 对替身（`system_profiler`、`xcrun`）：都正常即过；凭据读不到即败并转述 notarytool 的原话与出路；音频 60 秒不答时 20 秒内败并说明，音频报错时转述其退出码与原话（PATH 里的替身，有 python3 即可跑）
tests/scripts/ci-upload.sh       ci.sh 与 upload.sh：本机或构建容器的 cargo 不是 huacnlee/cargo 即不建也不传；测试的门建好 worker 后点名它们再跑测试，测试失败即一个不传，Linux 的包过不了 glibc 的上限也不传，Mac 没准备好（`mac-ready.sh` 失败）即不建也不传；兼容清单、发布说明、基准记录三道门任一失败即不建也不传；该提交的 `pr.yml` 未通过时 macOS 不建、Linux 不传；Linux 不带令牌与种子构建，取回的包被改、缺件、`SHA256SUMS` 与日志的散列不符、名字带路径、首行是别的端或别的提交、清单是别的平台，即一个不传；Linux 设了令牌、种子、`RUSTFLAGS`、`RUSTUP_TOOLCHAIN` 或放行之外的 `ELY_*`、`CARGO_*` 即不建；构建、测试、打包与编译签名程序都读不到令牌与种子；Linux 另传装全部应用的 `ely-office` 包；发布只建一次且为草稿；发布列表任一页读不到、同标签有两份、已公开、上传前被公开或建出的不是列表里那份，即不另建也不传；macOS 建源码包而不上传，Linux 上传，已发布的文件从不删也不换：同字节的重跑一个不传，同名而字节不同或半传的即失败且一个不传；标签指别的提交、检出在发布中被移、清单的版本或标签不是本次的，即不建发布也不传（假的 GitHub API，在 Linux 或 WSL 运行）
tests/scripts/linux-packages.sh  `ely-office` 的 deb、rpm、Arch 包在干净的 Debian 11、Ubuntu 26.04、Fedora 44、Arch 容器里装上，每个 ELF 都找得到库；顶替先装的 0.1.15 ElyTree 单包，ElyDoc 的内核是共用的那一份；登录启用三个引擎实例的链接，重装后仍在，卸载后删去
tests/scripts/linux-pins.sh      Linux 打包工具（appimagetool、linuxdeploy、运行时、nfpm）的下载与钉的散列相符
tests/scripts/linux-installed.sh installed|appimage  Hyprland 上装好的首批七个应用或合成的 AppImage（应用名作首个参数）：一个窗口、随 Omarchy（Catppuccin）、读出页面文字（PDF、Markdown 经各自引擎），ElyTree 随换主题到 Latte（grim 按窗口截取）
tests/scripts/linux-distros.sh   `ely-office` 的 deb 在 Ubuntu 26.04、rpm 在 Fedora 44 容器里装上，各应用在 Xvfb（Mesa 软件 Vulkan）下画出窗口、随 Omarchy、读出页面文字（与 linux-installed.sh 共用 linux-common.sh）
cargo test -p ely-show --test compose  切换半程帧经 Metal 取像素（主线程，仅 macOS）
tests/scripts/*.sh *.py        脚本测试（缺工具时报 SKIP）
tests/scripts/icons.sh         八个图标齐全、未过期，macOS 为 squircle，其余无底形；除 ElyTree 外六个 macOS 文档图标（`<slug>-document.icns`）齐全、不旧于母版、各尺寸与母版相符，是白纸
tests/scripts/release-macos.sh dist 里的 `.pkg` 有七个应用的选项、跟随三个文档应用的隐藏内核、无可重定位的部分，登录项合法且 `AbandonProcessGroup` 为真、`ely-login` 可执行，内核装前先停引擎，更新清单的散列即此包，设了 ELY_INSTALLER_IDENTITY 即核其签名；dist/Kernel 有编号、无图库、要求的系统不高于 14.0；首批七个 .app 不带内核，以访达的方式打开文件（启动与运行中，ElyMail 打开 .eml），worker 取自包内的辅助包且持其自己的 `.engine` 包标识、内核取自 dist/Kernel，带齐许可，除辅助包（不声明文件与链接）外不含系统会登记的内嵌包，每个二进制要求的系统不高于应用所写，可执行文件的 `@rpath` 依赖都在包内；源码包齐全
tests/engines/*.sh             引擎探测（LOK、MuPDF）；LOK 探测本构建的内核，不挂载官方镜像
tests/scripts/lo-unregistered.sh  “打开方式”里没有 LibreOffice，构建出的包不声明任何文件类型
tests/scripts/lokview.sh       真窗口里的 LokView：输入法、键入、点击、拖动，AX 树里的段落文本；ELY_CLIPBOARD_TEST=1 再测复制粘贴（会覆盖系统剪贴板）
tests/scripts/doc-shell.sh     真窗口 ElyDoc：空白标签进 AX 树，启动后 Cmd+N 打开新建对话框（需辅助功能权限）
tests/scripts/doc-props.sh     真窗口 ElyDoc 属性栏：段前段后连续键入、回车、失焦，读 AX 值与命令数（需辅助功能权限）
tests/scripts/doc-review.sh    真窗口 ElyDoc：无日期的批注逐条写明作者与原因（AX 可读），多条时批注与修订列表仍在窗口内（需辅助功能权限）
tests/scripts/edge-peek.py     真窗口 ElyDoc，右侧栏收起：指针移到靠边细条即浮出，自细条直接离窗即收，回到离开的那一像素再浮出，再离窗再收（看日志的 `layout: edge panel shown`、`hidden`）；Windows 指针经 drive.ps1 `hover` 与 `park`（SetCursorPos），Linux 经 linux.sh 的 Xvfb（XTest，atspi.py `hover`）；macOS SKIP（本脚本没有 macOS 的指针驱动）；真输入，须桌面空闲
tests/scripts/theme.sh         真窗口 ElyTable 以深、浅两种外观启动，截窗口量网格亮度（需屏幕录制权限）
tests/scripts/lag.sh ely-doc   真窗口键入，从调试日志算输入落地、图块、按键到新图块的分位数（需辅助功能权限）；ELY_LAG_LOG=路径 留下日志
tests/scripts/pdf-idle.sh      真窗口 ElyPDF 无文件启动时无 worker 子进程
tests/scripts/build-deps.sh      干净的 Ubuntu 24.04、Fedora 44、Arch 容器只照 README 的 Linux 行安装：doctor.sh 装前报缺、装后整体通过、移走 make 即报缺，`ely-mail-engine`、整个工作区与官网建得成（缺 docker 时 SKIP）
tests/scripts/doctor-rules.sh    doctor.sh 判过旧的工具为失败（替身 node，看退出码）；Cygwin 里跑也找得到其工具；Windows 上照 gpui 构建脚本的次序找 fxc：`GPUI_FXC_PATH`、PATH、SDK 注册表，皆无即报缺（替身 reg，各例自去调用者 PATH 里的 fxc）
tests/scripts/mac-bash-rules.sh  macOS 上 ci.sh 在 bash 3.2 下不做事即失败、在 bash 5 下照常往下；doctor.sh 判 PATH 里的 bash 3.2 为过旧、5.3 照过，Intel 用的 bash 只认在 Rosetta 下跑得起的 bash 5（arm64 的即缺；只在 macOS）
tests/scripts/check-rules.sh    check.sh 只数代码文件（末行无 LF 也计）、报出超长文件全名、30001 字节的 AGENTS.md 即败、`doc-fonts` 之外多一条横幅即败并点名、注释与行尾的失败也使其失败；根不在 git 检出里、不是检出的顶层（别的检出里被忽略的或被跟踪的子文件夹）、或检出一个文件也不跟踪（刚 `git init` 的）时，各以一句点明原因即败；真的 `git clone` 出来的检出则通过、规则都跑
tests/scripts/comments-rules.sh  comments.py 对长注释与跨行注释报错（含 JS、HTML 及其脚本、HTML 的假注释，SVG、MathML 里的脚本照 Chromium 不当代码，Python 行尾注释与文档字符串），字符串里的 # 不算，相邻的行尾注释不算跨行，未入库与 vendor 的文件不查
tests/scripts/rpath-rules.sh     rpath.sh（release-macos.sh 逐个调用）对找不到或在包外（含 `..` 与链接）的 `@rpath` 依赖、otool 读不出的文件报错（替身 otool，任意系统可跑）
tests/scripts/bad-settings.sh  通用设置读不出时 ElyDoc 照样启动，文件不被覆盖
tests/scripts/windows-headless-start.sh  无可见桌面（服务、SSH 登录）时 ElyDoc 只记一条启动错误、不弹对话框、以 1 退出（启动失败的对话框在自己的线程，不在 gpui 借用中跑消息循环）；有可见桌面时窗口照开即 SKIP（非 Windows 时 SKIP）
tests/scripts/table-cli.sh     开着 ElyTable 与一个工作簿，另一进程经 `ely-table cell` 列出、读、写（公式）、保存，经 `range` 由标准输入写入 TSV 区域再读回 JSON，大小不符（退 1）与行长不齐（退 2）被拒，经 `sheet`、`rows` 加表、插删行（数据随之移动）再删表，尺寸写错（退 2）与无此表（退 1）被拒，经 `format` 设数字格式、加粗与边框（显示的文字随之变）、未知属性（退 2）与坏的数字格式（退 1）被拒，错误地址与未开的文件被拒；保存答复时读磁盘核对；六万行 xlsx 上保存、写入、再保存交叠，第二次保存答复时写入已在盘上
tests/scripts/doc-cli.sh       开着 ElyDoc 与一个 docx，另一进程经 `ely-doc text` 列出、读正文、替换（含中文）、保存，缺的词、未开的文件与短命令被拒；保存答复时读磁盘核对；再从标准输入追加段落、按样式追加、以 `--json` 读样式、带换行替换，缺的样式被拒；`ely-doc format` 给每处命中设格式与段落样式，缺的词被拒、未知属性退 2；`ely-doc table insert` 从标准输入（TSV，带标题行）插在命中段后、以 JSON 插在文末，缺的词被拒、行不等长退 2；`ely-doc image insert` 把 SVG 插在文末（定宽）与命中段后，缺的图片退 2、非图片被拒且不改文档；`ely-doc formula` 在文末与命中段后插入、按次序列出、按序号改写，缺的序号被拒、空公式与坏序号退 2
tests/scripts/show-cli.sh      开着 ElyShow 与一个 pptx，另一进程经 `ely-show text` 列出、读各页文字、替换（含中文与换行）、按页号设标题与正文（含标准输入）、保存，经 `ely-show notes` 设与读备注，经 `ely-show slide` 列出、加（带版式）、移、复制、删页，经 `ely-show image insert` 按页号放图（带宽度），页号越界、未知版式、未知文本框、缺的图与非图片文件被拒，缺的词、未开的文件与短命令被拒；保存答复时读磁盘核对
tests/scripts/mark-cli.sh      开着 ElyMark 与一个 md，另一进程经 `ely-mark text` 列出、读原文、替换（含中文）、整篇设为标准输入（CRLF 读作 LF）、文末另起一行追加、保存，缺的词、空的追加、未开的文件与短命令被拒；保存答复时读磁盘核对（`CARGO_TARGET_DIR` 设了即取其中的构建）
tests/scripts/lok-workers.sh   上面三个带内核的 `*-cli.sh` 引入：收尾与重启前等应用日志里起过的 LOK worker 都退出（至多 30 秒，超时即败），worker 退出前还在写数据文件夹
tests/scripts/rules.py          根是 git 检出的顶层且跟踪文件；入库代码文件不超 1000 行（末行无 LF 也计）、AGENTS.md 不超 30000 字节；入库文本皆 LF（vendor 照上游字节），新文件按 LF 归一；git 列不出即失败（verify 与 check.sh 调用）
tests/scripts/eol-rules.sh      rules.py 的行尾一项读整条路径：带空格的 vendor 路径照放，vendor 之外的报出全名，git 列不出文件即失败
tests/scripts/mark-build.sh     由不带 engines 与 reference 的 `git archive HEAD` 构建 ElyMark，`ELY_MUPDF_DIR` 指空目录
tests/scripts/worker-rebuild.sh 改了 MuPDF 垫片（只动时间），worker 的构建脚本即重跑
tests/scripts/data-folder.sh   指向文件要求搬动时，ElyMark 启动即把数据搬进所选文件夹、切换并记日志
tests/scripts/one-instance.sh  第二份 ElyDoc 把文件交给第一份后退出，第一份开出它、工作目录不动
tests/scripts/compatibility-rules.sh  `compatibility.py --check` 在兼容清单所写的版本、补丁范围与本构建不符，或上游钉的提交没有名字时失败；重写后通过（只抄脚本所读的文件到临时目录）
tests/scripts/update.sh        装好的 ElyTree 从本机服务的清单下载 `.pkg`、核对散列；取消与只退出不开“安装器”，重新启动即在退出后以 `open -b com.apple.installer` 交出、不自己重开；“安装器”打不开即写说明，下次启动显示并删去（需辅助功能权限）
tests/scripts/update-relay.sh  github.com 连不上（挂载命名空间里把它解析到本机）时，检查更新经官网的转发取到签名的清单，并下载一个安装包、核对所签的散列（Linux；连不上 office.elygpui.com 即 SKIP）
tests/scripts/settings.sh      真窗口：ElyPDF 设置里选深色，ElyTree 即刻变深；作者名写入、不丢外观；ElyTree 拒绝非 Git 程序；设置文件读不出时提示且不覆盖；主窗口重开回到原处（需辅助功能与屏幕录制权限）
tests/scripts/privacy.sh       真窗口 ElyDoc：键入的文字不进日志；worker 的日志进应用日志；设置里的诊断先列出所含内容，导出的文件去掉家目录与姓名、不含正文（需辅助功能权限）
tests/scripts/panels.sh        真窗口 ElyDoc：左侧栏默认不宽于 230、拖动内侧边缘变宽、宽度存入设置、重启后照旧（需辅助功能权限）
tests/scripts/storage.sh       真窗口 ElyMark：设置里的存储列出各类大小，日志当场清空，恢复副本下次启动前清掉，恢复点数写入设置（需辅助功能权限）
tests/scripts/recovery.sh      真窗口 ElyDoc：恢复点、崩溃后副本、连续两次崩溃、只杀引擎后重新打开（需辅助功能权限）
tests/scripts/pdf-recovery.sh  真窗口 ElyPDF：加锁文件的封存恢复点、空闲引擎退出后重开时再问密码（需辅助功能权限）
tests/scripts/autosave.sh      真窗口 ElyDoc：自动保存开关、停手即写、外部改动不覆盖（需辅助功能权限）
tests/scripts/print.sh         真窗口 ElyDoc：打印用文档自己的纸张，取消不动文档（需辅助功能权限）
cargo test -p ely-platform --test print  Windows 经“Microsoft Print to PDF”出作业，核对纸张、方向与页面位置；Linux 起私有会话总线与替身打印门户，核对页面设置、双面、令牌与交出的字节、取消（缺 dbus-daemon 时 SKIP）
tests/scripts/show-fullscreen.sh  真窗口 ElyShow：F5 放映的窗口盖住整块屏幕，按 F5 前看得到的菜单栏与程序坞窗口放映中都不在（看不到菜单栏即 SKIP；需辅助功能与屏幕录制权限）
tests/scripts/show-keys.py     真窗口 ElyShow：F5 放映后右、下、空格、PageDown、N 各进一页，左、上、PageUp、退格、P 各退一页，观众窗口与演讲者视图各一遍，Esc 结束；Windows、macOS 原生（单屏时演讲者视图那半 SKIP）；Linux 两半：X11 经 linux.sh 的 Xvfb（两块屏、无窗口管理器，键经 XTest），Wayland 在当前 Hyprland 里起一个藏在特殊工作区的嵌套 Hyprland（新放映窗口不给初始焦点，加一块无头屏，键经 wtype；不在 Hyprland 里或无 wtype 时这半 SKIP）；键盘真输入，须桌面空闲
tests/scripts/dock-macos.sh      dist 里第一批各 .app 与包外的 target/debug/ely-doc 各启动数次：应用自身是一个程序坞图标、观察期内不退出，子进程从未登记为程序坞应用；带内核的三个应用的 worker 在辅助包里、为 UIElement、图块照出
tests/scripts/dock-rules.sh      dock-macos.sh 对假应用（替身 lsappinfo）：worker 类型张冠李戴、提前退出、查询失败、无用例的应用皆败（只在 macOS）
tests/scripts/windows-setup.sh   统一安装程序对三个假应用：首装都进所选文件夹（带空格与撇号）、只一个卸载项、记下文件夹、去掉单个应用的旧卸载项；升级只装已装的、各在注册表所指处；某个被拒即退出码 2、其后的不装；卸载只列已装的、末个卸下即删卸载项与卸载程序；共用内核：两个文档应用的 `libreoffice` 是指向 `Kernel` 的联接、升级后仍是，应用的安装清单不含内核，卸下一个不伤内核，装完 `Run` 值“Ely Office”指向 `Kernel\ely-login.exe` 并预热；引擎停不下即退出码 2、不动文件，`ely-login` 的失败进其日志；没有文档应用即删内核与 `Run` 值（缺 makensis 时 SKIP；`windows-common.sh` 是三个 Windows 安装测试共用的构建与注册表复原，含 `Run` 键）
tests/scripts/installer-windows.sh  Windows 安装程序的文字：语言恰为应用的八种、英文在先（系统语言不在其中时即用它），每个文字键在每种语言恰一条且非空，用到的键都有文字（不需 makensis）；首批七个替身应用构建出一个安装程序，卸载只删应用自己的数据目录且先问、默认否（缺 makensis 时 SKIP；按 Linux 写，Windows 上路径须转换）
tests/scripts/windows-installer.sh  统一安装程序里的假应用：所选目录原有的文件经两次安装与卸载都在，旧版按注册表清理，文件被占用或程序在运行时什么也不改，写不进时放回旧版；0.1.16 的更新把应用自己的文件夹交给 `/D=`，装回原处（缺 makensis 时 SKIP）
tests/scripts/types.sh         packaging/types.tsv 的文件类型与 URL 方案在 Linux 桌面项、Windows 安装程序与 macOS 的 plist 里一致，macOS 的 UTI 照 MIME 类型、级别为 Alternate，URL 方案从不被接管
tests/scripts/windows-a11y.sh   真窗口 ElyDoc 与 ElyPDF：UI Automation 的 TextPattern 读到段落、插入点与选区（含 emoji），PDF 的页文与拖选（缺引擎时 SKIP）
tests/scripts/linux-a11y.sh     同 windows-a11y.sh，经 AT-SPI 的 Text 接口：ElyDoc 的正文整篇、插入点随段落移动；Xvfb 在容器里，私有 AT-SPI 总线（自己起注册进程），键鼠经 XTest；装了 Orca 时再起真 Orca，由其调试日志核对方向键读出新行、“全文朗读”从插入点读到文末，没装则说明未查（缺 docker、xwininfo、AT-SPI 的 Python 绑定或引擎时 SKIP）
tests/scripts/windows-names.sh  真窗口七个应用：UI Automation 里每个可操作节点与 Tab 停靠点都有名字，Tab 走得到文档、F6 出得去（样本取自 a11y-samples.sh；缺引擎时 SKIP）
tests/scripts/linux-names.sh    同上，并核对报给辅助技术的窗口位置与 X 窗口相符，经 AT-SPI：Xvfb 在容器里经 TCP，应用与私有 D-Bus、AT-SPI 总线在本机（缺 docker、AT-SPI 的 Python 绑定或引擎时 SKIP）
tests/scripts/macos-names.sh    同上，经 macOS 的 AX（VoiceOver 所读，`ax-names.swift`）：应用空闲后才接入，窗口按钮不算（系统自命名），Tab 停靠点至少两个（窗口按钮是原生的）（需辅助功能权限）
tests/scripts/windows-save-as.py  真窗口 ElyDoc：另存为里键入无扩展名的名字即存为 .docx，同名先问再替换（键鼠真输入，须桌面空闲；非 Windows 时 SKIP）
tests/scripts/windows-tab-keys.py  真窗口 ElyDoc 与 ElyShow 各开四份：真鼠标点标签、Ctrl+W、从外面再开一份，每次第一键只落在前台文档（经 `text get` 核对；键鼠真输入，须桌面空闲；非 Windows 时 SKIP）
tests/scripts/windows-table-save-edit.py  真窗口 ElyTable：单元格键入中经命令行保存，编辑不断、其后的键接着输入（公式栏读回），盘上是保存时已输入的格，回车后再存即有全文（键盘真输入，须桌面空闲；非 Windows 时 SKIP）
tests/scripts/windows-table-zoom.py 目录  真窗口 ElyTable：键、状态栏缩放钮（真点击）与 Ctrl+滚轮在 A1 上缩到 67%、125%、400%，首个行列标题是 A、1（UI Automation），截图里网格线量出 A1 与 B2 一般宽高、光标框正落在 A1 的线上，日志的视图起点为 (0, 0)；滚轮在 C7 上时它的角到指针的像素不变；全部报出；截图写入该目录（键鼠真输入，须桌面空闲；非 Windows 时 SKIP）
tests/scripts/windows-start-icons.py  照 `packaging/stage.sh` 的 `ELY_LAUNCHES` 逐个应用建启动器，以打包时同一个 `packaging/windows/start-icon.py` 核对内嵌图标与 `assets/icons/<slug>.ico` 逐字节相同、拿错应用的即不过；不认识的应用建不出，不点名应用时没有图标（非 Windows 时 SKIP）
tests/scripts/windows-types.sh  真安装程序以假类型 `.elyprobe` 写 HKCU：能打开、只在无处理程序时设默认与“新建”、假方案 `elyprobe:` 进“默认应用”而不接管、别的程序的登记与“新建”不动、换了文件夹后旧卸载不删新的、写不进即安装失败（缺 makensis 时 SKIP）
tests/scripts/layout.sh        真窗口：首批七个应用在 640、800、1100 宽下无元素越出窗口左右，留截图（需辅助功能与屏幕录制权限）
tests/perf/test_idle.py          空闲引擎的门对假引擎的判定：CPU、线程进出、计数倒退、内存，Windows 的周期按记录的两倍
tests/perf/test_*.py             pr.yml 以 `unittest discover -p 'test_*.py'` 按名字找全来跑，不手列；都不需引擎，只在 Windows、macOS 跑的实时用例在 Linux 自行跳过
tests/perf/bench.py [--runs N] [--only PERF-..] [--keep 文件] [--redo 项..]  性能基准（PERF-01 至 08），release 构建，结果写 docs/perf；每项的起止（UTC）打在输出里，`--redo` 只重跑点名的项、并回 `--keep` 的记录；三端都自记换页、逐项判，作废的项记入 `void`、非零退出；macOS、Windows 直接跑（驱动 tests/perf/drive.py、drive.ps1，Windows 上不在前台即拒发输入）
tests/perf/judge.py 输出 vmstat [..] [--record R]  Linux：bench 的各项窗口对 `TZ=UTC vmstat -n -t 1` 的记录逐项判换页，几对依次给、同一项以后跑的为准，作废的列为 `void:` 行，`--record` 写进记录的 `void`
tests/office/web_samples.py <resave> <文件夹>  写出三十份由 Ely 内核存出的 DOCX、XLSX、PPTX（各十份），供传到 Office 网页版逐个打开核对（`resave` 即 `cargo build -p ely-lok --example resave` 所建；须设 `ELY_LOK_WORKER`）
tests/perf/load.py [--docs N] [--big-every E] [--rounds R] [--keys K] [--apps ...]  PERF-10 极限负载：Doc、Table、Show、Mark 各开 N 份（默认 100；每十份一份大的，`--big-every 1` 即每份都大，Doc 另有外部链接的，大工作簿含复杂公式与跨工作簿引用；样本由 loadfiles.py 以 Python 写，不经 Office），前台文档空闲时与全部文档（连前台正在打字的那份）同时经命令行编辑时各按键量反馈、帧与主线程停顿，全部保存后读盘核对编辑、按键与链接，结果写 docs/perf/<日期>-<机型>-load-N.md（frames 发行构建；Windows 直接跑，Linux 经 `ELY_PERF_TOOL=load.py tests/perf/linux.sh`）；可用内存低于 12 GB 即停；有人点击或挪动窗口即作废重来，至多三次
tests/perf/extreme.py [--cases ...]  PERF-10 的极端情形，真窗口逐项核对：链接源缺失、源已改（关着与开着）、三份文档切标签时键入与同时编辑、键入中保存、关闭未保存（询问、取消、保存）、编辑中杀掉引擎后从恢复点重开、缩放 25% 至 400% 与滚轮（截图留看）、20 份同时交来再逐个关闭、单个超大文件（500 页 docx、6 万行 xlsx、189 页 pptx、7 MB md）；结果写 docs/perf/<日期>-<机型>-extreme.md（只在 Windows）
tests/perf/bigtable.py 输出 行数 宽 高 jpeg|png inline|anchor|tight [英寸 [cantsplit]]  一张大表格的 DOCX：一列图片一列中文（R14.48 的样本）
tests/perf/linux.sh [参数]      Linux 上的 bench.py：容器里的 Xvfb、私有 AT-SPI 总线（atspi.py）；`ELY_PERF_TOOL` 换成 load.py 或 pdfs.py，`ELY_PERF_DISPLAY` 换显示号（几个应用同时跑时各用一个），`ELY_PERF_SCREENS` 给 Xvfb 几块屏；设 `MALLOC_ARENA_MAX=2`（几十个渲染线程各占一块分区，开关的内存因此久不平）；记录的 GPU 取自各应用日志里选中的适配器
tests/perf/pdfs.py [--docs N]  ElyPDF 同时开 N 份 1000 页的 PDF（默认 20）：翻前台那份、逐个切到其余各份，每份须画出页面，各插入一页空白页、保存并读盘核对，记打开、翻页与内存，结果写 docs/perf/<日期>-<机型>-pdf-load-N.md
tests/perf/pdfscroll.py        ElyPDF 滚轮滚动：图片、文字、矢量三种样本各先匀速、再快甩，上下各一遍，记帧数、超 8.3 ms 的帧、脏到显示的 P95 与最大值及主线程停顿，结果写 docs/perf/<日期>-<机型>-pdf-scroll.md（frames 发行构建；三端都跑，Linux 经 `ELY_PERF_TOOL=pdfscroll.py tests/perf/linux.sh`）
tests/scripts/ooxml.py <用例> <文件>  不经 LibreOffice 读 DOCX、XLSX、PPTX 并按自算的预期核对（往返用例调用）；ooxml_pivot.py 同法核对透视表的标签与标题属性，ooxml_motion.py 核对视频的淡入与触发序列，ooxml_formula.py 核对公式文字，ooxml_word.py 核对 Word 公式（减号、双线体）、目录与标点压缩设置
tests/office/compare.ps1 目录   本机 Microsoft Office 经 COM 写出大而复杂的 DOCX、XLSX、PPTX，Ely 内核打开、写入、另存，新引擎重开核对；Office 读回两份，比内容摘要（文字、公式与重算的值、批注、备注、域的目标、动画，Word 更新域后每页的起始），不符即失败（已知差异钉住前后值；须 ELY_LOK_DIR，只在 Windows）
tests/scripts/deny-rules.sh    deny.sh：列着的重复组过、多余或无着落的 skip 败、去掉的旧版回来败（临时 crate）
tests/scripts/panics-rules.sh  panics.py：调用方不设 `CARGO_CHECK_SHARED_DEPS` 也过（clippy 由它自设），编不过的代码报出编译器的错与位置，列着的过、测试模块与 build.rs 不算、新处、增多、消失、无理由皆败（临时 crate）
tests/scripts/star-history.test.mjs  `node --test` 单测：update-star-history.mjs 的历史校验、当日覆写/追加、单调三次曲线与四张 SVG 生成
cd site && pnpm test && pnpm e2e   官网单测（几何、道路连通；更新日志与 git 的 v* 标签一一对应，每次发布加 `site/changelog/<版本>.md` 并部署；命令行页含各应用 USAGE 的每条命令）与 Playwright 端到端（悬停、聚焦、按压、命中归属）
cd site/video/scenes && npm run verify   发布视频：群像与离场两个渲染器在切场处屏幕角点一致，离场全程各屏播自己的录屏帧（真页面渲染）
```
