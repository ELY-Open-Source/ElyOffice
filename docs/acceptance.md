# 验收核对表

R14.49：2026-10-27 的审计（`OPTIMIZATION.md`（本机，未入库），五十项）逐条的结论，三个新命令行与 ElyMark 的跨段选取。2026-10-30 据提交 8760766 写成，2026-11-06 据 9fcfa05f 补入 R16 加审的结论；状态以 `tasks/TASKS.md` 为准，“过审”是末轮审查 PASS，“已修，末轮后未复审”是三轮用尽、末轮的缺陷已修并有回归测试。

## 五十项

| 编号 | 级 | 问题 | 结论与证据（任务、首个提交、末轮审查） |
| --- | --- | --- | --- |
| A-01 | P1 | PRD 与发布范围矛盾 | R14.1 过审（738dc9e，审查 r1 PASS） |
| A-02 | P0 | `[x]` 语义被违反 | R14.46 过审（18f5029；R16.26 加审 r4 PASS，07402fef） |
| A-03 | P1 | 未通过复审即关闭 | 不修：每条至多三轮是用户定的规则；R14.46 把末轮 FAIL 的 `[x]` 如实改标 |
| A-04 | P0 | BUGS.md 状态陈旧 | R14.46 过审（18f5029；R16.26 加审 r4 PASS，07402fef） |
| A-05 | P2 | 同一问题双重登记 | R14.46 过审（18f5029；R16.26 加审 r4 PASS，07402fef） |
| A-06 | P0 | 验收证据不入库 | R14.47 过审（18f5029，审查 r3 PASS） |
| A-07 | P1 | 结论性文档过期 | R14.8 过审（c17f7df，审查 r3 PASS）；R14.47 过审（18f5029，审查 r3 PASS） |
| A-08 | P2 | 过程文档体积 | 不修：体积不是缺陷，审查按编号找条目 |
| A-09 | P2 | 历史悬空引用 | R14.46 过审（18f5029；R16.26 加审 r4 PASS，07402fef） |
| B-01 | P0 | 没有合并前 CI | R14.44 过审（12a2166；R16.25 加审 r4 PASS，acc22a9f）；main 不设分支保护（用户 2026-10-30 定） |
| B-02 | P0 | 发布不以测试为门 | R14.43 过审（cfcd05e，审查 r2 PASS） |
| B-03 | P0 | 测试静默跳过 | R14.40 过审（c3a0625，审查 r1 PASS） |
| B-04 | P1 | ElyTree 测试依赖随包 Git | R14.28 过审（e16a6de，审查 r2 PASS） |
| B-05 | P2 | 权限测试不兼容 root | R14.12 过审（a2f09a8，审查 r1 PASS） |
| B-06 | P1 | 构建依赖未写全 | R14.41 过审（d950854；R16.24 加审 r4 PASS，179bb17b） |
| B-07 | P1 | 发布 runner 单点 | R14.43 过审（cfcd05e，审查 r2 PASS）；Linux 任务改上 GitHub 托管机器未做：每次要重建或缓存十余 GB 的内核 |
| B-08 | P2 | 行尾没有约束 | R14.33 过审（fee9074，审查 r3 PASS） |
| B-09 | P2 | 项目规则无自动检查 | R14.34 未过审（0e883f5；R16.21 加审 r4、r5 FAIL 各修，r6 FAIL 五处未修，367ba304；根治须以真 HTML 解析器读） |
| C-01 | P1 | ElyShow 媒体 | R14.17 过审（8ea2251，审查 r2 PASS）；R14.18 过审（e6ee7a2，审查 r2 PASS） |
| C-02 | P1 | ElyPDF 证书信任 | R14.21 未过审（de49701；R16.12 加审 r4–r6 皆 FAIL，r6 之修 3ed9bbca 未审） |
| C-03 | P1 | 自动更新安装 | R14.4 过审（2102edb，审查 r1 PASS） |
| C-04 | P2 | ElyTree 系统集成 | R14.27 过审（1c34485；R16.17 加审 r4 PASS，bb00c3eb） |
| C-05 | P1 | 验证覆盖不对称 | R14.36 过审（af23267，审查 r2 PASS） |
| C-06 | P2 | 会报错的入口仍可见 | R14.27 过审（1c34485；R16.17 加审 r4 PASS，bb00c3eb） |
| D-01 | P0 | 未与 Microsoft Office 交叉核对 | R14.36 过审（af23267，审查 r2 PASS）；与 Microsoft Office 的交叉核对未做：没有 Office |
| D-02 | P0 | 保存时静默丢数据 | R14.20 过审（88a7055，审查 r3 PASS）；R14.37 过审（2bb2a5a；R16.22 加审 r4 PASS，0f9e2b0c） |
| D-03 | P1 | ElyMail 不能成为默认邮件程序 | R14.23 过审（52dd148，审查 r3 PASS） |
| D-04 | P1 | ElyMail 不在窗口测试中 | R14.45 过审（b2320dd，审查 r3 PASS） |
| D-05 | P2 | Gmail 依赖应用专用密码 | R14.24 过审（ddcd63e，审查 r2 PASS） |
| D-06 | P1 | 用户提出的问题长期未修 | R14.5 过审（bf6c963，审查 r3 PASS） |
| D-07 | P2 | ElyMail 协议与显示限制 | 不修：四项是兼容清单写明的限制，无用户反馈 |
| D-08 | P2 | ElyAgent 占位 | 不修：ElyAgent 属第二批，发布按批次排除 |
| E-01 | P1 | 应用之间的编译耦合 | R14.32 过审（ddf394c，审查 r3 PASS） |
| E-02 | P0 | vendor 的 gpui 无记录且阻塞升级 | 不修：vendor 首个提交为原样、其后每个修补一个提交即记录，修补已随 0.3.10 移过（R14.5a）；向 Zed 提交属对外动作 |
| E-03 | P1 | 上游补丁的维护负担 | 不修：补丁头部的上游状态不改行为，改补丁即改引擎的键、三台机器重建内核 |
| E-04 | P1 | 依赖治理 | R14.35 过审（6ba0b26，审查 r2 PASS） |
| E-05 | P1 | 更新通道写死 | R14.2 过审（56c2c43，审查 r1 PASS） |
| E-06 | P2 | 官网与产品同仓 | 不修：官网同仓是目录约定，拆仓库属对外动作 |
| F-01 | P0 | 更新包的真实性 | R14.3 过审（66351d4，审查 r2 PASS）；R14.49 过审（22efdb3，审查 r3 PASS）；Windows 安装程序的 Authenticode 签名未做：没有代码签名证书 |
| F-02 | P1 | ElyMark 被 AGPL 传染 | 不修：ElyMark 自身代码仍是 MIT，MuPDF worker 是单独进程，许可字段照实列出随包组件，源码随发行 |
| F-03 | P1 | unsafe 缺说明 | 不修：无 SAFETY 注释不是缺陷，健全与否要逐处审 |
| G-01 | P1 | panic 点 | R14.38 过审（71988f7；R16.23 加审 r4、r5 FAIL 各修，r6 PASS，71e15ae1） |
| G-02 | P1 | 审计出的缺陷积压 | R14.49 过审（22efdb3，审查 r3 PASS） |
| H-01 | P1 | 性能基线过期 | R14.39 过审（c4a0cb8，审查 r3 PASS） |
| H-02 | P1 | ElyMark 内存 | R14.31 过审（ee77c0b，审查 r2 PASS） |
| H-03 | P2 | 性能项覆盖不全 | R14.39 过审（c4a0cb8，审查 r3 PASS） |
| H-04 | P2 | 120 fps 未实测 | R14.39 过审（c4a0cb8，审查 r3 PASS）；120 Hz 未实测：本机显示器最高 75 Hz |
| I-01 | P1 | 文档内容对读屏不可达 | R14.7 过审（2fce780，审查 r2 PASS）；R14.52 过审（3cf3652，审查 r2 PASS）；R14.49 过审（22efdb3，审查 r3 PASS）；VoiceOver 不测（用户 2026-10-30 定）；AT-SPI 的文本读取由 R14.52 实测（`linux-a11y.sh`）；ElyDoc 的正文整篇交出，Orca 从插入点连读到文末（R18.7，`linux-a11y.sh`）；NVDA 的连读未测，表格与演示仍只到当前单元格、当前段落 |
| I-02 | P1 | 无障碍复核范围 | R14.8 过审（c17f7df，审查 r3 PASS）；R14.53 过审（e2929f7；R16.6 加审 r4 PASS，dcfd7e27）；R14.49 过审（22efdb3，审查 r3 PASS）；macOS 七个应用（含 ElyMail）由 R14.53 复核（`macos-names.sh`），修 VoiceOver 焦点总报窗口（gpui-pre-macos）与 ElyMark 的 F6 只在块间走（组件库 63543a0）；三端的名字测试到页面即核 F6 出得去 |
| I-03 | P2 | 国际化缺口 | R14.6 过审（a52d706，审查 r2 PASS） |


## 三个命令行

2026-10-30 在 Windows 上据提交 dfa1b8a 重跑，皆过：开着应用与一个文件，另一进程列出、读、替换（含中文）、保存，保存答复时读磁盘核对；缺的词、未开的文件与短命令被拒。

| 命令 | 任务 | 测试 | 结果 |
| --- | --- | --- | --- |
| `ely-doc text docs\|get\|replace\|save` | R14.15 过审 | `tests/scripts/doc-cli.sh` | 过 |
| `ely-show text docs\|get\|replace\|save` | R14.19 过审 | `tests/scripts/show-cli.sh` | 过 |
| `ely-mark text docs\|get\|replace\|save` | R14.30 过审 | `tests/scripts/mark-cli.sh` | 过 |

## ElyMark 的跨段选取

R14.29（过审：R16.18 加审 r4 PASS，bda2e9a0）：可视模式拖动与 Shift 加上下越出所开的块，所跨的块合成一个原文文本框，复制、删除、键入随之，一步撤销，行内格式逐块施加。修在组件库；2026-10-30 在 pin 9d922a3 上重跑组件库 `ely-documents` 的 `document::tests::span`、`document::tests::format` 与 `blocks::tests::span`，49 个皆过；当时的 pin 01fe68d 推送前组件库全部库测试皆过。

## GitHub issue

| issue | 任务 | 结论 | 测试 |
| --- | --- | --- | --- |
| #49 腾讯文档导出的 docx 永远停在“正在打开” | R14.50 过审（r3 PASS） | 未复现：二十余个变体在 0.1.12 与今日的内核上 1 至 4 秒打开，根因要报告者的文件，用户定暂缓、等其回复。已修“卡住无路可走”：载入过 30 秒，空页或标签之上都出横幅与“停止文档引擎”（写明会关闭全部文档、丢失恢复点之后的改动），停止后载入失败、接上“重新打开文档” | `ely-lok` 的 `client::tests::stop`；ElyDoc 的 `tests::slow`（真窗口里按下两个按钮） |
| #50 ElyTable 自动筛选加搜索 | R14.51 过审（r3 PASS） | 值列表上方加搜索框（有名），按显示的名字、完整大小写折叠（unicase 2.10）；搜索只收窄所见，未见项的勾选照旧，“全部”只作用于所见，无匹配时说明 | `data::dialogs` 单测；`tests::data::the_column_search_narrows_the_list_and_keeps_hidden_ticks`（真窗口里键入、点单项与“全部”） |
| R14.48 23 MB 的大表格 DOCX 打不开 | R14.48 过审（r2 PASS）；用户定：视同已修 | 用户判定与 90 MB 的公开样本同一问题（.docx 名而非 Office 包），载入前查文件头已修；八种真表格样本（`tests/perf/bigtable.py`）在三端 0.1 至 3.6 秒打开；原文件不再等 | `ely-office` 的 `files::tests::a_package_name_over_other_bytes_fails_before_loading` |

## 第二次审计（2026-11-10，二十四项）

审计（`OPTIMIZATION-New.md`（本机，未入库））的 R-01 至 R-12、N-01 至 N-12，任务在 `tasks/TASKS.md` 的 R18。“过审”是末轮审查 PASS（`tasks/reviews/`）。

| 编号 | 级 | 问题 | 任务与结论 |
| --- | --- | --- | --- |
| R-01 | P0 | 与 Microsoft Office 交叉核对 | R18.27 过审（r1）：三十份 Ely 存出的文件在 Office 网页版里以编辑模式打开，无一报修复；R18.42 过审（r2）：另十八份大、怪、极限的文件（400 行带图的表、300 页、10 万行、1000 列、207 张幻灯片、套 12 层的表与 10 层的组合、加密件）全部打开，无一报修复，查出并修好加密件保存后不再加密；桌面版 Office 与内容逐项比对未做 |
| R-02 | P0 | Windows 安装包未签名 | 用户定：不做（等 SignPath） |
| R-03 | P1 | 十一项 `[x]` 末轮是 FAIL | R18.31 过审（r2）：九项本有通过的合并复审，R7.7、R15.11c 改 `[~]`；`records.py` 守住 |
| R-04 | P1 | 过期条目 | R18.31 过审（r2）：六项关闭或改写 |
| R-05 | P1 | 兼容清单落后 | R18.26 过审（r2）：`compatibility.py` 写出版本与补丁范围，不符即发布失败 |
| R-06 | P1 | 未复审的项更多 | R18.32：说明公布 `[~]` 的数目（门 r1 过审；2026-11-20 起写在不公开的 `docs/releases/<版本>.md`，R20.30）；涉及保存、恢复、更新、发信的十一项各补审一轮，全部过审 |
| R-07 | P1 | 证书信任未过审 | R18.19 三轮用尽（`[~]`）：r3 查出的 Unicode 3.2 规范化差异已修；自签名不受信的测试三端都有 |
| R-08 | P1 | 上游补丁 | R18.11 过审（r2）：`patches/UPSTREAM.md` 列出 53 处纯缺陷修复与复现；一个都没交上游（要所有者的账号与贡献协议），验收的“一半有链接”未达 |
| R-09 | P2 | gpui 修改压成一个提交 | R18.23 过审（r2）：`patches/gpui`（已移除） 十三个补丁，`vendor-gpui.sh`（已移除） 由原版重建并逐字节核对 |
| R-10 | P1 | 性能基线过期 | R18.30 三轮用尽（`[!]`）：门的一半过审（r2）；基准进发布的门，缺项与变慢三成都须写原因；两处退步查明并修好一处；ElyTree 的“内存上涨”是 malloc 分区，不是泄漏（`MALLOC_ARENA_MAX=2`）；本机 Linux 全量记录已写（`7937f129`），全部达标；三行按键到帧较 WSL2 下的上一份慢过三成，原因未查明（环境与代码同时变了）；r3 查出 PERF-08 的两处漏报，末轮后已修、未复审 |
| R-11 | P2 | 更新只依赖 github.com | R18.25 过审（r1）：屏蔽 GitHub 后经官网转发检查与下载都成 |
| R-12 | P1 | 读屏只读到当前段落 | R18.7 过审（r3）：ElyDoc 交出正文全部段落，Orca 从插入点连读到文末；表格与演示仍只到当前格、当前段 |
| N-01 | P0 | Windows 内核开着 DDE 服务 | R18.9 过审（r1）：补丁 0107，Windows 实测带补丁过、撤补丁败 |
| N-02 | P1 | 发布节奏 | R18.33 过审（r2）：间隔不足七天须写原因（2026-11-20 起写在 `docs/releases/<版本>.md`，R20.30），首行缺日期即败 |
| N-03 | P1 | CI 是事后检查 | R18.33 过审（r2）：标签所在提交的 `pr.yml` 未成功即不建不传 |
| N-04 | P1 | 六种语言无母语者校对 | R18.6 过审（r2）：标“预览”，会造成数据后果的文案逐条对照 LibreOffice 译文；母语者校对仍无，如实写“无” |
| N-05 | P1 | glibc 三处不一致 | R18.2 过审（r2） |
| N-06 | P2 | R 宏以用户权限运行 | R18.14 过审（r1）：首次运行与载入 `.R` 后必先警告 |
| N-07 | P1 | 切标签等恢复点 | R18.8 过审（r3）：补丁 0114 至 0123；Windows 三份切换里 ElyShow 出图 P95 27 毫秒（验收要不过 100），恢复点最长间隔 44 毫秒；ElyShow 27 键里 1 键过 100 毫秒（一次进入文本编辑的回车 584 毫秒，原因未查明）；早先一次运行 ElyShow 一份文件少存了 9 个键，原因未查明 |
| N-08 | P2 | 内核补丁的日志不存在 | R18.10 过审（r3） |
| N-09 | P2 | 不稳定的测试 | R18.15 过审（r1，连接线拖动两处根因）；R18.34 三轮用尽（`[!]`）：等待写明所等（`waits.py`），三轮各查出检查的漏判（范围、出口归属、闭包与字符串），末轮的三处已修、未复审；Mac 十次查出一处内核崩溃（补丁 0119）、一处错序（0120）、worker 激活策略与两个只等时间的测试，已修；`d972b376` 上 Mac 十次全过；其后两端再跑，查出缩进、换屏两个测试丢掉事件与导航窗格漏读大纲（应用的缺陷），已修；`4377e68e` 上发布测试 Linux、Mac 各连跑十次全过（每次 2478、2445 项） |
| N-10 | P2 | 无 IPv6 即失败 | R18.21 过审（r1） |
| N-11 | P2 | crate 重名 | R18.22 外部阻塞（`[!]`）：另一方是组件库已发布的包，改名要所有者的 crates.io 账号；现用 `-p ely-files@0.1` |
| N-12 | P2 | 过程文档膨胀 | R18.24 过审（r2）：`agents.md` 不过 30000 字节 |

同批的议题与两项实测：

| 项 | 任务与结论 |
| --- | --- |
| #75 拖文件进窗口即打开 | R18.5 过审（r2） |
| #76 首行缩进按字符 | R18.12 过审（r3）：补丁 0109 |
| #77、#42 合集包与体积 | R18.3 过审（r3） |
| #79 XLSX 打开慢 | R18.13 过审（r1）：文件本身不慢，慢在内核冷启动；启动自检改用本应用的类型，少读 28 MB |
| #80 ElyPDF 新建无反应 | R18.17 过审（r2） |
| #81 图片拖进 ElyDoc | R18.36 过审（r1） |
| #82 装着的字体报“本机缺少字体” | R18.39：补丁 0124，字体按任一语言的家族名找到（思源宋体即 Source Han Serif SC）；Mac、Windows 上新测试撤补丁败、带补丁过（含带脚本后缀的名字），Linux 上 fontconfig 两名皆认；过审（r3） |
| #48 ElyMail 未译的按钮 | R18.20 过审（r2） |
| #73、#74 | R18.18 过审（r1）：0.1.14 起已修，已关闭 |
| #14 换版式后的灰色箭头 | R18.16 阻塞（`[!]`）：照步骤复现不出，等报告者的截图或文件 |
| #16 WinGet、#37 Windows arm64 | R18.4 外部阻塞（`[!]`）：七个提交等微软人工审核；无 arm64 的 Windows 可验 |
| 极限测试（五个应用各 20 份大文件同时开着并编辑） | R18.28 过审（r2）：无崩溃、无互锁、键与改动全部读回；命令行忙时 Doc 7/30、Table 3/30、Show 14/30 个键过 100 毫秒 |
| 人与命令行同时改一份文件 | R18.29 过审（r3）：Doc、Table、Show、Mark 各一轮，两边的改动都在；查出的丢键与撤销次序已修 |
| 双击文件先出透明窗口、再等很久（用户报） | R18.37 过审（r2）：worker 进程改在自己的线程上起，Windows 实测窗口 104 毫秒即画出；余下的长等是内核冷读与 Defender 扫描，根治要签名（R-02 暂缓）；三端实测见下一行 |
| 启动画面（用户要求，照 Word） | R18.41 过审（r3）：三端实测首帧 Linux 0.2、macOS 0.2 至 0.3 秒（刚建好后首次 0.7）；Windows 的空白在程序代码之前，是 Defender 扫描新的可执行文件（40 MB 约 2 秒）。新包 `ely-start`（370 KB）：Windows 的“打开”经它；直接起它，启动画面 115 至 191 毫秒出现，应用首帧后 10 至 25 毫秒换下；经系统的“打开”，新类型、新文件第一次 1521 毫秒出现（多出的约 1.3 秒在系统起它之前，原因未查明），再开 84 与 115 毫秒；装好的完整安装包上未双击核对（测试机建不出安装包）；macOS、Linux 不加 |
| 测试在临时目录留下内核配置 | R18.40 过审（r2）：worker 活得比测试的临时目录久，退出时重建配置目录；改为先关 worker 再删目录。Linux、Mac 的发布测试（2482、2449 项）新添 0 个；Windows 只跑了 ely-lok、ely-office、ely-doc 三个包（487、24、135 项），新添 0 个 |
| 官网与旧视频工程的依赖告警 | R18.43 过审（r2）：undici、fast-uri、zod 钉到修复版，GitHub 的 13 个告警全部关闭 |
| 外部 PR #70、#71、#72 与组件库 #13、#14 | R18.38：五个都已合并并答复（作者保留）；#70、#72、组件库 #14 过审（r1），#71 与组件库 #13 过审（r2）；合并前后量了 ElyTree 的历史首屏与搜索，P50 不变 |
| 内核测试与负载下查出的问题 | 补丁 0118（PPTX 导入多加的撤销锁，导出时版式临时页记成“删除幻灯片”，撤销一次多出一页）、0119（Mac 上 PDF 导出给已销毁的焦点窗口加等待光标而崩溃）、0120（选中文本框后第一个键异步进入编辑，排在后面的键先到）、0121（恢复点记下未检查输入的各段时长）、0122（并记下最长间隔两端的位置）、0123（PPTX 恢复点在母版比对、形状、图片处查输入，本机最长间隔 46 → 3 毫秒）；macOS worker 以“常规”激活策略起来时改为转附属；`zbus` 日志默认只记警告 |

## 未完成

| 任务 | 状态 | 缘由 |
| --- | --- | --- |
| D-01 与 Microsoft Office 交叉核对 | 已做（网页版，2026-11-10 至 11，R18.27、R18.42）：三十份 Ely 存出的 DOCX、XLSX、PPTX 与十八份大、怪、极限的文件在 Office 网页版里全部打开，无一报修复 | `docs/compatibility.md` 的“与 Microsoft Office 的交叉核对”；桌面版 Office 与内容逐项比对未做 |
| F-01 Windows 安装程序的 Authenticode 签名 | 用户定：暂缓 | 没有代码签名证书；已申请 SignPath Foundation，批下后再接 |
| H-04 120 Hz 实测 | 用户定：不做 | 本机显示器最高 75 Hz |
| B-07 Linux 发布任务上 GitHub 托管机器 | 用户定：不做 | Linux 照旧在 WSL 里构建、在 Omarchy 上实测；每次上托管机器要重建或缓存十余 GB 的内核；Linux 任务已不等 Windows |

## R15 议题、流畅与多语言

R15.24：R15 的九十条逐条核对，2026-11-19 据 b72d8e35 写成，读每条的全文与其各轮审查。“过审”即 `tasks/TASKS.md` 里为 `[x]` 且末轮审查 PASS（R15.66、R15.70 由 R18.8、R18.9 做完，列其审查）；“部分”为 `[~]`，“未完”为 `[!]`。证据列该条为此修所加、今日树里仍在的回归测试（`#[test]`，至多两个）或测试文件与脚本，再列末轮审查；只因负载或别的缘故在该条里提到的测试不列。“未验证或余下”照该条最后的写法与末轮审查所记；该条后文已解决的不列，数字取最新的。本表不重跑测试。

| 编号 | 状态 | 事 | 证据 | 未验证或余下 |
| --- | --- | --- | --- | --- |
| R15.0 | 过审 | `review.sh` 改用 herdr 桌面应用的 `hc` 开分栏 | 无专属测试；`tasks/reviews/R15.0-r3.md` PASS | — |
| R15.1 | 过审 | Linux 安装包减重：剥符号、去多余资源、deb/rpm 改 xz | 无专属测试（`packaging/linux/package.sh` 遇带 `.symtab`、`.debug_*` 的 ELF 即失败）；`tasks/reviews/R15.1-r1.md` PASS | — |
| R15.2 | 过审 | ElyPDF 缩放与换模式后留在原处，不跳回首页 | `a_zoom_beside_a_short_page_keeps_its_place_in_the_row`、`single_mode_keeps_the_spot_on_the_tall_page_of_a_pair`；`tasks/reviews/R15.2-r5.md` PASS | — |
| R15.3 | 过审 | 核实 ElyPDF 左侧栏可收起（0.1.11 已做） | 只做了核实，无专属测试；`tasks/reviews/R15.3-r1.md` PASS | — |
| R15.4 | 过审 | 缩略图拖动排页，拖到边缘自动滚动 | `a_drag_held_at_the_list_foot_rolls_to_the_last_page`、`a_drop_mid_roll_lands_on_the_line`；`tasks/reviews/R15.4-r3.md` PASS | — |
| R15.5 | 过审 | PDF 文本段落可拖动移位，Delete 删除选中对象 | `a_moved_block_keeps_fonts_spacing_colour_and_hidden_text`、`delete_removes_the_aimed_object_and_nothing_else`；`tasks/reviews/R15.5-r8.md` PASS | MuPDF 补丁 0007、0008 待重建进 `engines/mupdf-build`、macOS 构建与三台机器的共享引擎；r8：Windows 无 MuPDF，原生 PDF 测试未跑 |
| R15.6 | 过审 | ElyPDF 能打开 EPUB，只读，可阅读、搜索、缩放 | `crates/ely-pdf-worker/tests/epub.rs`、`apps/ely-pdf/src/tests/epub.rs`；`tasks/reviews/R15.6-r2.md` PASS | macOS 未跑（只记 Windows、Linux 通过） |
| R15.7 | 过审 | Gmail 发信 TLS 超时：按语言逐步报出所在步骤 | `a_quiet_server_is_named_in_the_readers_language`、`mail_sends_own_timeout_keeps_the_step`；`tasks/reviews/R15.7-r3.md` PASS | 根因未查明：须报告者日志（代理来源、连接行）与 587 端口对照；发件箱仍存英文原文错误，未动 |
| R15.8 | 过审 | Outlook.com 收发失败的提示照微软步骤写 | `outlooks_held_account_says_what_to_do`；`tasks/reviews/R15.8-r2.md` PASS | #48 的账号属哪种情形未查明；个人账号 SMTP 被关时 ElyMail 无法发信，只能说明 |
| R15.9 | 过审 | ElyMark 正文两侧空白处滚轮也滚动正文 | 组件库 `visual_margins_scroll`；ElyMark `a_wheel_beside_the_text_scrolls_it`；`tasks/reviews/R15.9-r6.md` PASS | 真机 Windows 滚轮未手试（记录里的“待推送改 pin”已解：bc8e5fb 在今 pin 49270f2 之内） |
| R15.10 | 过审 | 设置项：滚动条常显 | 组件库 `an_area_shows_its_thumb_unhovered_when_bars_stay`；`scrollbars_stay_shown_when_chosen`；`tasks/reviews/R15.10-r2.md` PASS | — |
| R15.10a | 过审 | zip 条目名用反斜杠的 docx/xlsx 能打开，坏包报错不卡 | `backslash_folder_entries_open`、`a_broken_package_fails_instead_of_asking`；`tasks/reviews/R15.10a-r4.md` PASS | Linux、macOS 与三台机器的共享引擎待以 0063、0064 重建；“无 0064 即卡住”只按源码推断，未实测 |
| R15.11 | 部分 | Office 三份大样本经 Ely 编辑、保存，再由 Office 读回核对 | `tests/office/compare.ps1`、`tests/office/read-back.ps1`；`tasks/reviews/R15.11-r3.md` FAIL | r3 两处修复（按域的位置去掉域结果、逐系列核对类型与坐标轴组）未经 Office 实跑：测试机无 Office，装 Office 的机器离线；0065、0066 待在 Linux、macOS 与共享引擎上重建；已知差异：目录里 55 个 `PAGEREF` 页码成了文字，PPTX 的节 |
| R15.11a | 过审 | XLSX 动态数组存回仍是动态数组（`cm`、metadata） | `dynamic_arrays_save_as_dynamic_and_plain_ones_as_plain`、`pasted_and_undone_dynamic_arrays_stay_dynamic`；`tasks/reviews/R15.11a-r3.md` PASS | — |
| R15.11b | 过审 | DOCX 公式里的减号存回仍是 U+2212 | `equation_minus_signs_save_as_math`；`tasks/reviews/R15.11b-r2.md` PASS | — |
| R15.11c | 部分 | DOCX 分节空段落与目录末段照原样存回 | `titled_toc_field_ends_in_its_own_paragraph`；`tasks/reviews/R15.11c-r3.md` FAIL | 分节空段落照上游丢弃（接受）；r3 查出的有标题目录两处交 R15.11h，无标题目录多一行交 R15.11k（皆已勾），r3 后未复审；复核须 Word |
| R15.12 | 过审 | Windows 启动时首帧前不再冻结出空白窗口 | `docs_build_while_the_engine_holds_its_lock`；`tasks/reviews/R15.12-r2.md` PASS | 建 worker 进程仍在主线程上（热启动约 5 毫秒）；窗口出现前 GPU 与 DirectWrite 初始化约 210 毫秒，属 gpui，未处理 |
| R15.13a | 过审 | ElyShow 打开带视频的演示，内核不再崩溃（Windows） | `painting_a_video_slide_starts_no_player`；`tasks/reviews/R15.13a-r1.md` PASS | — |
| R15.14a | 过审 | 缩放后图块裁切、选框错位：worker 拒绝 DPI 感知 | `two_tiles_match_one_tile_over_both`；`tasks/reviews/R15.14a-r1.md` PASS | 单元格编辑中 Calc 的 `CELL_CURSOR` 报编辑区，选框内缩、随键入变宽，未改 |
| R15.13 | 过审 | 分段量出打开耗时，缩短“正在打开”的时间 | `a_view_opens_while_the_engine_is_busy`、`a_panel_that_comes_with_content_takes_its_width_at_once`；`tasks/reviews/R15.13-r2.md` PASS | 余下是内核本身的载入：big.docx 1.31 至 1.45 秒、big.pptx 0.94 至 0.97 秒、big.xlsx 0.44 至 0.57 秒；启动等引擎约 0.33 秒 |
| R15.13b | 过审 | 未改动的带 PAGEREF 的 docx 打开后不算已修改 | `a_docx_with_page_references_opens_unmodified`；`tasks/reviews/R15.13b-r1.md` PASS | — |
| R15.13c | 过审 | 同一引擎开多份 docx，无样式定义时不再崩溃 | `three_documents_edit_save_and_close`；`tasks/reviews/R15.13c-r1.md` PASS | — |
| R15.13d | 过审 | Windows 引擎不再与内核 Python 互锁，重启沿用原配置目录 | `a_restart_signs_with_the_newest_name_and_survives_a_failure`（`crates/ely-office/tests/restart.rs`）；行内另提的 `a_slow_load_offers_the_stop_and_the_stop_ends_the_engine` 已随 SF.13 删去（740b0d0a）；`tasks/reviews/R15.13d-r2.md` PASS | — |
| R15.13e | 过审 | 按出 Writer 旧式对话框不再令引擎退出 | `writer_dialog_keys_leave_every_document_working`；`tasks/reviews/R15.13e-r2.md` PASS | — |
| R15.14 | 过审 | Doc、Show 翻页时整屏一次呈现，不逐块出现 | `a_zoomed_sheet_maps_by_the_screen_it_holds`、`a_held_screen_keeps_its_border_reach`；`tasks/reviews/R15.14-r8.md` PASS | 真按键下按键到整屏的耗时（Doc 30 至 603 毫秒、Show 44 至 169 毫秒）是满载时测的，待安静时重跑；r8 未跑 macOS |
| R15.14b | 过审 | ElyPDF 翻页整页一次呈现并预画下一屏 | `apps/ely-pdf/src/tests/turn.rs`；`tasks/reviews/R15.14b-r3.md` PASS | — |
| R15.11d | 过审 | XLSX 透视表存回保留 Excel 的行、列、总计标签 | `crates/ely-lok/src/client/tests/pivot.rs`、`tests/scripts/ooxml_pivot.py`；`tasks/reviews/R15.11d-r3.md` PASS | big.xlsx 有 35 格求和末位不同（相对差 1.8e-14，钉为已知差异）；只有列字段时的版式交 R15.11i，`dataCaption` 交 R15.11j（皆已勾） |
| R15.11e | 过审 | PPTX 视频的淡入与点击触发序列存回照旧 | `crates/ely-lok/src/client/tests/trigger.rs`、`tests/scripts/ooxml_motion.py`；`tasks/reviews/R15.11e-r2.md` PASS | — |
| R15.11f | 过审 | XLSX 公式里的 TRUE、FALSE 不存成 `FALSE()` | `crates/ely-lok/src/client/tests/booleans.rs`、`tests/scripts/ooxml_formula.py`；`tasks/reviews/R15.11f-r1.md` PASS | — |
| R15.11g | 部分 | DOCX 公式的双线体字母与数字存回照旧 | `tests/scripts/ooxml_word.py`（`equation`）；`tasks/reviews/R15.11g-r3.md` FAIL（无 r2 文件） | r3 所指 `m:lit` 里的 `x oper y`、`x sum y` 被当作 StarMath 命令而丢内容，行内未记修复；r3 所指字面减号自测的失败，今在 Linux 上不再出现（2026-11-19 的 ely-lok 全量里 `equation_minus_signs_save_as_math` 照过）；复核须 Word |
| R15.11h | 过审 | DOCX 目录域结束后的正文存回仍在域外 | `text_after_a_toc_field_end_stays_outside_the_field`、`an_inline_content_control_keeps_the_toc_end_alone`；`tasks/reviews/R15.11h-r3.md` PASS | Word 更新目录多一空行，交 R15.11k；上游 `testTdf119200` 有无 0078 都报错 |
| R15.11i | 过审 | XLSX 只有列字段的透视表照 Excel 版式存回 | `a_pivot_with_only_columns_keeps_excel_s_layout`；`tasks/reviews/R15.11i-r2.md` PASS | 无值字段时多一行空数据行，交 R15.11l；上游透视表单测 4 例败于 0071 |
| R15.11j | 过审 | 透视表数据布局表头照 `dataCaption` 存回 | `values_on_rows_keep_the_file_s_data_caption`；`tasks/reviews/R15.11j-r1.md` PASS | Excel 存的 XLSB 由 Ely 打开时列表头仍是 Product，不是 `colHeaderCaption`（0071 的 XLSB 一侧），未处理 |
| R15.11k | 过审 | 目录域结束导出在索引节后一段段首 | `an_untitled_toc_ends_in_the_paragraph_after_it`、`a_writer_toc_keeps_the_text_after_it`；`tasks/reviews/R15.11k-r2.md` PASS | `compare.ps1` 的 `body` 仍差分节空段落（R15.11c）；上游 `testMathMso2k7`（0068）、`testWatermark` 失败 |
| R15.11l | 过审 | 无值字段透视表不留空数据行、不清邻格 | `a_pivot_with_no_values_leaves_its_neighbour`；`tasks/reviews/R15.11l-r1.md` PASS | — |
| R15.25 | 过审 | ElyDoc 新建文档的默认纸张可设、随地区 | `a_new_document_starts_on_the_chosen_paper`、`the_region_is_the_two_letter_subtag`；`tasks/reviews/R15.25-r3.md` PASS | — |
| R15.26 | 过审 | Windows 安装程序声明高 DPI（PR #55） | 行内未点名专测，只核了编出的清单含 `dpiAware`、`PerMonitorV2`（今见 `packaging/windows/installer.nsi`）；`tasks/reviews/R15.26-r1.md` PASS | 只核清单，未在缩放下实看；`bundle.nsi` 与 `windows-bundle.sh` 已由 SF.6（6ec3b60c）删去 |
| R15.27 | 过审 | ElyTable 粘贴制表符文字按行列分格、不弹框 | `pasted_lines_of_tabbed_text_fill_cells_without_a_dialog`、`a_skipped_trailing_column_keeps_its_cell`；`tasks/reviews/R15.27-r3.md` PASS | — |
| R15.28 | 过审 | ElyTable 单击超链接跳转或交系统打开 | `a_plain_click_reports_the_link_and_a_jump_follows_it`、`links_jump_or_refuse_and_dialogs_say_why`；`tasks/reviews/R15.28-r3.md` PASS | — |
| R15.29 | 过审 | ElyDoc 右侧栏加标签，可从邮件合并返回 | `the_side_tabs_lead_back_from_mail_merge`；`tasks/reviews/R15.29-r1.md` PASS | — |
| R15.30 | 过审 | 界面字体到达对话框、tooltip 与拖动预览 | `unstyled_text_takes_the_theme_overlays_too`、组件库 `a_ghost_wears_the_theme_font`；`tasks/reviews/R15.30-r1.md` PASS | — |
| R15.15 | 过审 | 合并 PR #51：ElyDoc、ElyTable 西班牙语 | `each_language_names_each_style_once`；`tasks/reviews/R15.15-r2.md` PASS | — |
| R15.16 | 过审 | 西班牙语覆盖全部应用 | 行内未点名新测，反证用的是 `tree.net.push` 缺键；`tasks/reviews/R15.16-r2.md` PASS | — |
| R15.17 | 过审 | 设置里的界面语言改为下拉列表 | `the_language_row_lists_each_language_to_pick`、`every_listed_language_has_its_catalog`；`tasks/reviews/R15.17-r1.md` PASS | — |
| R15.18 | 过审 | 日语覆盖全部应用 | `japanese_builtin_names_come_from_libreoffice`、`shift_jis_reads_as_windows_932`；`tasks/reviews/R15.18-r1.md` PASS | ElyTree 术语自拟（Git 无日文） |
| R15.19 | 过审 | 韩语覆盖全部应用 | `a_korean_windows_csv_imports_beyond_euc_kr`、组件库 `every_listed_locale_can_be_picked`；`tasks/reviews/R15.19-r3.md` PASS | 未经韩语母语者审读；sw 未译的 36 个样式名自拟 |
| R15.20 | 过审 | 越南语覆盖全部应用 | `vietnamese_builtin_names_come_from_libreoffice`、`csv_imports_read_vietnamese_windows_1258`；`tasks/reviews/R15.20-r2.md` PASS | — |
| R15.21 | 过审 | 法语覆盖全部应用 | `a_french_excel_csv_opens_in_its_code_page`、`french_translates_every_module_once_with_its_arguments`；`tasks/reviews/R15.21-r2.md` PASS | 法文的 0 该用单数，现显示复数“0 mots”，未改，交协调者定 |
| R15.22 | 过审 | 德语覆盖全部应用 | `a_german_excel_csv_opens_in_its_code_page`、`crates/ely-ui/src/i18n/german_tests.rs`；`tasks/reviews/R15.22-r1.md` PASS | ElyMark 菜单未对照 Typora de-DE 的 `Menu.json` 核对 |
| R15.23 | 过审 | 合并 PR #53：ElyTable 的 R 宏 | `a_stop_reaches_the_helpers_r_started`（原名 `an_end_reaches_the_helpers_r_started`，bf80be48 改名）、`a_refusal_mid_batch_undoes_its_writes_and_leaves_no_redo`；`tasks/reviews/R15.23-r6.md` PASS | r6 时 Linux、Windows 都无 R，真 R 四例未执行，以此前 Mac、Windows 的记录为准；Linux 上带内核的真 R 一例从未跑；回滚时 Undo 抛异常一路无测试 |
| R15.31 | 过审 | 极限测试：四应用各 100 份同开同编辑 | `tests/perf/load.py`、`tests/perf/extreme.py`；`tasks/reviews/R15.31-r8.md` PASS | 打开期间键入未测（R15.42）；macOS、Linux 未测；样本都由 Python 写，未用 Office 生成的；三个源都改时横幅只点名 include.docx；ElyShow 同时编辑有一键 108 毫秒（R15.36）；更新链接后占住源交 R15.55，首键等恢复点交 R15.56；r8 未重跑 100 份，像素值 0.38、0.49、0.50 未重现 |
| R15.32 | 过审 | review.sh 换回 herdr TUI，每轮新开标签页 | `tests/scripts/review-rules.sh`；`tasks/reviews/R15.32-r4.md` PASS | 只用替身测；Windows 无 jq，替身全套未跑；标签页其后由 R15.52 改为窗格 |
| R15.33 | 过审 | 配置目录 149 至 162 字符时 worker 启动即中止 | `profiles_whose_kernel_folders_end_at_248_characters_start`、`a_worker_that_dies_before_its_check_says_its_last_line`；`tasks/reviews/R15.33-r2.md` PASS | — |
| R15.34 | 过审 | ElyShow 开 50、100 份时前台键 10 秒无反馈 | `only_the_shown_deck_paints_its_pictures`、`a_hidden_view_drops_its_queued_screen`；`tasks/reviews/R15.34-r1.md` PASS | 同时经命令行编辑时 P95 仍 1258、1438 毫秒，交 R15.36；打开时每份主线程忙约 160 毫秒；前台自己的保存与恢复点挡键，交 R15.35 |
| R15.35 | 过审 | 恢复点等打字停顿再写，不挡键 | `typing_defers_the_point_to_the_next_pause`、`a_key_never_waits_behind_a_point`；`tasks/reviews/R15.35-r2.md` PASS | 主动保存期间的键仍等一次保存，交 R15.37；本行记真键实测待 R15.31；停顿后恰在写点时按下的键仍等快照（约 300 毫秒） |
| R15.36 | 过审 | 后台请求轮流取锁，前台键至多等一个 | `input_waits_for_one_background_request_not_all`、`a_stuck_edit_holds_later_requests_one_second_in_all`；`tasks/reviews/R15.36-r3.md` PASS | 修后只复测了 50 份，100 份未在本行复测；余下三个慢键是恢复点导出，归 R15.56；r3 未重跑负载 |
| R15.37 | 过审 | 主动保存等打字停顿再开始 | `a_key_after_a_save_goes_first_and_into_the_file`、`typing_on_starts_the_save_at_the_cap`；`tasks/reviews/R15.37-r4.md` PASS | 500 毫秒停顿未以真人打字实测；macOS、Linux 未测；停顿后恰在保存中按下的键仍等这次保存（t.pptx 约 300 毫秒） |
| R15.38 | 过审 | Ely 自写的错误文字按界面语言显示 | `a_merge_whose_source_closed_says_so_in_chinese_and_spanish`、`errors_ely_words_read_in_each_language`；`tasks/reviews/R15.38-r6.md` PASS | 未改的几类仍是英文（程序错误、系统与 Git 原话、命令行答复、ElyMail 代理握手、启动时搬文件夹），理由记于 decisions |
| R15.39 | 过审 | ElyTable 编辑中保存不结束编辑、不丢输入 | `a_save_keeps_the_cell_edit_and_writes_the_cell_as_entered`、`tests/scripts/windows-table-save-edit.py`；`tasks/reviews/R15.39-r5.md` PASS | — |
| R15.40 | 过审 | ElyDoc、ElyShow 换标签后键交给前台页面 | `a_find_box_that_leaves_with_its_tab_hands_the_keys_on`、`every_switch_hands_the_keys_to_the_front_deck`；`tasks/reviews/R15.40-r2.md` PASS | — |
| R15.41 | 过审 | ElyMark 自动保存在主线程写盘 | `a_waiting_disk_leaves_the_text_free`；`apps/ely-mark/src/outside/tests/saving.rs`；`tasks/reviews/R15.41-r7.md` PASS | 16 个写者的一次 413 毫秒停顿原因未查；另存为的目标解析（`identity`、`holder`）仍在界面线程；r7 未跑 Windows、macOS 的名字比较分支 |
| R15.42 | 过审 | 一次打开许多文档时主线程停数秒 | `waiting_for_the_turn_parks_no_thread`、`each_worker_has_its_own_turn`；`tasks/reviews/R15.42-r5.md` PASS | 打开期间键到图块的 P95 交 R15.57；r5 未重跑 50、100 份的停顿统计 |
| R15.43 | 未完 | ElyTable 外部引用只显示缓存值不随源 | `an_empty_csv_area_keeps_its_cells`、`a_formula_whose_sheet_is_gone_keeps_its_value`；`tasks/reviews/R15.43-r6.md` FAIL | r6 后修的 INDIRECT 未经审查；缺口交 R20.11（`[!]`），再交 R20.33（`[!]`），今余：存 ODS 再开，直接写的外部三维区域显示 `#REF!`，更新后仍是，原因未查；补丁 0141 的 Windows、macOS 内核待 R20.26；`extreme.py` 在 macOS、Linux 未实测 |
| R15.44 | 过审 | INCLUDETEXT 只显缓存文字、存回旧文字 | `includetext_is_a_linked_section_and_saves_as_one`、`a_linked_section_edged_by_tables_saves_as_includetext`；`tasks/reviews/R15.44-r6.md` PASS | 未验证 Word 打开 Ely 存出的文件；macOS、Linux 未实测；单元格里贴着嵌套表格的链接节只能存为文字（有横幅，改另存） |
| R15.45 | 过审 | OLE 链接存成静态图片、链接丢失 | `a_word_link_kept_as_a_picture_saves_only_as_a_copy`、`a_link_of_another_kind_is_named_even_in_a_locked_file`；`tasks/reviews/R15.45-r3.md` PASS | 只在 Windows 实测；未验证 Word 怎么写含 `#`、`%`、空格或非 ASCII 的目标；LINK 域的区域不按区域取，读整个文件 |
| R15.46 | 过审 | 超大演示键 P95 964 毫秒（快照被拒仍占内核） | `a_file_opened_over_its_space_takes_no_snapshot`、`a_document_over_its_space_is_not_snapshotted_again`；`tasks/reviews/R15.46-r2.md` PASS | macOS、Linux 未实测 |
| R15.47 | 过审 | ElyTable 改缩放时视图离开 A1 | `a_sheet_zoom_keeps_the_top_left_cell_and_the_pointed_one`、`tests/scripts/windows-table-zoom.py`；`tasks/reviews/R15.47-r3.md` PASS | — |
| R15.48 | 过审 | `edit to tile` 计时遇恢复点漏记成假延迟 | `a_recovery_point_between_edit_and_tile_still_pairs_them`、`an_edit_is_timed_by_the_first_whole_fresh_screen`；`tasks/reviews/R15.48-r4.md` PASS | 别的演示稿载入期间，前台演示稿的屏一直不完整、键入的字看不到，须内核按文档过滤失效（说要另立条目，未见）；适应窗口的幻灯片情形未单独测 |
| R15.49 | 过审 | 负载下中文分组测试与 never settled 偶败 | 无新增回归；所修即 `the_page_and_style_groups_speak_chinese`（连跑 20 次过）；`tasks/reviews/R15.49-r5.md` PASS | — |
| R15.50 | 过审 | ElyMark 外部改动检查晚到、大小写同名无主 | `a_missing_target_is_held_across_case`、`a_variant_listed_as_its_own_file_is_no_answer`；`tasks/reviews/R15.50-r5.md` PASS | sshfs 这类挂载未实测；未在真 casefold 的 ext4 上跑；r5 读不到 rclone 的证据，只读码判断 |
| R15.51 | 过审 | 保留我的在文件不在时直接覆盖新文件 | `keep_mine_over_a_gone_file_never_replaces_a_new_one`、`a_file_written_over_the_claim_is_never_replaced`；`tasks/reviews/R15.51-r3.md` PASS | — |
| R15.52 | 过审 | review.sh 改由 Claude Code 在右侧分屏审查 | `tests/scripts/review-rules.sh`；`tasks/reviews/R15.52-r2.md` PASS | — |
| R15.53 | 过审 | 审查者后台运行时 review.sh 误报无结论 | `tests/scripts/review-rules.sh`；`tasks/reviews/R15.53-r2.md` PASS | — |
| R15.54 | 过审 | macOS 内核模态对话框卡死 worker | `a_kernel_dialog_is_closed_and_reported`；`tasks/reviews/R15.54-r1.md` PASS | — |
| R15.55 | 过审 | 更新链接后内核约 1 分钟占着源工作簿 | `a_source_a_book_read_is_free_to_replace`、`a_source_a_document_read_is_free_to_replace`；`tasks/reviews/R15.55-r1.md` PASS | macOS、Linux 未实测；该行未销“三台共享引擎带 0089 重建”（R15.62 记 Mac 内核已含 0089）；Mac 上间歇 `Err:522` 由 R15.62 修 |
| R15.56 | 过审 | 停顿后第一键等恰好开始的恢复点 | `every_stop_of_an_impress_export_keeps_the_deck`、`a_point_owed_a_minute_no_longer_gives_way`；`tasks/reviews/R15.56-r3.md` PASS | 修后 ElyShow 真窗口实测未做（丢键是否随多出的幻灯片而去）；ElyTable 真窗口未测；macOS、Linux 未编译实测；共享引擎带新 0090 重建未记；快照末段与图块的余下等待交 R15.66 |
| R15.58 | 过审 | 测试靠外部 `unzip`，Windows 必败 | `excel_caches_recompute_unless_the_function_is_unknown`（改为进程内读包，`crates/ely-lok/src/client/tests/zip.rs`）；`tasks/reviews/R15.58-r1.md` PASS | — |
| R15.59 | 过审 | 审查窗格挤在一列收不到提示 | `tests/scripts/review-rules.sh`；`tasks/reviews/R15.59-r3.md` PASS | — |
| R15.60 | 过审 | 许多 LOK worker 同起时偶尔起不来 | `a_failed_start_names_the_version_file_and_what_it_gives`、`a_file_held_without_delete_sharing_names_its_holder`；`tasks/reviews/R15.60-r2.md` PASS | 根因未明，原报三种失败未重现，只做到诊断就位；`test_worker` panic 的错误文字仍被输出过滤丢掉（2026-11-05 又见一次） |
| R15.64 | 过审 | 内核补丁的 SAL 日志被编掉，到不了 Ely | `a_patch_log_reaches_the_app_log_and_upstream_lines_do_not`、`a_source_read_and_a_failed_read_are_both_logged`（R18.10）；`tasks/reviews/R15.64-r2.md` PASS | 只在 Linux 实测；Mac、Windows 内核须带 0108 重建，再在发布的门里跑 `logs.rs` |
| R15.57 | 过审 | 批量打开时前台键到图块仍 1.9 至 2.5 秒 | `keys_typed_while_a_picked_tab_loads_reach_it`、`with_every_tab_closed_the_newest_waiting_file_comes_forward`；`tasks/reviews/R15.57-r2.md` PASS（行内所记 `an_inputs_tile_goes_before_queued_background_work` 已删去） | 真窗口负载（`windows-tab-keys.py`、`load.py`）未跑；50 至 100 份时 P95 是否达标未验证 |
| R15.65 | 过审 | review.sh 偶发 `agent_prompt_stalled` | `tests/scripts/review-rules.sh`；`tasks/reviews/R15.65-r2.md` PASS | — |
| R15.66 | 过审 | 恢复点让路后余下的等待 | `a_shown_tab_s_tile_stops_another_tab_s_snapshot`；由 R18.8 完成：`tasks/reviews/R18.8-r3.md` PASS | R18.8 最后一次三份切换：ElyShow 27 键里 1 键过 100 毫秒，进入文本编辑的回车在内核里 584 毫秒，原因未查；早先一次 a.pptx 少存键，原因未查（其后各次无丢键）；R18.8 的 r3 只读审查，没跑测试与基准 |
| R15.67 | 过审 | 组件库与 ElyOffice 升到 `gpui-pre` =0.3.11 | 无专属测试；`tasks/reviews/R15.67-r1.md` PASS | Linux、macOS 只跑 clippy，不含 `ely-pdf-worker`，未跑全工作区测试；钉今已升到 =0.3.12 |
| R15.68 | 过审 | `PromptDialog` 输入框无名 | 组件库 `the_prompt_names_its_field_by_its_label`；`tasks/reviews/R15.68-r1.md` PASS | 真窗口 UI Automation 名字未验证（Windows 测试机无 ElyPDF 构建） |
| R15.70 | 过审 | Windows LOK worker 开着 DDE 服务、答应任何名 | `a_worker_answers_no_dde_service_name`；由 R18.9 完成：`tasks/reviews/R18.9-r1.md` PASS | 审查者未在 Windows 跑，采信同机对照；“另有 worker 时 DDE 缺源测试通过”未单独记 |
| R15.24 | 本条 | 本表 | — | — |
| R15.61 | 过审 | Mac 测试与发布脚本须在 bash 5 下跑 | `tests/scripts/mac-bash-rules.sh`、`tests/scripts/workflows.py`；`tasks/reviews/R15.61-r1.md` PASS | 审查未重建 bash，未经真发布核对 |
| R15.62 | 过审 | Mac 外部引用间歇读成 `Err:522` | `a_read_while_the_source_imports_gets_its_value`；`tasks/reviews/R15.62-r1.md` PASS | Windows、Linux 共享内核须带 0098 重建后再验 |
| R15.63 | 过审 | 非 Windows 上缺服务器的 DDE 链接不点名 | `a_dde_link_to_no_server_is_named_without_a_dialog`、`a_writer_dde_field_to_no_server_is_named_and_keeps_its_text`；`tasks/reviews/R15.63-r2.md` PASS | r2 未跑 macOS，也未重跑旧内核变异；非 Windows 上 DDE 从不读，一律点名未读（设计如此） |

## R20 与收尾时仍开着的条目

R20.47：R20.1 至 R20.106 逐条核对，另列暂缓的 C15（ElyAgent，用户 2026-11-19 定）与仍开着的 C20.2、C22.2、C23.1、R19.2、R19.3、R19.5、R19.6、R19.9，及 C24.1。2026-11-19 据 a7c92b66 写成，2026-11-20 据 5cf06502 补 R20.48 至 R20.64、重写已结束的各条，读每条的全文与其各轮审查；不少条目仍在进行，随其结束重写，末次在最后一条结束时。“过审”即 `[x]` 且末轮审查 PASS，“未完”为 `[!]`，“进行中”为 `[ ]`，“暂缓”为用户定的暂停；“延后”为仍开着、用户定不随 0.1.17 发布的条目，不算缺做。证据列该条为此所加、今日树里仍在的回归测试（带测试属性的函数，如 `#[test]`、`#[gpui::test]`、`#[tokio::test]`，或 `tests/perf` 的 `def test_`，至多两个）或测试文件与脚本，再列已入库的末轮审查；审查结论尚未入库的照写“尚未入库”。“未验证或余下”照该条最后的写法与末轮审查所记。本表不重跑测试。2026-11-21 据 b7577e41 再写一次：加“末次提交”一列（至 b7577e41 为止，提交说明冒号前点名该编号的最后一个，没有则是该条那一行的 `git blame`；写下本节的提交所点名的条目（这一次是 R20.104）写“本提交”：表写不进写它的那个提交的散列），R20.65 至 R20.106 补入；所引测试、路径与审查结论由脚本逐个核对。仍开着的条目在“余下”一列写明为何不随 0.1.17 关闭，取自各条自己的行。

| 编号 | 状态 | 事 | 证据 | 末次提交 | 未验证或余下 |
| --- | --- | --- | --- | --- | --- |
| R20.1 | 过审 | Windows 带符号内核，只供采样 | 建造任务无测试；`tasks/reviews/R20.1-r2.md` PASS | d6972592 | — |
| R20.2 | 过审 | Windows arm64：不做 | 无审查 | e25e7b2d | —（用户 2026-11-16 定 Linux、Windows 都不出 ARM） |
| R20.3 | 过审 | 文字与样式混合判定（补丁 0135，字号框） | `a_size_turned_mixed_shows_its_hint_not_the_old_size`、`half_raised_text_reads_mixed_and_all_raised_reads_on`；`tasks/reviews/R20.3-r3.md` PASS | 5ad75371 | macOS 共享内核 4ce869dd（R20.26，0001–0145）上门过（`format::mixed` 三条与 ElyDoc 的混合判定）；Windows lo-sym 258dcf4d（R20.26，0001–0145，测试机 7877）上 `format::mixed` 诸条过 |
| R20.4 | 过审 | 演示输出与检查的请求代次 | `a_check_asked_after_a_waiting_output_wins`；`tasks/reviews/R20.4-r1.md` PASS | 9aedcd76 | 审查未跑 Windows、macOS |
| R20.5 | 过审 | ElyShow 热启动，首次缺字体读名字表 | `the_start_check_reads_every_font_s_other_names`（只 Windows、macOS 编）；`tasks/reviews/R20.5-r1.md` PASS | 17ca9d04 | —（R20.26 以装好的 0.1.17 在测试机上热测：PowerPoint 1,313 对 ElyShow 779，五次中位；先前 723 对 1,231 是开发构建、带符号内核量的） |
| R20.6 | 未完 | ElyShow 首开 19 MB 演示稿，提前载入 | `the_first_load_takes_the_early_one_and_another_closes_it`、`a_launch_tab_closed_before_its_turn_closes_the_early_load`；`tasks/reviews/R20.6-r2.md` PASS | aa6bc969 | R20.26 已量完装完与重启后首开并入库两份记录（ElyShow 装完中位 2,065、重启后 2,104），那两份记录里没有 PowerPoint 的数，“快过 PowerPoint”未证；Windows 多出部分未归因 |
| R20.7 | 未完 | ElyDoc 热启动 big.docx 对 Word | 试过的改法未留，无测试；`tasks/reviews/R20.7-r3.md` PASS | 059f3984 | R20.26 以装好的 0.1.17 热测 Word 1,219 对 ElyDoc 1,754（五次中位），仍慢约 0.5 秒；Windows 多出部分未归因 |
| R20.8 | 过审 | 宏不执行，放开宏的正向对照 | `a_loaded_document_s_macro_never_runs`；`tasks/reviews/R20.8-r1.md` PASS | 767b5403 | macOS 共享内核 4ce869dd（R20.26，0001–0145）上 `a_loaded_document_s_macro_never_runs` 过；Windows lo-sym 258dcf4d（R20.26，0001–0145，测试机 7877）上过 |
| R20.9 | 过审 | 粘贴 HTML 的图片，html5ever 重写 | `inline_images_paste_only_when_they_decode`、`raw_text_holding_markup_is_refused`；`tasks/reviews/R20.9-r3.md` PASS | b39d6be4 | — |
| R20.10 | 过审 | Word EQ 域缓存结果不进文档（补丁 0136） | `an_eq_fields_cache_of_any_kind_is_not_drawn`；`tasks/reviews/R20.10-r3.md` PASS | e7069319 | macOS 共享内核 4ce869dd（R20.26，0001–0145）上过（`word` 的 EQ 四条）；Windows lo-sym 258dcf4d（R20.26，0001–0145，测试机 7877）上 `word` 的 EQ 四条过 |
| R20.11 | 未完 | 外部链接 INDIRECT 缺表点名（补丁 0131、0137） | `a_formula_whose_sheet_is_gone_keeps_its_value`、`an_indirect_pointed_elsewhere_reads_its_old_sheet_no_more`；`tasks/reviews/R20.11-r3.md` FAIL | 835fa522 | 两项交 R20.33 |
| R20.12 | 未完 | `animation.add` 偶被拒，拒因记日志（补丁 0138） | `a_refused_animation_logs_why`；`tasks/reviews/R20.12-r1.md` PASS | 5e966ec4 | 根因未明：Linux 18 次、Windows lo-sym 258dcf4d 上 ElyShow 整组十遍都未复现，0138 那一行未出现 |
| R20.13 | 过审 | Windows 空闲门改为记录周期的两倍 | `tests/perf/test_idle.py`；`tasks/reviews/R20.13-r1.md` PASS | 51868b94 | 周期与 WIL 计时器的对应未分开；审查时 7877 连不上，未重读 Windows 记录 |
| R20.14 | 未完 | 微软雅黑粗体：Impress 同设中文字体（补丁 0139） | `a_slide_font_with_chinese_glyphs_sets_both_scripts`、`a_latin_only_slide_font_keeps_the_chinese_font`；`tasks/reviews/R20.14-r1.md` PASS | 9461b8ee | 中文界面语言包与微软输入法下的复现矩阵、截图未做；“只有施发细”未解释；光标处一路未在中文键盘机上验；三端内核已由 R20.26 重建到 0001–0145（含 0139），0139 未在 Windows 上验 |
| R20.15 | 过审 | ElyTable 单元格字体与字号 | `the_panel_sets_a_cells_font_and_size`；`tasks/reviews/R20.15-r1.md` PASS | bc641a69 | — |
| R20.16 | 未完 | ElyPDF 两向滚动条，拖动跳页 | `a_dragged_bar_moves_the_pages_and_a_resize_keeps_them`、`a_dragged_bar_moves_the_row_of_pages`；`tasks/reviews/R20.16-r5.md` FAIL | bf1a6935 | 拖动的帧时在 Xvfb 上量过（拖动开头的慢帧是 gpui 对未聚焦窗口限帧），120 Hz 须真显示器，未测；macOS 未跑 |
| R20.17 | 过审 | ElyMail 窄侧边栏保住未读数 | 组件库 `a_narrow_column_shortens_the_title_and_keeps_the_count`；`tasks/reviews/R20.17-r2.md` PASS | 0ec86921 | — |
| R20.18 | 未完 | ElyTree Shell 注释照 Bash 的词法 | 组件库 `comments_start_where_bash_starts_them`；`tasks/reviews/R20.18-r3.md` FAIL | 43126770 | 三项交 R20.34 |
| R20.19 | 未完 | Markdown 行内与块级 HTML 用 html5ever 建树 | 组件库 `pre_keeps_its_white_space`、`a_slash_closes_only_what_html_closes`；`tasks/reviews/R20.19-r3.md` FAIL | d9dc61ba | 三项交 R20.35 |
| R20.20 | 过审 | 块命令核对保住块的种类与提示块 | 组件库 `a_change_that_makes_a_block_another_kind_is_refused`、`a_heading_in_an_alert_s_first_paragraph_keeps_the_alert`；`tasks/reviews/R20.20-r2.md` PASS | 68f08b08 | — |
| R20.21 | 过审 | ElyMark 公式：vendor 修过的 pulldown-cmark | 组件库 `a_link_around_a_footnote_reference_stays_a_link`、`a_note_in_a_markdown_link_frees_the_math_after_it`；`tasks/reviews/R20.21-r3.md` PASS | 3545ab8f | — |
| R20.22 | 过审 | ElyMark 设置里的文档字号（带重置） | 行内未点名测试；`tasks/reviews/R20.22-r2.md` PASS | d8afbf71 | — |
| R20.23 | 过审 | ElyMark 搜索结果里的目录可展开 | `a_folder_the_filter_finds_opens_to_its_files`；`tasks/reviews/R20.23-r3.md` PASS | c43d2a05 | — |
| R20.24 | 未完 | 组件库三个重名的包在 crates.io 换名 | 无审查 | c5e2f379 | 本机无 crates.io 令牌；换名不可撤回，等用户给令牌后单做 |
| R20.25 | 过审 | #89 S3 与 WebDAV：不做，关闭议题 | 用户定不做，无测试；`tasks/reviews/R20.25-r1.md` PASS | f10865e7 | — |
| R20.26 | 进行中 | 三台机器重建内核，量三处慢 | `tests/perf/test_firsts.py`；无审查 | 31319fe1 | 进行中：三端内核已重建（Linux 04023855、Mac 1c8c756c、Windows lo-src d128762f）；Windows 0.1.17 装完、重启、热测已写入 `SuperFast.md`，装完、重启两份记录入库，比 0.1.16 无一慢过三成；热测第 0 次是冷开（`firsts.py` 按映像名关应用，连引擎一起杀），已改按 pid 关、在重量；R20.12 的拒因在 Windows 整组十遍未复现 |
| R20.27 | 过审 | #14 换版式后的灰色箭头：复现矩阵与定性 | 复现矩阵，无回归测试；`tasks/reviews/R20.27-r2.md` PASS | b2cacd18 | 定为主题自带的项目符号，不是缺陷；报告者的文件或截图未到；议题回复拟文未发 |
| R20.28 | 未完 | R18.30 性能基线复审与 Linux 重跑 | `tests/perf/test_bench.py` 的 `test_a_failed_redo_keeps_what_it_finished_and_leaves_the_rest_void`、`test_a_failed_redo_on_another_machine_keeps_nothing`；`tasks/reviews/R20.28-r3.md` FAIL | a558a518 | 失败的 `--redo` 不存换页记录、点名不存在的项报得晚，两项另立 R20.85（已勾，7374b3f3）、R20.86（已勾，7374b3f3）；Linux 0.1.17 不再量（用户 2026-11-20 定），入库为局部记录，门与比较都不认；PERF-08 句柄检查已改为重读至多 5 秒，未在真跑里验过 |
| R20.29 | 未完 | `waits.py` 的判定复审，发布测试连跑十次 | `tests/scripts/waits.py`（自带样例）；`tasks/reviews/R20.29-r3.md` FAIL；其后 98906e9a 未审 | 98906e9a | 发布测试本机连跑十次等机器空闲 |
| R20.30 | 进行中 | 首个统一发布 0.1.17 | `tests/scripts/release-gate.sh`、`docs/perf/2026-11-21-13th-Gen-Intel-R-Core-TM-i5-13500H-Windows.md`；无审查 | b7577e41 | 进行中：未打标签、未建发布；Windows 0.1.17 的装后首开、重启后首开与基准记录皆已入库（基准 34 项皆算数，无一换页）；基准比 0.1.16 慢过三成五行，缘由未写，`baseline.py --check 0.1.17 windows` 因此不过（PERF-06 ElyTree 历史与查询的 P95 超出 1000 毫秒的目标），查明之前不写；Linux、macOS 沿用 0.1.16 的基准记录（用户 2026-11-20 定） |
| R20.31 | 未完 | #16 WinGet 交统一包 `ZacharyZhang.ElyOffice` | 无测试；`tasks/reviews/R20.31-r1.md` PASS | 8ae6ac68 | 七个旧 PR 已关；等 R20.30 发布后交统一清单、在 #16 答复，收录后 README 写安装与升级命令 |
| R20.32 | 过审 | ElyShow 拖动对象的智能参考线与吸附 | `a_drag_whose_read_went_stale_drops_nothing`、`crates/ely-lok/src/client/tests/carry.rs`；`tasks/reviews/R20.32-r2.md` PASS | 9e447262 | macOS 共享内核 4ce869dd（R20.26，0001–0145）上过（ElyShow `tests::carry` 两条、内核 `carry` 一条）；Windows lo-sym 258dcf4d（R20.26，0001–0145，测试机 7877）上 ElyShow `tests::carry` 两条、内核 `carry` 过 |
| R20.33 | 未完 | 外部三维区域逐表读与链接核对（补丁 0141） | `a_range_follows_its_named_ends_when_sheets_move`、`crates/ely-lok/src/client/tests/spanned.rs`；`tasks/reviews/R20.33-r3.md` FAIL | 9ff252a3 | 存为 ODS 再开，直接写的外部三维区域成 `#REF!`，更新后仍是，原因未查，缺回归；三端内核已由 R20.26 重建，本条在 Windows 上未跑 |
| R20.34 | 未完 | Shell 注释：here-doc 结束词与 `$'…'` 的 Bash 规则 | 组件库 `crates/ely-core/src/forms/shell/tests.rs`、`crates/ely-core/src/forms/shell/tests/braces.rs`（语料）；`tasks/reviews/R20.34-r3.md` FAIL；其后 1868d1cc 未审 | 1868d1cc | 余三项：`${x:-'…'}` 单引号组里的反斜杠照字面；双引号里 `${x:-…}` 的反斜杠照 `SX_STRIPDQ` 成对；`defaulted` 找下标的 `]` 要越过引号与展开；修法已进 pin 8d7723ec（1868d1cc） |
| R20.35 | 未完 | ElyMark 与写信对内嵌 HTML 的分行与短代码 | ElyMail `an_ancestor_s_end_closes_pre_as_the_composer_reads_it`、组件库 `what_a_browser_hides_draws_nothing`；`tasks/reviews/R20.35-r3.md` FAIL；其后 1868d1cc 未审 | 1868d1cc | 余下的一项（行尾只剩 `hidden` 的单元格仍补制表符）移交 R20.56（已勾，dfd69c97），于组件库 3a7f960b 修 |
| R20.36 | 过审 | ElyShow 拖动时对象轮廓跟着指针走 | `apps/ely-show/src/tests/carry.rs`；`tasks/reviews/R20.36-r1.md` PASS | c7a9fb68 | —（修法在 R20.32（已勾，26f0fb34）；macOS 4ce869dd、Windows lo-sym 258dcf4d 上真拖动两条都过） |
| R20.37 | 过审 | ElyShow 插入形状后点别处多出形状（补丁 0142） | `crates/ely-lok/src/client/tests/inserted.rs`；`tasks/reviews/R20.37-r1.md` PASS | b0301163 | 三端内核已由 R20.26 重建到 0001–0145；本条的测试在 Windows、macOS 上未跑 |
| R20.38 | 过审 | 缺失的中文字体回退到装饰字体（补丁 0143） | `crates/ely-lok/src/client/tests/fallback.rs`、`a_missing_font_logs_what_drew_it_and_why`；`tasks/reviews/R20.38-r2.md` PASS | 1e3ed14c | macOS 共享内核 4ce869dd（R20.26，0001–0145）上两条过：缺失的黑体、宋体取到同类，日志的原因为 zh-CN sans list、zh-CN text list；Windows lo-sym 258dcf4d（R20.26，0001–0145，测试机 7877）上两条过 |
| R20.39 | 未完 | ElyShow 放映时方向键不翻页（gpui 补丁 0014） | `tests/scripts/show-keys.py`；`tasks/reviews/R20.39-r3.md` PASS | ee5b8a58 | 用户那次丢键的条件未复现（Omarchy 原配置下不丢）；Windows、macOS 只有一块屏，演讲者视图 SKIP |
| R20.40 | 过审 | worker 启动即退出时报出它自己的原因 | `crates/ely-lok/src/client/tests/died.rs`；`tasks/reviews/R20.40-r2.md` PASS | 4efc9efd | — |
| R20.41 | 过审 | 主线程卡顿分忙、堵、饿，基准只计证实的饿之外的 | `a_thread_kept_off_its_cpu_is_starved_not_a_stall`、`a_thread_blocked_on_a_lock_stalls`；`tasks/reviews/R20.41-r2.md` PASS | e89832ae | Mac、Windows 没有每线程的等待时间，CPU 不足一律计入，分不出饿；cgroup 节流与 SIGSTOP 记作堵；虚拟机里宿主机拿走的 CPU 可能记作忙（未核实，未测）；真窗口只在 Linux Xvfb 验过 |
| R20.42 | 过审 | ElyMark 的 git 测试不受 TMPDIR 位置影响 | `spaces_stay_and_broken_repositories_say_why`；`tasks/reviews/R20.42-r1.md` PASS | c9172322 | — |
| R20.43 | 过审 | 合入外部 PR #90：ElyShow 插入超链接 | `apps/ely-show/src/tests/link.rs`；`tasks/reviews/R20.43-r1.md` PASS | a94dec69 | Windows 未跑（内核已由 R20.26 重建，此后未补跑）；查出的旧缺陷另立 R20.49（已勾，8c8ba466）、R20.51 |
| R20.44 | 过审 | 合入外部 PR #91：放映中跟随超链接与点击动作 | `a_show_click_follows_slides_and_the_web_never_files`、`a_next_page_shape_passes_pending_clicks_and_a_program_stays_put`；`tasks/reviews/R20.44-r2.md` PASS | 48298fbc | Windows 未跑；查出的旧缺陷另立 R20.50（已勾，0e8e6add）、R20.52（已勾，787bafdb）、R20.53（已勾，50df14ed） |
| R20.45 | 过审 | 复核并关闭 #87：ElyMark 搜索结果展开目录 | `a_folder_the_filter_finds_opens_to_its_files`、组件库 `a_folder_found_by_name_keeps_its_files_folded`；`tasks/reviews/R20.45-r2.md` PASS | 48298fbc | — |
| R20.46 | 过审 | 复核并关闭 #88：ElyMail 窄侧边栏的未读数 | 组件库 `a_narrow_column_shortens_the_title_and_keeps_the_count`；`tasks/reviews/R20.46-r1.md` PASS | 6f8f102e | 未在 macOS 验（Mac 不许驱动界面） |
| R20.47 | 未完 | 收尾的验收核对表（本节） | `tasks/reviews/R20.47-r3.md` FAIL | bc81a7f8 | 所余另立 R20.104 |
| R20.48 | 过审 | ElyDoc 关闭不等 worker 锁的测试改按因果判 | `closing_a_clean_tab_never_waits_for_the_worker`、`docs_build_while_the_engine_holds_its_lock`；`tasks/reviews/R20.48-r1.md` PASS | 758500b0 | 只在 Linux 满载下连跑；Windows 上的旧失败本机未复现 |
| R20.49 | 过审 | ElyShow 编辑文本时 Ctrl+Z 撤销键入（照 R19.3 的路） | `undo_and_redo_work_inside_a_slide_text_edit`、`the_undo_keys_step_through_typing_inside_a_text_box`；`tasks/reviews/R20.49-r1.md` PASS | 8c8ba466 | Windows 未跑（Linux 04023855、Mac 1c8c756c 过） |
| R20.50 | 过审 | 恶意 .pptx 的脚本链接使存 ODF 时 worker 崩溃（补丁 0146） | `crates/ely-lok/src/client/tests/scripted.rs`（夹具 `tests/fixtures/show/script-link.pptx`）；`tasks/reviews/R20.50-r1.md` PASS | 945e24b3 | 门已核补丁序列：R20.60（已勾，275c9e2a）使 `scripts/ci.sh` 在发布测试前跑 `apply-lo-patches.sh --check`；只核源码，不证内核在末一个补丁之后重链过，另立 R20.89；各机内核已重建带上 |
| R20.51 | 进行中 | 宏链接绕过 Ely 的拦截：查明是内核的哪道检查 | `a_macro_link_the_kernel_opens_itself_never_runs`（`crates/ely-lok/src/client/tests/opendoc.rs`）；`tasks/reviews/R20.51-r1.md` PASS | 85076ef1 | 0.1.17：根治在补丁 0148，已在 Linux 重链验过、未入库；新内核补丁须三端重建共享引擎，定在 0.1.17 发布后入库；本条待 0148 入库再勾，余下两处提示另立 R20.77、R20.78；其回归测试在 macOS 上的偶发败另立 R20.105 |
| R20.52 | 过审 | 放映中旋转、斜切与线类形状的链接照内核的存法定位 | `turned_sheared_and_line_links_cover_what_the_kernel_draws`、`a_click_two_pixels_from_a_line_follows_it`；`tasks/reviews/R20.52-r1.md` PASS | 787bafdb | Windows 未跑（Linux 04023855、Mac 1c8c756c 过） |
| R20.53 | 过审 | 每个应用交给系统打开的链接都过同一道门 | `a_raw_pptx_address_goes_out_encoded`、`every_address_sent_makes_an_nsurl`；`tasks/reviews/R20.53-r2.md` PASS | 50df14ed | Windows 未跑（随 R20.67 的时段） |
| R20.54 | 延后 | ElyDoc 长段落键入时 worker 内存只涨（内核两个文字缓存以整段为键） | 无审查 | 6a478998 | 0.1.17：用户 2026-11-19 定不带它，列为已知问题；两版补丁草稿都把 20 万字一段的键入到帧拖慢数十倍（23 → 3,624 毫秒），根因未明；须进补丁序列、三端内核重建、回归入库 |
| R20.55 | 过审 | 带内核的测试写了用户的数据文件夹；ElyDoc 字数读拿着标签 | `without_a_test_root_the_data_folder_fails`、`a_word_count_in_flight_follows_its_tab`；`tasks/reviews/R20.55-r2.md` PASS | 0668c8af | ElyShow、ElyTable 的同一问题另立 R20.61（已勾，bff46e6a） |
| R20.56 | 过审 | HTML 块里行尾的隐藏单元格不欠制表符 | 组件库 `hidden_cells_owe_no_tab`；`tasks/reviews/R20.56-r1.md` PASS | dfd69c97 | — |
| R20.57 | 过审 | `panics.py` 给自己的 clippy 设 `CARGO_CHECK_SHARED_DEPS=0` | `tests/scripts/panics-rules.sh`；`tasks/reviews/R20.57-r2.md` PASS | 716807dc | — |
| R20.58 | 未完 | 判增长按私有内存，换出的也算 | `tests/perf/test_bench.py`；`tasks/reviews/R20.58-r3.md` FAIL | b50eef1a | 余两项另立：PDH 的数据状态为 R20.81（已勾，7e38f5b4）、macOS 的 footprint 出处为 R20.82（已勾，d455e9e6）；R20.30 的 Windows 0.1.17 基准以此读法跑完，34 项皆算数、`void` 为空 |
| R20.59 | 进行中 | ElyDoc 长段落键入慢 | 无审查 | 45d0ddf9 | 0.1.17：未做（拆每键的时间、找根因、各端实测）；原定在 R20.54 的补丁上量，R20.54 不随 0.1.17 |
| R20.60 | 过审 | 发布机用共享引擎时不核补丁序列 | `tests/scripts/lo-series.sh`、`tests/scripts/ci-share.sh`；`tasks/reviews/R20.60-r1.md` PASS | 275c9e2a | —；限度（核的是源码，不证 instdir 在最后一个补丁后重链过）另立 R20.89 |
| R20.61 | 过审 | ElyShow、ElyTable 的自动读不再拿着标签 | `a_read_and_picture_in_flight_follow_their_deck`、`reads_in_flight_follow_their_workbook`；`tasks/reviews/R20.61-r1.md` PASS | bff46e6a | —（Mac 1c8c756c 与 Windows lo-src d128762f 上移动测与 ely-show、ely-table 整套过；ely-doc 整套那次败的一条先于本条，另立 R20.66（已勾，4359ce88）） |
| R20.62 | 进行中 | Windows 装后首开 ElyDoc 超 3 秒 | 无审查 | f32bd0dc | 0.1.17：未做；被 Defender 查的文件未查明，须在新装的 Windows 测试机上量 |
| R20.63 | 过审 | Windows 登录后冷开 ElyDoc 慢：软件渲染下动画按减少动效 | `the_system_animations_on_default_and_a_software_renderer_reduce_motion`；`tasks/reviews/R20.63-r3.md` PASS | c564bbd8 | 余下的冷读差归 R20.74（已勾，e87c05b9），登录项起得晚归 R20.71 |
| R20.64 | 过审 | 存盘失败的提示只说哪份文档、为什么、怎么办 | `a_drive_root_is_worded_without_its_path`、`a_protected_copy_the_system_refuses_is_worded`；`tasks/reviews/R20.64-r3.md` PASS | ec98c26e | 打印、OCR 等非存盘步骤的提示另立 R20.70（已勾，802dc224） |
| R20.65 | 过审 | `media-targets.sh` 只查他平台、由 pr.yml 跑，依赖由 ely-platform 生成 | `tests/scripts/media-targets.sh`；`tasks/reviews/R20.65-r1.md` PASS | 7ae559e8 | 真 crate 不能交叉检查（ring 要目标的 C 头文件），只查临时 crate |
| R20.66 | 过审 | ElyDoc 关闭提前载入的测试按事件等 | `a_launch_tab_closed_before_its_turn_closes_the_early_load`、`a_closed_load_lets_go_and_keeps_the_engine`；`tasks/reviews/R20.66-r1.md` PASS | 4359ce88 | Mac、Windows 未跑 |
| R20.67 | 进行中 | `tests/office/compare.ps1` 在 Windows 上从未整份跑完 | 无审查 | d84a58cc | 0.1.17：未做；须 Windows 测试机与 Microsoft 365；R15.11g 的复核也等它 |
| R20.68 | 过审 | ElyMark 的 vcs 测试不以为临时文件夹在 Git 仓库外 | `spaces_stay_and_broken_repositories_say_why`；`tasks/reviews/R20.68-r1.md` PASS | 88c0abfc | Windows 未跑（随 R20.67 的时段） |
| R20.69 | 过审 | ElyPDF 写入被拒的测试等的是新的提示 | `a_write_the_system_refuses_reports_it_without_a_crash`；随 R20.64 第 3 轮一并勾（`tasks/reviews/R20.64-r3.md` PASS）；无审查 | 6fdb300c | — |
| R20.70 | 过审 | ElyPDF 的通用失败提示不照显示系统原话 | `every_language_says_why_without_paths`、`each_step_names_itself_when_it_fails`；`tasks/reviews/R20.70-r1.md` PASS | 802dc224 | Windows 未跑 |
| R20.71 | 进行中 | Windows 登录项 ely-login 由 Run 键起，开机后起得早晚不一 | 无审查 | ef15464d | 0.1.17：不随 0.1.17；拟改为登录时的计划任务（decisions 2026-11-20，未定），量定之前不改代码、常设决定与 standing.md |
| R20.72 | 过审 | 软件渲染下的重复动画占满 CPU | 无审查 | 86e2f787 | —（量后关，未改代码：R20.63（已勾，6aee0f1d）已让软件渲染按减少动效） |
| R20.73 | 过审 | `vendor/` 下各 crate 自己的测试无处在跑 | `tests/scripts/vendor-tests.sh`；`tasks/reviews/R20.73-r2.md` PASS | cebed0d4 | PR 不加 macOS、Windows 的托管任务（主代理定），vendor 下的测试在这两端坏了要到发布的门才拦下 |
| R20.74 | 过审 | 清缓存后冷开 ElyDoc 仍比 Word 慢约 0.4 秒 | `a_worker_logs_each_start_stage_with_its_counters`；`tasks/reviews/R20.74-r1.md` PASS | e87c05b9 | — |
| R20.75 | 进行中 | main 的 CI 红了 20 小时无人察觉 | 无审查 | 6372bae6 | 0.1.17：未做；谁收、怎么收 main 上 pr.yml 的失败未定，未以一次真失败验证 |
| R20.76 | 过审 | pr.yml 只跑 tests/perf 的 test_idle | `.github/workflows/pr.yml` 的 “Perf unit tests, every test_*.py found”；`tasks/reviews/R20.76-r1.md` PASS | d455e9e6 | — |
| R20.77 | 进行中 | 不带宏的演示稿里宏链接报出内核的英文问话 | 无审查 | eec57122 | 0.1.17：根治在补丁 0148，0.1.17 发布后随之入库 |
| R20.78 | 进行中 | 编辑文本框时不按 Ctrl 点另一框的链接即打开 | 无审查 | 58fe2961 | 0.1.17：随补丁 0148 在 0.1.17 发布后入库（行内写明） |
| R20.79 | 过审 | 换成 `ely-office` 包后常驻引擎仍是旧版（用户单元遮住包的单元） | `starts_at_once_each_succeed_and_remove_each_path_once`、`a_path_another_start_removed_counts_as_gone`（`crates/ely-platform/src/install/units/tests.rs`）；`tasks/reviews/R20.79-r2.md` PASS | 4341670e | — |
| R20.80 | 进行中 | ely-login.exe 不可重现构建，Windows 安装包的内核编号随构建变 | 无审查 | 6e9e118d | 0.1.17：未做；同一提交建两次的编号不同，无法从源核对发布的编号 |
| R20.81 | 过审 | Windows 的换页读法不看 PDH 计数器的数据状态 | `tests/perf/test_counters.py` 的 `test_pdh_refuses_invalid_data_the_call_called_a_success`；`tasks/reviews/R20.81-r1.md` PASS | 7e38f5b4 | — |
| R20.82 | 过审 | macOS 的私有内存读法“换出的也算”无出处 | `tests/perf/test_bench.py` 的 `test_macos_reads_the_footprint_ledger_not_resident`；`tasks/reviews/R20.82-r1.md` PASS | d455e9e6 | 未做真的换出回归测试（那台 Mac 是有人在用的桌面，不许施加内存压力），以 xnu 源码为据 |
| R20.83 | 进行中 | 由 AppImage 换成 `ely-office` 包后菜单项仍开旧的 AppImage | 无审查 | 97a2dbc1 | 0.1.17：未做；照 R20.79（已勾，94000900）的办法，AppImage 用自己的桌面文件 ID |
| R20.84 | 过审 | Windows 上基准的子进程输出按 ANSI 代码页解码 | `tests/perf/test_child.py` 的 `test_a_byte_cp1252_reads_but_utf8_refuses_fails_naming_the_command`；`tasks/reviews/R20.84-r2.md` PASS | 5e658c04 | Windows 上的坏字节与换行另立 R20.98（已勾，1e093b42）、R20.102（已勾，854082ac）；测试机控制台本即 UTF-8，`drive.ps1` 那一行之必要未在此机显出 |
| R20.85 | 过审 | 失败的 `--redo` 存下完成项却不存其换页记录 | `tests/perf/test_bench.py` 的 `test_a_failed_redo_keeps_what_it_finished_and_leaves_the_rest_void`；`tasks/reviews/R20.85-r1.md` PASS | 7374b3f3 | — |
| R20.86 | 过审 | `--redo` 点名不存在的项要等其余各项跑完才报错，已完成的又丢 | `tests/perf/test_bench.py` 的 `test_a_redo_naming_an_unknown_case_measures_nothing`；`tasks/reviews/R20.86-r1.md` PASS | 7374b3f3 | — |
| R20.87 | 过审 | check.sh 在非检出顶层的目录上照样通过 | `tests/scripts/check-rules.sh`；`tasks/reviews/R20.87-r2.md` PASS | b5a29d7e | — |
| R20.88 | 过审 | 帧日志把按键的帧记到之前一次什么都没画的点击上 | `a_click_that_drew_nothing_leaves_the_key_its_frame`、`a_gap_drops_every_waiting_press`；`tasks/reviews/R20.88-r2.md` PASS | 20a4946b | — |
| R20.89 | 进行中 | 发布的门不核内核是否在最后一个补丁之后重链 | `tests/scripts/lo-series.sh`；无审查 | ba83800a | 0.1.17：落地即改四棵内核的编号（含 Windows 安装包里的 b8c76f72），定在 0.1.17 之后 |
| R20.90 | 进行中 | 发布的门收下同版本、却量的是别的构建的记录 | 无审查 | 0d3c74ef | 0.1.17：依赖 R20.80 与 R20.89，现有记录皆无 commit、kernel 两项，0.1.17 之后做 |
| R20.91 | 过审 | 发布记录的间隔一行不核其数 | `tests/scripts/release-gate.sh`；`tasks/reviews/R20.91-r1.md` PASS | 3810cace | — |
| R20.92 | 未完 | 读应用日志时坏字节被换掉而不报错 | `tests/perf/test_child.py` 的 `test_a_character_split_across_two_reads_reads_back_exactly`、`tests/perf/test_idle.py`；`tasks/reviews/R20.92-r3.md` FAIL | 35ca233c | Windows 的 Restart Manager 列出打开者而非持锁者，另立 R20.103；不阻 0.1.17（发布的空闲门期间无应用，3b 每个应用恰一个持有者） |
| R20.93 | 过审 | `linux-apprun.sh` 留下 gvfsd-fuse，CI 也从不跑它 | `tests/scripts/linux-apprun.sh`；`tasks/reviews/R20.93-r1.md` PASS | 98938338 | — |
| R20.94 | 进行中 | 由 AppImage 换成包后图标可能仍是旧的 | 无审查 | 7ab117bd | 0.1.17：未做，定在 0.1.17 之后落地 |
| R20.95 | 过审 | Windows 上基准结束应用时连自己一并杀掉 | `tests/perf/test_lineage.py` 的 `test_a_refusal_from_a_process_mid_exit_passes_a_live_one_raises`；`tasks/reviews/R20.95-r3.md` PASS | c671251b | — |
| R20.96 | 过审 | ElyTree 在 Windows 上停 Git 时按过时的父 pid 找进程树 | `a_helper_that_outlives_git_is_ended_too`、`git_gone_from_the_listing_still_judges_its_helpers`（R32.8 换成作业对象后由 `a_process_outside_the_job_is_never_told` 接替）；`tasks/reviews/R20.96-r2.md` PASS | 2a9ef662 | — |
| R20.97 | 未完 | bench 作废了项、却删了自己的换页记录 | `tests/perf/test_kept.py` 的 `test_engines_that_outlive_the_run_keep_samples_and_results`；`tasks/reviews/R20.97-r3.md` FAIL | d51ca1d2 | 余下三处失败路径的边缘另立 R20.100（已勾，72182873） |
| R20.98 | 过审 | Windows 上 `child.run` 遇坏字节不失败 | `tests/perf/test_child.py` 的 `test_run_hands_subprocess_bytes_and_decodes_them_itself`、`test_a_byte_cp1252_reads_but_utf8_refuses_fails_naming_the_command`；`tasks/reviews/R20.98-r1.md` PASS | 1e093b42 | 换行的回归另立 R20.102（已勾，854082ac） |
| R20.99 | 进行中 | 常驻引擎 lok-profile\tmp 下的目录写入时间变了，而我们的东西没碰它们 | 无审查 | 6f7f4a5f | 0.1.17：起因未查明；测试机上 5 分钟的空闲对照里空闲引擎没写 profile，未见违“空闲不做事”的证据 |
| R20.100 | 过审 | bench 失败路径余下的三处会丢证据或顶替原错 | `tests/perf/test_kept.py`；`tasks/reviews/R20.100-r2.md` PASS | 72182873 | — |
| R20.101 | 过审 | Windows 的换页判定把后台写页文件当成换页 | `tests/perf/test_counters.py`；`tasks/reviews/R20.101-r1.md` PASS | 2f4fca18 | —（R20.30 的 Windows 0.1.17 基准照此规则跑完：每项低内存样本 0，34 项皆算数） |
| R20.102 | 过审 | R20.98 使 Windows 上子进程输出的换行成了 CRLF | `tests/perf/test_child.py` 的 `test_crlf_and_lone_cr_read_back_as_text_true_reads_them`、`test_drive_reads_when_a_crlf_helper_sent`；`tasks/reviews/R20.102-r1.md` PASS | 973c0151 | — |
| R20.103 | 进行中 | Windows 的空闲门以 Restart Manager 认持锁者，它列出的是打开者 | 无审查 | 35ca233c | 0.1.17：不阻（发布的空闲门期间无应用）；稳妥的修法要 worker 自己记 pid，在 crates/ 下，须等冻结解除 |
| R20.104 | 进行中 | 验收核对表的余下一列仍引 R20.26 已清掉的阻碍 | `tasks/reviews/R20.104-r2.md` FAIL | 本提交 | — |
| R20.105 | 进行中 | R20.51 的回归测试在 macOS 上败 | `a_macro_link_the_kernel_opens_itself_never_runs`（`crates/ely-lok/src/client/tests/opendoc.rs`）；无审查 | 825948c8 | 改为每项各载一份新的演示稿、编辑前等内核报出编辑；Mac 上原写法是偶发的败，新写法只以连跑 3 次过为证，变异不证它挡得住那一败；Mac 上图像映射问话之后的点击另立 R20.106 |
| R20.106 | 进行中 | macOS：图像映射的宏问话之后，视图里接下来的点击不进编辑 | 无审查 | 825948c8 | 0.1.17：不挡；修在内核（查模态循环的退出与该次按下的鼠标抬起），冻结之后做，新的内核补丁随三端共享引擎重建 |
| C15.1 | 暂缓 | 嵌入 Kigi CLI 作后端，不用 ACP | 无审查 | 2a72332f | 暂缓（用户 2026-11-19），待用户重开 |
| C15.2 | 暂缓 | 工具管理、配置管理、配置保护 | 无审查 | 2a72332f | 暂缓（用户 2026-11-19），待用户重开 |
| C15.3 | 暂缓 | 会话、输入输出、并行运行 | 无审查 | 2a72332f | 暂缓（用户 2026-11-19），待用户重开 |
| C15.4 | 暂缓 | 工具与授权、文件与产物 | 无审查 | 2a72332f | 暂缓（用户 2026-11-19），待用户重开 |
| C15.5 | 暂缓 | 会话恢复、执行控制、历史、用量 | 无审查 | 2a72332f | 暂缓（用户 2026-11-19），待用户重开 |
| C15.6 | 暂缓 | 本地模型、托盘、生命周期 | 无审查 | 2a72332f | 暂缓（用户 2026-11-19），待用户重开 |
| C20.2 | 延后 | 稳定性：磁盘写满、长时编辑、内核崩溃、休眠 | `tests/perf/soak.py`、`tests/perf/pause.py`；无审查 | 36f6df8e | Mac 不能自己醒（`pmset schedule wake` 须 root），未让它休眠；Windows 虚拟机不休眠；C20.2 仍开：R20.54（长段落内存）与真的系统挂起 |
| C22.2 | 过审 | `docs/qa.md`：QA-01 至 QA-28 的证据与缺口 | `docs/qa.md`；`tasks/reviews/C22.2-r2.md` PASS | 10aca431 | 只整理，未重跑；全有证据 0 项，部分 26 项，无证据 2 项（QA-23、QA-24，ElyAgent 暂缓） |
| C23.1 | 过审 | PRD §23 九项工程风险的证据与状态 | `docs/decisions.md` 的 C23.1 一节；`tasks/reviews/C23.1-r2.md` PASS | 21edbbaa | 只整理，未重跑；达到 0 项，部分 8 项，无 1 项（Agent 后端差异）；§23 末段缺升级后须跑哪些回归的规定 |
| C24.1 | 过审 | 交付物：README、构建说明、已知限制、测试报告 | `README.md`、`docs/compatibility.md`；`tasks/reviews/C24.1-r2.md` PASS | d7508015 | Mac 的 build-git 未在独立克隆里跑；Windows、Mac 未起界面；Windows、Mac 的内核已由 R20.26 重建（ElyMark 的那条限制已随 1868d1cc 改写、随 e287f3ce 去掉行尾隐藏单元格一项） |
| R19.2 | 未完 | #83 之二：ElyShow 微软雅黑粗体个别字发细 | 无审查 | 2052193e | 未复现，等报告者的版本、显示语言与文件；补丁 0139 修了一个根因，三端内核已由 R20.26 重建（含 0139），单字发细未在中文界面上复核 |
| R19.3 | 进行中 | 72 条 `[~]` 逐条再审 | `tasks/reviews/R15.11-r4.md`、`tasks/reviews/R15.11c-r4.md` PASS；无审查 | 500f7b74 | 余 R15.11g 一条：第 4 轮 FAIL（`tasks/reviews/R15.11g-r4.md`，补丁 0074 让 `m:lit` 的内容仍当 StarMath 命令读），待改补丁再审；Office 的整份对照未做（R20.67） |
| R19.5 | 过审 | 按键到图块晚一帧：图块到前压住重画与报告 | `a_kernel_change_repaints_and_reports_once_its_shown_tiles_land`、`an_input_landing_before_its_batch_repaints_and_reports_once_its_tiles_land`；`tasks/reviews/R19.5-r2.md` PASS | 905c0d9a | 延迟的绝对值出自多带 65 部词典的内核，不能与基准记录相比，只作有无对照；每跑末尾不足 2 秒的帧未核焦点 |
| R19.6 | 未完 | Windows 0.1.16 基准：首次启动慢与 ElyMail 卡顿 | `tasks/reviews/R19.6-r2.md` PASS | db49e3b9 | ElyPDF 10.9 秒与 11-12 的六次卡顿未复现，原因未明；首次启动的 Defender 扫描待签名（R-02）；分忙与饿交 R20.41（已勾，e89832ae） |
| R19.9 | 进行中 | ElyShow 整组跑时 `animation.add` 偶被拒 | 无审查 | fefebefb | 根因未定：R20.12 加了拒因的日志（补丁 0138），Windows lo-sym 258dcf4d 上整组十遍未复现 |

## R21 外部 PR、新议题与 #107 命令行

R21.38：R21.0 至 R21.43 逐条核对（用户 2026-11-24 定的外部 PR、新议题与 #107 命令行），2026-11-26 据 5c496888 写成。“过审”即 `[x]` 且末轮审查 PASS，“未完”为 `[!]`（未复现，等报告者），“受阻”为等外部条件，“进行中”为 `[ ]`。证据列该条的提交里新加或改过、今日树里仍在的测试（带测试属性的函数或 `tests/perf` 的 `def test_`，至多两个），没有时列该条点名的测试文件或脚本，组件库的写明；再列已入库的末轮审查。“末次提交”为提交说明点名该编号的最后一个，PR 为其合并提交。所引测试、路径与审查结论由脚本逐个核对（`.work/R21/r2138-evidence.py`，本机，未入库）。本表不重跑测试。

| 编号 | 状态 | 事 | 证据 | 末次提交 | 未验证或余下 |
| --- | --- | --- | --- | --- | --- |
| R21.0 | 过审 | deny 两条新公告与 Windows clippy | `scripts/deny.sh`；`tasks/reviews/R21.0-r1.md` PASS | f220e7dd | — |
| R21.1 | 过审 | PR #97 清除格式、字号增减、更改大小写、格式刷、段落底纹 | `a_paragraph_takes_shading`、`shading_colors_the_paragraph_not_its_letters`；`tasks/reviews/R21.1-r3.md` PASS | b97b13f2 | 句首大写在句点后跟小写时不断句，另立 R21.7a（已过审） |
| R21.2 | 过审 | PR #98 插入符号、文本框与基本形状 | `case_rows_and_a_symbol_change_the_saved_text`、`a_symbol_without_a_document_says_so`；`tasks/reviews/R21.2-r2.md` PASS | a10ac70a | — |
| R21.3 | 过审 | PR #99 加上与去掉水印 | `a_watermark_goes_into_the_page_and_comes_out`、`a_watermark_is_added_and_removed`；`tasks/reviews/R21.3-r2.md` PASS | df91d9f7 | — |
| R21.4 | 过审 | PR #100 Linux 缺的 Word 字体以最近的随附字体画 | `missing_word_fonts_draw_as_the_nearest_free_font`；`tasks/reviews/R21.4-r2.md` PASS | 61b84fc6 | —（三端重建的共享引擎上补跑过） |
| R21.5 | 过审 | PR #101 内核随附 Roboto，字体由脚本照清单取 | `scripts/fetch-fonts.sh`、`tests/scripts/fetch-fonts-rules.sh`；`tasks/reviews/R21.5-r3.md` PASS | 6f2da8de | —（三端重建的共享引擎上补跑过） |
| R21.6 | 过审 | PR #102 内核随附五个西文家族 | `the_free_fonts_are_not_missing_but_an_unknown_font_is`；`tasks/reviews/R21.6-r1.md` PASS | ec690ea6 | —（三端重建的共享引擎上补跑过） |
| R21.7 | 过审 | PR #104 内核随附 Noto 中文字体与中文别名 | `apps/ely-doc/src/tests/fonts/stand_ins.rs`；`tasks/reviews/R21.7-r2.md` PASS | 31f81e9e | —（安装包增量实测 xz 后 31.9 MB） |
| R21.7a | 过审 | 句首大写照 Word 断句（补丁 0147） | `every_full_stop_starts_a_sentence`、`a_selection_inside_sentences_changes_only_itself`；`tasks/reviews/R21.7a-r1.md` PASS | 6c8e2e5a | — |
| R21.8 | 过审 | PR #105 导出为 Markdown 交 ElyMark 打开 | `a_document_exports_as_markdown`、`an_open_document_is_not_overwritten_by_the_export`；`tasks/reviews/R21.8-r2.md` PASS | b5059ca9 | — |
| R21.9 | 过审 | PR #106 字号框箭头按一磅增减（组件库 `Combobox::steps`） | `the_size_arrows_send_a_point_up_and_down`、`the_arrows_step_one_point_within_the_limits`；`tasks/reviews/R21.9-r2.md` PASS | f9496b3d | — |
| R21.10 | 过审 | PR #108 ElyTable 边框样式、粗细与颜色 | `another_workbook_is_not_restyled`、`edges_follow_the_marks`；`tasks/reviews/R21.10-r2.md` PASS | f22b489b | 两个下拉在 AX 里无名，R21.37f 补上（已过审） |
| R21.11 | 过审 | PR #109 ElyTable 复制区域的静止虚线框 | `the_range_holds_every_selected_rect`、`copied_cells_keep_a_still_outline_until_an_edit_or_escape`；`tasks/reviews/R21.11-r1.md` PASS | a9ed1ce7 | — |
| R21.12 | 过审 | #94 AUR：`ely-office-bin` 的 PKGBUILD 由 `packaging/aur.sh` 生成 | `tests/scripts/aur.sh`；`tasks/reviews/R21.12-r1.md` PASS | 0db6771d | 推上 AUR 见 R21.12b；#94 未关 |
| R21.12b | 受阻 | #94 推上 AUR | 无测试；无审查 | - | 受阻：AUR 新账号注册暂停（用户 2026-11-25 实测），等注册重开、用户登记 Omarchy 的公钥 |
| R21.12a | 过审 | 竖向滚动条不再压在内容上（组件库 `ScrollArea` 留槽） | 组件库 `crates/ely-core/src/layout/scroll/tests/gutter.rs`；`tasks/reviews/R21.12a-r1.md` PASS | f7d53afc | — |
| R21.13 | 过审 | #110 Aptos、Arial Nova 的替换字体（补丁 0149） | `missing_office_fonts_draw_as_a_sans_of_like_width`；`tasks/reviews/R21.13-r4.md` PASS | 4b9e399b | — |
| R21.14 | 过审 | #93 ElyMark 表格长格里的查找命中可见（组件库） | 组件库 `crates/ely-core/src/forms/tests/shown.rs`、组件库 `crates/ely-documents/src/document/tests/found.rs`；`tasks/reviews/R21.14-r1.md` PASS | 2cf7422f | — |
| R21.15 | 过审 | #86 ElyTable 单元格字体与字号：核对发布版后关闭 | 核对发布版，无测试；`tasks/reviews/R21.15-r1.md` PASS | 5bfbd570 | —（无代码改动） |
| R21.16 | 未完 | #83 ElyShow 微软雅黑粗体个别字发细 | 探针未入库；`tasks/reviews/R21.16-r1.md` PASS | bb2d9f4e | 未复现，未修：“施”取了微软雅黑 Light；未试系统区域设置改 zh-CN 与真微软拼音经 GPUI 输入；已向报告者要 0.1.17 下的结果、文件与区域设置，#83 未关 |
| R21.17 | 过审 | #84 ElyPDF 缩略图列表的滚动条；左面板让出拉宽把手 | `the_page_list_has_a_bar_that_rolls_it`、`the_left_panel_ends_where_its_grip_begins`；`tasks/reviews/R21.17-r1.md` PASS | 6576acce | — |
| R21.18 | 过审 | #95 ElyMail 未读筛选下点开的邮件留在列表里 | `a_held_message_stays_though_it_no_longer_fits_the_filter`、`a_message_opened_under_unread_stays_until_the_filter_changes`；`tasks/reviews/R21.18-r2.md` PASS | b87d949b | — |
| R21.19 | 过审 | #96 同一地址不同收信服务器是两个账户（库 V19） | `one_address_on_two_servers_is_two_accounts`、`an_older_store_keeps_its_vault_names_and_ids`；`tasks/reviews/R21.19-r1.md` PASS | abd73e2e | — |
| R21.19a | 未完 | ElyMail 侧栏与列表的字下缘被截 | 探针未入库；`tasks/reviews/R21.19ab-r2.md` PASS | 4374281c | 未复现，未修：Mac 2x、Windows 1x 五种字号、Omarchy 1x/1.25x/1.6x 实画皆不截；已向用户要系统、缩放、界面字体与整窗截图 |
| R21.19b | 未完 | ElyMail 未读数不在徽章正中 | 探针未入库；`tasks/reviews/R21.19ab-r2.md` PASS | 4374281c | 未复现，未修：同 R21.19a 的环境下上下差 0–1 像素（Windows 字号 14 以上偏上），左右差来自字形留白；随 R21.19a 一并要环境与截图 |
| R21.20 | 过审 | #92 ElyMark 查找命中醒目、居中、边上标出（组件库） | 组件库 `crates/ely-documents/src/document/tests/found.rs`；`tasks/reviews/R21.20-r3.md` PASS | e5364269 | — |
| R21.21 | 过审 | #85 ElyMark 整体字号：核对发布版后关闭 | 核对发布版，无测试；`tasks/reviews/R21.21-r1.md` PASS | 35a443d0 | —（无代码改动） |
| R21.22 | 过审 | 无 `USERNAME` 等变量时引擎照起（系统取登录名） | `the_account_names_itself_without_its_environment`；`tasks/reviews/R21.22-r1.md` PASS | 30763e1b | Omarchy 构建容器里 uid 1000 无 passwd 条目，改前改后都取不到名字（容器的事，主机上过） |
| R21.23 | 过审 | `ely-*-start` 在应用起不来时非零退出 | `an_app_that_fails_before_its_window_fails_the_launcher`、`an_app_that_fails_after_the_splash_hid_still_fails_the_launcher`；`tasks/reviews/R21.23-r2.md` PASS | 7f8fbcaf | — |
| R21.24 | 过审 | 一个窗口的应用收到 `--new-window` 照开文件 | `a_one_window_app_keeps_the_files_and_drops_the_flag`；`tasks/reviews/R21.24-r1.md` PASS | 59947ac8 | — |
| R21.25 | 过审 | 命令行共通约定与 `open`、`new`、`export`、`docs`、`save` | `open_loads_once_and_export_writes_a_copy`、`verbs_stand_before_the_noun_and_files_become_absolute`；`tasks/reviews/R21.25-r2.md` PASS | ca89e9fd | — |
| R21.26 | 过审 | ElyTable `range get|set`（补丁 0150） | `a_range_reads_and_writes_by_address_in_one_undo_step`、`a_block_set_from_outside_reads_back_and_undoes_in_one_step`；`tasks/reviews/R21.26-r1.md` PASS | 3c3d4dd2 | — |
| R21.27 | 过审 | ElyTable `sheet`、`rows`、`columns`、合并（补丁 0151） | `sheets_rows_columns_and_merges_change_by_address_one_undo_step_each`、`structure_set_from_outside_shows_in_the_tabs_and_undoes`；`tasks/reviews/R21.27-r2.md` PASS | a017af11 | — |
| R21.27a | 过审 | `table-cli.sh` 的保存重叠检查改查日志次序 | `tests/scripts/table-cli.sh`；`tasks/reviews/R21.27a-r1.md` PASS | c6b87f11 | — |
| R21.28 | 过审 | ElyTable `format` 属性表（补丁 0152） | `the_kernel_gets_checked_lines_and_the_file_made_absolute`、`borders_expand_and_a_named_edge_overrides`；`tasks/reviews/R21.28-r2.md` PASS | 2727a753 | — |
| R21.28a | 过审 | structure 测试的冻结等待等行、列两个状态 | `crates/ely-lok/src/client/tests/by_structure.rs`；`tasks/reviews/R21.28a-r1.md` PASS | 85be0b56 | — |
| R21.29 | 过审 | ElyDoc `text replace` 带换行、`text append`、`text get --json`（补丁 0153） | `every_mapped_command_reaches_the_kernel_and_reports_state`、`without_a_break_the_plain_replace_stays`；`tasks/reviews/R21.29-r1.md` PASS | 6bdb837c | — |
| R21.30 | 过审 | ElyDoc `format` 按原文设格式与段落样式（补丁 0154） | `pairs_become_the_kernels_seven_fields`、`a_bad_find_or_pair_is_refused`；`tasks/reviews/R21.30-r1.md` PASS | 8a1d1db3 | — |
| R21.31 | 过审 | ElyDoc `table insert`（补丁 0155） | `data_becomes_the_kernels_rows_and_cells`、`bad_data_or_flags_are_refused`；`tasks/reviews/R21.31-r2.md` PASS | 4a42302b | — |
| R21.32 | 过审 | ElyDoc `image insert` | `the_picture_goes_as_a_url_with_its_width_in_twips`、`a_missing_picture_bad_width_or_flags_are_refused`；`tasks/reviews/R21.32-r1.md` PASS | 248a1fd4 | — |
| R21.33 | 过审 | ElyShow `slide list|add|duplicate|delete|move` | `the_names_follow_the_kernel_layouts`、`requests_carry_numbers_and_the_layout_id`；`tasks/reviews/R21.33-r1.md` PASS | 4baf2c06 | — |
| R21.34 | 过审 | ElyShow `text set`、带换行的 `text replace`、`notes get|set` | `requests_check_the_box_and_number`、`boxes_must_be_there_and_of_one_look`；`tasks/reviews/R21.34-r1.md` PASS | 2119937d | — |
| R21.35 | 过审 | ElyShow `image insert` | `the_picture_goes_as_a_url_with_its_slide_and_width`、`a_missing_picture_bad_slide_width_or_flags_are_refused`；`tasks/reviews/R21.35-r1.md` PASS | 60b41924 | — |
| R21.36 | 过审 | ElyMark `text set`、`text append` | `set_and_append_are_one_step_each_and_keep_the_line_endings`；`tasks/reviews/R21.36-r1.md` PASS | 70511930 | — |
| R21.37 | 过审 | 命令行收口：help 四节、常设决定、官网页；#107 关闭 | `tests/scripts/doc-cli.sh`、`tests/scripts/table-cli.sh`；`tasks/reviews/R21.37-r2.md` PASS | cf2e2c9b | —（ElyPDF 不设命令行是有意不做） |
| R21.37b | 过审 | #112 选区内字号不一时字号框为空 | `a_line_of_two_sizes_reads_mixed_either_way`、`a_line_of_two_sizes_reads_mixed_from_either_end`；`tasks/reviews/R21.37b-r1.md` PASS | 030dffff | 报告未写版本，按 v0.1.16 及以前的行为推断；macOS 未跑（见表下） |
| R21.37c | 过审 | #111 长 Word 文件排出首页即可用（补丁 0160，Writer 不再整篇 Repaginate） | `a_long_document_loads_before_its_layout_ends`；`tasks/reviews/R21.37c-r1.md` PASS | 041c754f | 报告者的原文件不能外发、版本未写，以同量级样本在 7877 实测；macOS 未跑（见表下） |
| R21.37d | 过审 | #113 双页视图封面单排、成对翻页；三端量滚动帧时 | `side_by_side_turns_a_pair_and_the_cover_stands_alone`、`a_book_shows_the_cover_alone_then_pairs`、`tests/perf/pdfscroll.py`；`tasks/reviews/R21.37d-r1.md` PASS | 3891e8b9 | 双页一半做完；卡顿一半未在报告者的环境复现、未修（见表下）：ElyPDF 帧绘制 2–4 ms、无丢帧，7877（WARP）受 DwmFlush 约 45 Hz 限、Omarchy（llvmpipe）CPU 光栅，软件渲染下达不到 120 FPS；真 120 Hz 显示器未测 |
| R21.37e | 过审 | #114 单页视图滚过页边翻页，方向键各视图可用 | `a_single_page_turns_when_the_wheel_goes_past_it`、`arrows_scroll_and_turn_in_every_view`；`tasks/reviews/R21.37e-r1.md` PASS | c930f690 | 真机触控板未试（Mac 上系统级滚轮探测过） |
| R21.37a | 过审 | `gpui-pre` 升到 0.3.14，组件库与 GPUI Kit 0.11.0 并存 | `scripts/vendor-gpui.sh`（已移除）（`check`）、`tests/scripts/macos-names.sh`；`tasks/reviews/R21.37a-r1.md` PASS | 34a711ee | 未以 VoiceOver 亲听（AX 树经 `macos-names.sh` 核过） |
| R21.37f | 过审 | ElyTable 边框样式与粗细两个下拉有读屏名 | `tests/scripts/macos-names.sh`；`tasks/reviews/R21.37f-r1.md` PASS | c9a53564 | Windows、Linux 的无障碍脚本不核控件名，未跑 |
| R21.37g | 过审 | Omarchy 上四条单测失败（main 上同败）：两条中文字体测试放宽到 Linux 上同类的系统字体，ElyMark 替身移到子进程 | `a_file_open_in_elymark_is_not_overwritten`、`a_missing_chinese_font_falls_to_a_text_face_of_its_kind`；`tasks/reviews/R21.37g-r1.md` PASS | 57422954 | `stand_ins` 今日三遍不复现，R21.37c 时的失败未归因 |
| R21.37h | 过审 | `*-cli.sh` 收尾与重启前等 LOK worker 退出 | `tests/scripts/lok-workers.sh`；`tasks/reviews/R21.37h-r1.md` PASS | 60f9c085 | — |
| R21.37i | 过审 | main 上 `pr.yml` 自 R21.37d 起全红：三处本机证据补标，`vendor-gpui.sh`（已移除） 的临时仓不随本机 Git 改行尾 | `scripts/vendor-gpui.sh`（已移除）、`tests/scripts/records.py`；`tasks/reviews/R21.37i-r1.md` PASS | 27d5c803 | — |
| R21.38 | 过审 | 本表与顾问终审 | 无测试；`tasks/reviews/R21.38-r1.md` PASS | 6f8cce58 | — |
| R21.39 | 过审 | PR #115 Office 存盘时 PNG、JPEG 只存不压（补丁 0161） | `office_saves_store_png_and_jpeg_without_deflating`；`tasks/reviews/R21.39-r1.md` PASS | 2cddcc98 | macOS 未跑（见表下）；在 Microsoft Office 里打开存出的文件未试 |
| R21.40 | 过审 | PR #116 Linux 引擎缓存大图的缩放副本（补丁 0162–0169，上游回移） | `an_edited_large_picture_paints_as_a_fresh_load_does`；`tasks/reviews/R21.40-r1.md` PASS | 5c17f0be | 重绘耗时未在此重测（PR 在 6c8e2e5a 上量）；macOS 未跑（见表下） |
| R21.41 | 过审 | ElyShow 三条视频测试在 Omarchy 上失败：机器缺 gst-plugins-good、gst-libav；测试改为见到提示即报原因 | `the_next_slide_hands_the_last_picture_on`；`tasks/reviews/R21.41-r1.md` PASS | 0405098d | — |
| R21.42 | 进行中 | 验收表补 R21.39–R21.43 五行 | 无测试；审查随本条 | 本提交 | — |
| R21.43 | 过审 | PR #117：ElyPDF 审阅副本的独立 Python 示例（PyMuPDF） | `examples/pdf-review/test_review.py`；`tasks/reviews/R21.43-r1.md` PASS | 5c496888 | CI 不跑 `examples/` 的测试；只在 Omarchy 与 7877 的独立 venv 上跑过；macOS 未试 |

macOS：补丁 0150 至 0169（R21.26–R21.37c、R21.39、R21.40 的内核改动）只在 Omarchy 与 7877 的内核上建过、测过；Mac 的共享引擎停在 142 个补丁（R21.13 时重建），发布前须先以全部补丁重建再跑带内核的测试。

`[!]` 与未复现（皆未修，等报告者或用户的环境与材料）：

- R21.16 #83 ElyShow 微软雅黑粗体个别字发细：发细的字取了微软雅黑 Light 字面；7877 上四种输入路径、中文语言包与 zh-CN 区域格式下皆不复现；未试系统区域设置（要重启测试机）与真微软拼音经 GPUI 输入。#83 已留言要材料，未关。
- R21.19a ElyMail 侧栏与列表的字下缘被截：三端、多种缩放与字号实画皆不截。
- R21.19b ElyMail 未读数不在徽章正中：同上环境下不偏下；只 Segoe UI 下“999+”偏下 1 像素，与报告不符。
- R21.37d #113 的卡顿一半（条目本身过审，双页一半做完）：报告者的平台未知，未在其环境复现，ElyPDF 不改代码；软件渲染（WARP、llvmpipe）下达不到 120 FPS 的常设要求。#113 已关，回复请报告者在新版仍卡时重开并附系统、显卡、版本与样本。

靠推断的：R21.37b（#112 报告未写版本）、R21.37c（#111 原文件不能外发、版本未写），皆以同类样本复现并修。

仍开着：R21.12b（#94 推上 AUR，受阻于 AUR 暂停注册）。

顾问 (c) 的几次问询（R21.16、R21.19a/b、R21.20、#113）未得答复，各条照自己的判断定，各条目里写明。

GitHub 核对（2026-11-26，`gh`）：PR #97、#98、#99、#100、#101、#102、#104、#105、#106、#108、#109、#115、#116、#117 皆已合并，各有一条致谢并写明合并提交；议题 #84、#85、#86、#92、#93、#95、#96、#103、#107、#110、#111、#112、#113、#114 皆已关闭，末条为致谢回复；#83、#94 开着，末条为现状与所需材料。无开着的 PR。

`pr.yml`：main 自 R21.37d（3891e8b9）至 R21.37h（60f9c085）的推送皆败，交付前查出，由 R21.37i 修好。

顾问终审（2026-11-25，(d)）：除三条 `[!]` 与 R21.12b 外目标达成；已勾的条目无须重开或改标 `[!]`。所提四处缺口已照办：上面的 macOS 一段；Omarchy 上四条失败与 `*-cli.sh` 收尾的竞争另立 R21.37g、R21.37h 并做完；R21.37d 的卡顿一半列入未复现；R21.37b、R21.37c 写明靠推断。顾问未重跑测试、未逐个核对测试名（本表由脚本核对）。

## R22 至 R24 0.1.18：ElyMail 字形、议题 #118–#130、#140、#141 与 PR #131–#142

R22.7：R22.1 至 R24.2c 逐条核对（用户 2026-11-26 定 R22 修完即发 0.1.18，同日定先做 R23 的新议题与 PR，2026-11-27 R24 再收 #134–#142），2026-11-27 据 6f225a14 写成，发布后据 14bedab3 补。状态、证据与“末次提交”的写法同 R21 一节；PR 的测试取其合并提交里新加的。本表不重跑测试。

| 编号 | 状态 | 事 | 证据 | 末次提交 | 未验证或余下 |
| --- | --- | --- | --- | --- | --- |
| R22.1 | 过审 | R21.19a、b：Windows 上 ElyMail 字下缘被截、未读数偏下（gpui 补丁 0016，行不含字体的行距） | `a_line_keeps_the_font_ascent_and_descent_without_its_gap`；`tasks/reviews/R22.1-r1.md` PASS | 47f18f3f | — |
| R22.2 | 过审 | #118 批注对应的正文高亮，选中的更深，表格里同样 | `commented_words_in_a_table_cell_wash_and_the_picked_thread_darkens`；`tasks/reviews/R22.2-r3.md` PASS | be9ed4d5 | — |
| R22.3 | 过审 | #120 ElyMark 网络图片：手动载入、设置里自动载入，默认关，走系统代理 | `web_pictures_wait_until_asked_then_draw`、`the_web_setting_reaches_every_tab_and_is_kept`；`tasks/reviews/R22.3-r1.md` PASS | a152299f | — |
| R22.4 | 过审 | #121 开修订时替换写进已删除的文字（补丁 0170） | `replace_leaves_tracked_deletions_alone`；`tasks/reviews/R22.4-r1.md` PASS | a6ff95bb | 黑屏与 `saveAs failed` 在 macOS、Windows 未复现 |
| R22.5 | 过审 | #119 macOS 常见格式的专用文档图标 | `tests/scripts/icons.sh`、`tests/scripts/types.sh`；`tasks/reviews/R22.5-r2.md` PASS | 549e092a | 升级的用户在系统刷新图标缓存前可能仍见旧图 |
| R22.5a | 未完 | #124 Windows 上开修订连续替换后整页变黑、CANTWRITE | 无新测试（未复现）；`tasks/reviews/R22.5a-r3.md` PASS | f28f8ea8 | 7877 上照报告重放数百次未复现；#124 开着，等报告者以 0.1.18 重试 |
| R22.6 | 过审 | 发布 0.1.18 | `scripts/release-gate.py 0.1.18`、`scripts/compatibility.py --check` 过；`tasks/reviews/R22.6-r5.md` PASS | 14bedab3 | 标签 v0.1.18 在 be9ed4d5，发布记录 ad938b0c；`nix/release.json` 仍是 0.1.16（SF.26）；装后首开量自标签前的树，见 `docs/releases/0.1.18.md` |
| R22.7 | 过审 | 本节与顾问 (d) 终审 | 本表；`tasks/reviews/R22.7-r1.md` PASS | 本提交 | — |
| R23.0a | 过审 | PR #131 自带 `+` 键的布局下 Ctrl + 放大（ElyDoc、ElyTable、ElyShow） | `the_menu_shows_equals_and_minus_and_every_zoom_key_works`（R23.0b 以它取代 #131 的 `plus_and_equals_both_zoom_in`）；`tasks/reviews/R23.0a-r1.md` PASS | 72431273 | — |
| R23.0b | 过审 | PR #133 同一缺陷在 ElyPDF；Linux 小键盘 + − | `the_menu_shows_equals_and_minus_and_every_zoom_key_works`；`tasks/reviews/R23.0b-r3.md` PASS | d20baa44 | — |
| R23.0c | 过审 | PR #132 ElyDoc 导出 PDF、Word、ODT、RTF、纯文本、EPUB、Markdown | `each_format_writes_a_copy_and_the_tab_stays`、`the_open_file_is_never_the_offered_name`；`tasks/reviews/R23.0c-r2.md` PASS | 47f18f3f | — |
| R23.1 | 过审 | #129 Windows 上 ElyDoc 复制的正文贴到别处没有文字 | `every_clipboard_chord_is_elys_own_action`、`insert_and_delete_chords_use_the_system_clipboard`；`tasks/reviews/R23.1-r1.md` PASS | f2999db0 | — |
| R23.2 | 未完 | #128 全选设字号后部分数字字号不变 | 无新测试（未复现）；无审查 | 6f0acddd | 真内核上五种数字存法、阿拉伯—印度数字、编号与域皆随之变；#128 开着，等报告者的文件 |
| R23.2a | 过审 | 查找与 `text replace` 跨修订删除匹配（补丁 0171） | `a_tracked_deletion_inside_a_phrase_does_not_stop_the_match_or_move_the_cursor`；`tasks/reviews/R23.2a-r2.md` PASS | 676c8e79 | — |
| R23.2b | 过审 | 数千条修订时 `text get` 不再占住内核（补丁 0172） | `thousands_of_tracked_deletions_read_quickly`、`the_body_reads_as_the_flat_copy_does_and_the_cursor_stays`；`tasks/reviews/R23.2b-r1.md` PASS | 5c999d9b | — |
| R23.3 | 过审 | #124 移到 R22.5a | 无代码改动 | — | 见 R22.5a |
| R23.4 | 过审 | #123 编辑与删除批注，一步撤销，DOCX 往返 | `comments_edit_and_delete_one_undo_step_each_and_docx_keeps_them`；`tasks/reviews/R23.4-r2.md` PASS | c668da1c | — |
| R23.5 | 过审 | #130 多级列表样式，降级照所选样式编号（补丁 0174） | `each_scheme_numbers_the_levels_and_word_keeps_it`、`schemes_spell_ten_levels_and_repeat`；`tasks/reviews/R23.5-r1.md` PASS | c11bb883 | — |
| R23.6a | 过审 | #122 悬停显示修订人，上一条、下一条修订与批注 | `arrows_step_through_changes_and_comments_and_hover_names_the_author`、`steps_follow_reading_order_and_wrap`；`tasks/reviews/R23.6a-r1.md` PASS | 50725491 | — |
| R23.6b | 过审 | #122 按修订人筛选与计数 | `revisers_are_counted_and_filtered`、`a_reviser_filter_counts_and_steps_only_their_changes`；`tasks/reviews/R23.6b-r1.md` PASS | 47f18f3f | — |
| R23.7 | 过审 | #125 正文里就地接受或拒绝一条修订 | `the_change_card_opens_on_a_move_not_on_typing_and_decides_one_change`；`tasks/reviews/R23.7-r2.md` PASS | 95b6d236 | — |
| R23.8a | 过审 | #126 带标记、原始、最终三种视图，只改显示 | `the_three_views_show_the_document_and_keep_every_change`、`a_read_only_view_takes_no_keys_until_released`；`tasks/reviews/R23.8a-r2.md` PASS | 45f09e13 | — |
| R23.8b | 过审 | #126 只显示修订：“原文 → 新文”带段落，可跳回 | `touching_deletes_and_inserts_pair_in_text_order`、`changes_only_pairs_a_replacement_with_its_paragraph`；`tasks/reviews/R23.8b-r1.md` PASS | a5d38c78 | — |
| R23.9a | 过审 | #127 全部替换说替换了几处，零处也说（补丁 0177） | `replace_all_counts_come_only_from_search_results`；`tasks/reviews/R23.9a-r1.md` PASS | db4c1519 | — |
| R23.9b | 过审 | #127 导出格式随 #132 已有 | 核对，无测试；`tasks/reviews/R23.9b-r1.md` PASS | b6bbd883 | —（无代码改动） |
| R23.9c | 过审 | #127 Windows 打印前预览各页（五个应用） | `a_windows_print_shows_its_pages_then_prints`、`each_page_becomes_a_picture_at_its_size`；`tasks/reviews/R23.9c-r1.md` PASS | eb7a9275 | — |
| R23.9d | 未完 | #127 打开大文件卡顿 | 无（等材料）；无审查 | 53d9bfe3 | 已向报告者要文件大小与电脑配置；#127 开着 |
| R24.0a | 过审 | PR #134 ElyShow 状态栏“放映”，从当前幻灯片起 | `present_plays_from_the_slide_on_screen`；`tasks/reviews/R24.0a-r1.md` PASS | 0d06b588 | — |
| R24.0b | 过审 | PR #135 实时记分板（ElyTable 经实例门给出已开的表；补丁 0178 清空幻灯片） | `an_unsaved_book_is_listed_and_read_by_its_key`、`linking_empties_each_new_slide_and_keeps_later_additions`；`tasks/reviews/R24.0b-r1.md` PASS | 612935c9 | — |
| R24.0c | 过审 | PR #136 幻灯片倒计时；只在显示的秒数变时重绘 | `a_running_countdown_wakes_only_when_its_second_changes`；`tasks/reviews/R24.0c-r2.md` PASS | e6bdfa6a | — |
| R24.0d | 过审 | PR #137 记分板链接与倒计时随 .pptx、.odp 存（zip 注释） | `another_programs_comment_is_kept_and_never_written_over`；`tasks/reviews/R24.0d-r2.md` PASS | 36af2613 | PowerPoint 打开存回不提示修复，但丢掉这些内容（帮助里写明） |
| R24.0e | 过审 | PR #138 倒计时与记分板同屏，F 交换主次 | `the_focus_swaps_in_the_editor_for_good_and_in_a_show_for_itself`；`tasks/reviews/R24.0e-r1.md` PASS | bd2934fc | — |
| R24.0f | 过审 | PR #139 倒计时变色、到时效果与声音；效果静止约 10 秒 | `the_effect_shows_only_its_while`、`a_done_countdown_rings_once`；`tasks/reviews/R24.0f-r1.md` PASS | ffe5e346 | 声音随系统静音未亲耳核对；警示色固定，原因在 `docs/gaps.md` |
| R24.0g | 过审 | PR #142 ElyPDF 选中的文字不被选区色盖住 | `ink_turns_white_and_paper_takes_the_fill`、`a_pale_selection_colour_is_darkened_for_white`；`tasks/reviews/R24.0g-r1.md` PASS | 4a0ee522 | 墨多于纸的行（极粗大标题）会反色，未手试 |
| R24.1 | 过审 | #140 比较时略去两份共有的旧修订，相同即提示（补丁 0179） | `compare_leaves_out_changes_both_files_hold`、`an_identical_copy_with_the_same_changes_shows_no_difference`；`tasks/reviews/R24.1-r1.md` PASS | cba4ca04 | 未在无 0179 的内核上确认两测试会败 |
| R24.2a | 过审 | #141 拖行号、列标连选整行整列 | `dragging_across_headers_selects_whole_columns_and_rows`；`tasks/reviews/R24.2a-r1.md` PASS | 41d07613 | gpui 无 Excel 的箭头指针，行号列标上为手形 |
| R24.2b | 过审 | #141 填充柄：单个数字复制，Ctrl（macOS ⌥）互换 | `one_plain_number_copies_and_the_toggle_swaps`、`one_number_fills_as_a_copy_and_ctrl_counts_on`；`tasks/reviews/R24.2b-r1.md` PASS | fefe3424 | Excel for Mac 用的是否 ⌥ 未核实 |
| R24.2c | 过审 | #141 复制的单元格另带一张选区图（vendor 的 arboard 一次写齐） | `copied_flavors_pick_the_richest_clip`、`each_kind_round_trips`；`tasks/reviews/R24.2c-r2.md` PASS | 6f225a14 | 未贴进真实聊天软件；三端剪贴板格式已核 |

内核：补丁至 0179（172 个）；Omarchy 的内核曾在测试里本机重建 sc、sd、sfx2、sw，13 个库要到 GLIBC_2.44，发布前删去在 AlmaLinux 8 容器里重建，无一超 2.28；Windows、两台 Mac 的共享引擎各以 `build-libreoffice.sh` 补到 172 个并 `--check` 过。

GitHub 核对（2026-11-27，`gh`）：PR #131 至 #139、#142 皆已合并，各有致谢写明合并提交；议题 #118 至 #123、#125、#126、#129、#130、#140、#141 皆已关闭；#124、#127、#128 开着，各等报告者。

`pr.yml`：main 自 R24.1（784c0da6）至 R24.2c 的推送皆败，因 `docs/compatibility.md` 仍写 171 个补丁；发布前查出，8940de2d 改正后过。

## R25 0.1.18 之后的议题 #143–#148

2026-11-27 据 2ae0d6f7 写成，写法同上一节。

| 编号 | 状态 | 事 | 证据 | 末次提交 | 未验证或余下 |
| --- | --- | --- | --- | --- | --- |
| R25.1 | 未完 | #144 存 xlsx 把“常规”写成字面格式代码 | 无新测试（未复现）；无审查 | b4cc5ac3 | Omarchy 两种区域、7877 的 en-US 与 zh-CN 都写 `General`；#144 开着，等报告者的原文件与系统语言区域 |
| R25.2a | 过审 | #146 存 xlsx 列宽每存一次变窄（补丁 0180） | `xlsx_column_widths_survive_two_saves_in_a_warm_worker`；`tasks/reviews/R25.2a-r1.md` PASS | bfd94148 | macOS 未跑（见表下）；Windows 重建后只跑 ely-lok 453（含 `widths.rs`）与 ely-doc 200，未跑 ely-table，未在 Excel 里开 |
| R25.2b | 未完 | #146 存 xlsx 行高写成显式值 | 无新测试（未复现）；无审查 | b4cc5ac3 | 两端冷热 worker 都写 `ht="14.5" customHeight="false"`；#146 开着，等报告者的文件 |
| R25.3 | 过审 | #145 批注侧栏单条右键：回复、解决、删除 | `one_thread_resolves_in_one_undo_step_and_the_rest_stays`；`tasks/reviews/R25.3-r2.md` PASS | 3cb8844f | macOS 未跑（见表下） |
| R25.4 | 过审 | #148 删除所有批注，先问，一步撤销（补丁 0182） | `every_comment_goes_after_asking_and_one_undo_brings_them_back`；`tasks/reviews/R25.4-r2.md` PASS | e37d5806 | macOS 未跑（见表下） |
| R25.5 | 过审 | #143 修订下删掉的字即时移出正文，开关可改回划线（补丁 0183） | `tracked_deletions_reflow_unless_struck_in_place`、`the_markup_switch_strikes_deletions_in_place_or_takes_them_out`；`tasks/reviews/R25.5-r1.md` PASS | 33f90c22 | macOS 未跑（见表下） |
| R25.6 | 过审 | #147 右键自动编号：重新开始、继续、设值、单项样式（补丁 0184） | `one_item_restarts_continues_and_takes_its_own_style`、`a_numbered_item_offers_numbering_and_takes_a_value`；`tasks/reviews/R25.6-r1.md` PASS | 2ae0d6f7 | 单项样式存的 DOCX 在 Word 里的显示未验证；存 DOC 不保留；macOS 未跑（见表下） |

内核：补丁至 0184（177 个）。Omarchy 在 AlmaLinux 8 容器里建；Windows 共享引擎 2026-11-27 以 0184 重建，ely-lok 453、ely-doc 200 过；两台 Mac 的共享引擎未建（7885 拒绝连接），发下一版前须建。

GitHub 核对（2026-11-27，`gh`）：无开着的 PR；#143、#145、#147、#148 已关闭，各有致谢写明提交；#144、#146 开着，各等报告者。

`pr.yml`：33f90c22、658c1483 与 80cd6234 的推送败于规则检查（五条注释超十个字、TASKS.md 两处本机证据未标），2ae0d6f7 改正。

顾问终审（2026-11-27，(d)）：除等报告者的 #144、#146 行高、#128、#127、#124、#83，已有的 `[!]`，用户说跳过的 #94，暂缓的 C15，与发下一版前两台 Mac 共享内核以 0180–0184 重建外，目标达成；R22 至 R25 已勾的条目无须重开或改标 `[!]`。所提缺口已照办：R22.6、R22.7 两行与本节写成的提交，R23.2 等六行的末次提交，R25 各行补 macOS 未跑，R25 的 `pr.yml` 一句补 80cd6234；R25.1、R25.2b 照旧例改标 `[!]`。

## R26 R25 之后的 PR #149

2026-11-27 写成，写法同上一节。

| 编号 | 状态 | 事 | 证据 | 末次提交 | 未验证或余下 |
| --- | --- | --- | --- | --- | --- |
| R26.0 | 过审 | PR #149 Linux 打印：标准纸带 `PPDName`，CUPS 收到纸名而非自定义尺寸 | `standard_papers_carry_their_ppd_names`；`tasks/reviews/R26.0-r1.md` PASS | cbdb28ff | 未接打印机实印（作者改坏任务的 PageSize 为 A4 后印出）；只在 Linux 生效 |

GitHub 核对（2026-11-27，`gh`）：PR #149 签名合并（cbdb28ff）并留言致谢；无开着的 PR。


## R27 定时扫描与每周发布（0.1.20）

2026-12-07 据 `tasks/TASKS.md` 生成。“已勾”是 TASKS 里该条为 `[x]`，不等于有入库的通过结论（见下段）；“[!]”是轮数用尽、外部阻塞或待用户定，未解决的问题写在该条之下；证据（测试名、审查文件、提交）以 TASKS 为准；表里的“TASKS <行号>”是提交 834c5bda 的行号（其后文件开头加过行）。

R27 条目 140 条：`[x]` 76，[!] 63，未做 1（R27.91 本条）。76 是勾选数，其中两条没有入库的通过结论：R27.51（唯一的审查 `tasks/reviews/R27.51-r1.md` 为 FAIL，其后补发答复，未复审）、R27.72（入库的末轮 `tasks/reviews/R27.72-r3.md` 为 FAIL，其后整改，第 4 轮结论未入库）；表里这两条标“已勾，无通过结论”。另有 41 条已勾而 `tasks/reviews/` 下没有以其编号为前缀的审查文件（合批送审记在别的编号下、只在 TASKS 条下记了结论、或不经审查的答复与记录类条目），本表不称它们过审：R27.0b、R27.1、R27.15、R27.39、R27.40、R27.46、R27.47、R27.49、R27.55、R27.58、R27.59、R27.93、R27.94、R27.64、R27.102、R27.103、R27.74、R27.75、R27.77、R27.79、R27.80、R27.96、R27.98、R27.99、R27.110、R27.112、R27.114、R27.115、R27.113、R27.92、R27.116、R27.122、R27.119、R27.123、R27.124、R27.125、R27.126、R27.127、R27.128、R27.129、R27.130（协作改为 Amp 的那条）。[!] 中末轮后已修、未复审的 13 条（条下写有“未复审”）：R27.0、R27.34、R27.38、R27.44、R27.56、R27.67、R27.69、R27.70、R27.81、R27.83、R27.108、R27.107、R27.117；其中的代码改动随 0.1.20 发布（R27.0、R27.117 是协作记录，无代码）；“已修”只指末轮点出的缺陷，条下另写的余项仍在，如 R27.108 只修了蒙版，填充柄与查找滚动未解决。`docs/releases/0.1.20.md` 只计 `[~]` 标记（R15.11g 与 T9），未计这些，两数口径不同。T 列另有 4 条 [!] 末轮后已修、未复审：T28、T29、T30、T32。

同号：R27.130 指两条；R27.131 指两条；R27.132 在 R 表指 #175 切表，T27 所称“R27.132 协作改回 Lody”另是一事，历史编号不改，下表以“同号第 N 条”区分，搬进下一节时另给新号。

| 编号 | 状态 | 事 | 位置 |
| --- | --- | --- | --- |
| R27.0 | [!] | 两个 CronCreate 任务（扫描、冻结）与两条 Lody 日程提议（送回主会话），提示词只引用 `docs/sta… | TASKS 1247 |
| R27.0b | 已勾 | 用户 2026-12-01 改：扫描每四小时，定时任务改为 T3 Code 的 Scheduled Task（持久），协… | TASKS 1252 |
| R27.1 | 已勾 | 测试机：本机是 Windows（RaidenMei），另用 Mac（`ssh -p 6632`）、Windows（`ss… | TASKS 1256 |
| R27.2 | 已勾 | #156 Windows 双击 CSV 停在启动画面，从程序内打开正常：启动文件的 CSV 导入在“扫描完成”后不再前进… | TASKS 1264 |
| R27.3 | 已勾 | PR #151 查找不算编辑：搜过的文档仍为已保存；带内核测试；真合并 | TASKS 1270 |
| R27.4 | [!] | PR #150 查找到的匹配靠边时居中：查逐个替换后重新计数时视图是否跳回首个匹配；ElyTable 也核；带内核测试；… | TASKS 1273 |
| R27.4b | [!] | #150 的另一半，匹配以强调色画（第 3 轮不过，照顾问 (b) 的停损从 R27.4 拆出）：只给查找单步选中的匹配… | TASKS 1277 |
| R27.5 | 已勾 | PR #153 Windows 安装程序随系统语言（八种，英文在先作回退）：六种新语言的文字交 writer 过一遍；本… | TASKS 1283 |
| R27.6 | 已勾 | #159 Windows ARM64：照常设决定答复（理由是 2026-11-16 的决定，不是“没有机器”；Linux… | TASKS 1287 |
| R27.7 | 已勾 | #152a 设首行缩进后，空段的插入点不在缩进处，键入后才跳过去（DOC-03）：用中文输入法复现；查插入点矩形取自内核… | TASKS 1292 |
| R27.8 | [!] | #152b 键入文字后字体框变空，未键入时有名（DOC-02）：先与 #128、#83 一起看是否同为西文与中文字体槽；… | TASKS 1297 |
| R27.9 | 已勾 | PR #157 放映叠层（记分板、倒计时）各系统同色：理由是“观众看到的画面不因演讲者的机器而变”，属改常规：改 `ag… | TASKS 1304 |
| R27.10 | [!] | PR #154 选放映的屏幕并记住，F5 直接在所选屏放映，演讲者视图改由菜单进：`vendor/gpui-pre-li…（已移除） | TASKS 1308 |
| R27.11 | 已勾 | PR #158 合并前的核对：在 PowerPoint 里开 PR 存出的 pptx（浅色与深色样式，看是否黑字黑底）；… | TASKS 1313 |
| R27.12 | [!] | PR #158 幻灯片母版合并：整份样式（照 R27.11 的修法）、单页背景、母版上的 logo 与文字、视图菜单的母… | TASKS 1320 |
| R27.13 | 已勾 | #155 ElyShow 自动页码：母版上的幻灯片编号字段；查 PPTX 有无零填充（无即答不做）、内核读写 `firs… | TASKS 1335 |
| R27.14 | 已勾 | 组件库换到 23d5943（main，2026-11-29T05:01Z 首次扫到）：`SimpleGrid` 跨挂载保… | TASKS 1343 |
| R27.15 | 已勾 | 组件库换到 b1c6420（main，2026-11-29T09:33Z 首次扫到；其间还见过 8f5e740，未单立）… | TASKS 1345 |
| R27.16 | [!] | ElyShow 其余按界面缓存做决定的路径（R27.12 第 2 轮顾问 (b) 列出，随 0.1.18 已发，不属 P… | TASKS 1352 |
| R27.17 | [!] | #160 ElyMail 添加 Microsoft 账号时“发信服务器拒绝登录”（MAIL-01、MAIL-02，报告者… | TASKS 1387 |
| R27.18 | [!] | worker 崩溃时 Linux 的原生栈不进日志：`crates/ely-ipc/src/relay.rs` 的 `f… | TASKS 1403 |
| R27.19 | [!] | PR #161（OmarGonD，2026-11-29T13:28Z，head cf621c20）Doc、Table、S… | TASKS 1419 |
| R27.20 | [!] | PR #162（OmarGonD，2026-11-29T13:50Z，head 5d33fdcd）六套主题（Ely、Pa… | TASKS 1428 |
| R27.21 | [!] | PR #163（OmarGonD，2026-11-29T14:09Z，head a417b266）ElyDoc 状态栏“… | TASKS 1437 |
| R27.22 | [!] | PR #164（OmarGonD，2026-11-29T14:18Z，head ea3e49c6）ElyDoc 选中文字… | TASKS 1445 |
| R27.23 | [!] | PR #165（OmarGonD，2026-11-29T14:21Z，head b4005fe8）ElyTable 公式… | TASKS 1454 |
| R27.24 | 已勾 | #166 ElyMark 不渲染 LaTeX 公式（报告者 frosta233，2026-11-29T15:38Z，正文… | TASKS 1464 |
| R27.25 | [!] | ElyShow 设计面板改宽或高时另一边取缓存尺寸（R27.16 查出）：`apps/ely-show/src/desi… | TASKS 1468 |
| R27.26 | [!] | ElyShow 的记分牌与倒计时跟位置不跟幻灯片（R27.16 查出）：`extra.scoreboards`、`ext… | TASKS 1474 |
| R27.27 | 已勾 | ElyShow 表格、链接、新建评论的对话框不核打开期间的改动（R27.16 顾问 (b) 查出）：三处与 R27.16… | TASKS 1481 |
| R27.28 | [!] | #167 标题栏几乎空白，要求可隐藏（报告者 Yalyenea，2026-11-29T18:46Z，未指明应用与平台）：… | TASKS 1486 |
| R27.29 | [!] | 按对象编号写的命令在切页后落到别的页（R27.16 第 3 轮查出）：`object.select`、`guide.mo… | TASKS 1498 |
| R27.30 | [!] | PR #168（OmarGonD，2026-11-29T19:20Z，head 826444d1）ElyTable 表格… | TASKS 1511 |
| R27.31 | [!] | worker 的 stderr 里记录形的正文会进 app 日志（R27.18 顾问 (b) 查出）：`crates/e… | TASKS 1523 |
| R27.32 | [!] | PR #169（OmarGonD，2026-11-29T19:51Z，head 15955269）ElyTable 公式… | TASKS 1532 |
| R27.33 | [!] | PR #170（OmarGonD，2026-11-29T20:00Z，head ec9c33d2）ElyTable 选择… | TASKS 1539 |
| R27.34 | [!] | 组件库 `layout::Dock` 的自动隐藏与靠边悬停展开（R27.19 顾问 (b) 判断：悬停展开是通用交互，回… | TASKS 1546 |
| R27.76 | 已勾 | main 的 pr.yml 自 66b28f92（R27.29）起失败：`docs/compatibility.md` … | TASKS 1554 |
| R27.35 | [!] | PR #171（OmarGonD，2026-11-29T22:45Z，head c04ed9fd）ElyTable“视图… | TASKS 1557 |
| R27.36 | [!] | PR #172（OmarGonD，2026-11-29T22:54Z，head c001f190）ElyTable 单元… | TASKS 1564 |
| R27.37 | [!] | PR #173（OmarGonD，2026-11-29T23:01Z，head a47ddb12）ElyTable 数据… | TASKS 1571 |
| R27.38 | [!] | 换 `gpui-pre` 到 0.3.15（crates.io 2026-11-30T00:28Z 发布；现为 =0.3… | TASKS 1578 |
| R27.39 | 已勾 | ElyDoc 侧栏“页面”列表与状态栏同一个当前页（R27.21 顾问 (d)，早于 PR #163）：现取光标所在页，… | TASKS 1587 |
| R27.40 | 已勾 | ElyDoc 原稿视图的缩放与返回（R27.21 顾问 (d)，早于 PR #163）：原稿时状态栏的缩放百分比与加减、… | TASKS 1590 |
| R27.41 | [!] | ElyDoc 滚轮滚走后点大纲、书签，返回回到光标处而非滚到的位置（R27.21 顾问 (d)，按光标设计的原有行为）：… | TASKS 1593 |
| R27.42 | [!] | PR #174（OmarGonD，2026-11-30T01:38Z，head 81aaf7f4）应用菜单“设置…”上方… | TASKS 1600 |
| R27.43 | 已勾 | #144 报告者补充（2026-11-30T01:44Z，回 R25.1 的询问）：出问题时 ElyTable 界面为中… | TASKS 1607 |
| R27.44 | [!] | ElyDoc 其余不绑标签的对话框（插入表格、分节、符号、提示框、交叉引用）在 A 上打开后 B 到前台，确认时写进 B… | TASKS 1615 |
| R27.45 | [!] | macOS 原生菜单开关时通知应用（R27.22 顾问 (b)）：gpui 只有内部、单槽的 `on_will_open… | TASKS 1622 |
| R27.46 | 已勾 | 组件库 `buttons::ToggleButton` 的混合态与读屏名（R27.22 顾问 (d)）：现读屏名优先取 … | TASKS 1629 |
| R27.47 | 已勾 | 组件库 `buttons::Button` 的读屏名先取 `name` 再取可见字（R27.23 第 1 轮）；`she… | TASKS 1640 |
| R27.48 | [!] | ElyTable 其余对话框确认时只按标签运行（R27.23 第 2 轮顾问）：行高列宽、排序、筛选、去重、数据验证、条… | TASKS 1644 |
| R27.49 | 已勾 | 组件库读 GitHub 的两种公式写法（R27.24 #166 查出）：`tree/mod.rs` 把 ```` ```… | TASKS 1651 |
| R27.50 | [!] | #175 Windows 上 ElyTable 0.1.18 打开多工作表 XLSX、切换工作表、上下滚动时严重卡顿并黑… | TASKS 1657 |
| R27.51 | 已勾，无通过结论 | #176 两问（报告者 anteng89，2026-11-30T09:26Z，App 未选）：ElyTable 是否有像… | TASKS 1660 |
| R27.52 | [!] | `write_in` 被拒也记成编辑（R27.25 顾问 (b) 查出，早于本条；R27.16、R27.22、R27.2… | TASKS 1663 |
| R27.53 | 已勾 | ElyShow 设计面板所示的幻灯片尺寸不精确（R27.25 顾问 (b) 查出）：它取自 `doc.size`（绘制矩… | TASKS 1671 |
| R27.54 | [!] | #177 Windows 安装包无 Authenticode 签名，SmartScreen 显示“发布者未知”并默认拦截… | TASKS 1677 |
| R27.55 | 已勾 | #178 ElyTable 自动筛选下拉框显示各值出现次数、按次数排序、“全部 / 重复项 / 唯一项”切换（报告者 n… | TASKS 1679 |
| R27.56 | [!] | #176 报告者新留言 7274462998（anteng89，2026-11-30T09:37Z）：ElyTable … | TASKS 1683 |
| R27.57 | [!] | #127 报告者新留言（anteng89，2026-11-30T10:16Z）：Windows 安装包数字签名有问题，W… | TASKS 1686 |
| R27.58 | 已勾 | ElyShow 每画一页缩略图就调一次整份 `getPresentationInfo`（`crates/ely-lok/… | TASKS 1689 |
| R27.59 | 已勾 | PR #179（xiunlee，2026-11-30T11:35Z，head 33adc4b5）：繁体中文（zh-TW）… | TASKS 1692 |
| R27.60 | [!] | PR #180（MagicLizi，2026-11-30T12:26Z，head c7749f44，关联 #175 / … | TASKS 1695 |
| R27.61 | [!] | #181（xiunlee）：ElyDoc 可选的 Office 式功能区（设置“界面布局”：紧凑为默认、经典为 Offi… | TASKS 1703 |
| R27.62 | 已勾 | ElyShow 评论栏的“删除”按 ID 删，可删到不在所示页的评论（R27.27 顾问查出，早于本条）：按钮靠缓存的 … | TASKS 1707 |
| R27.93 | 已勾 | ElyShow `run_on_seen` 读的阶段出错也计编辑（R27.62 顾问 (b) 查出）：`dialog/s… | TASKS 1715 |
| R27.94 | 已勾 | 应用把 worker 回复的原文记进日志（R27.65 顾问 (b) 查出，另案）：worker 报错可能引用文档（`c… | TASKS 1718 |
| R27.95 | [!] | DOCX 导入把列表缩进写成直接格式，之后改级别缩进不随（R27.70 第 4 轮查出，与零字符数无关，另案）：`Dom… | TASKS 1731 |
| R27.63 | [!] | 常驻引擎的日志文件是未过滤的原始 stderr（R27.31 顾问 (b) 查出）：登录项起的空闲引擎把 stderr … | TASKS 1748 |
| R27.64 | 已勾 | PR #182（MagicLizi，2026-11-30T20:22Z，head e38da84d）：命令行无窗模式（`… | TASKS 1757 |
| R27.65 | 已勾 | 内核补丁的真记录里有文档给的名字（R27.31 第 4 轮审查查出）：0108 的外链读取记文件名或 URL，外部表消失… | TASKS 1761 |
| R27.66 | [!] | 公式栏交给内核输入行的调查（R27.32 顾问 (b)）：Calc 的 `ScInputHandler` 本支持在公式栏… | TASKS 1767 |
| R27.67 | [!] | 组件库 `forms::TextInput` 运行时改行数与 `set_text` 清撤销历史（R27.32 第 3 轮… | TASKS 1772 |
| R27.68 | 已勾 | 关掉同一引擎里的另一工作簿后，复制一直失败（R27.33 第 4 轮审查查出）：LOK 关文档时 `releaseCli… | TASKS 1780 |
| R27.69 | [!] | #183 Linux 上从 Windows 复制来的字体系统已识别，ElyDoc 字体列表里却没有（报告者 Blake-… | TASKS 1784 |
| R27.70 | [!] | #184 ElyDoc 同级编号的首行缩进与 Word 不一致（报告者 xuyili-afk，2026-12-01T02… | TASKS 1796 |
| R27.71 | [!] | #185 ElyDoc“与其他版本比较”对部分文档报错（报告者 xuyili-afk，2026-12-01T02:52Z… | TASKS 1808 |
| R27.72 | 已勾，无通过结论 | #186 Linux 上 ElyDoc 对图片不能剪切与裁剪（报告者 WhatWrs，2026-12-01T02:55Z… | TASKS 1811 |
| R27.102 | 已勾 | #176 “公式引导”：ElyTable 公式栏里输入函数时显示函数列表与参数提示（单元格内已有，`crates/ely… | TASKS 1814 |
| R27.103 | 已勾 | 输入的事件以批次计数落地（R27.41 第 3 轮查出）：worker 的回报与光标批次分两路到达，应用无从知道某输入引… | TASKS 1825 |
| R27.104 | [!] | GitHub 式行内公式 `` $`…`$ `` 的收束处（R27.49 第 4 轮查出）：pulldown-cmark… | TASKS 1832 |
| R27.105 | 已勾 | ElyTable 自动筛选框以显示文字认值（R27.55 第 2 轮查出，早于 R27.55）：文本 1 与数值 1 是… | TASKS 1837 |
| R27.106 | [!] | ElyTable“套用表格格式”做成一条内核命令（R27.37 第 1 轮撤出，PR #173）：表头、隔行、汇总行（下… | TASKS 1844 |
| R27.101 | [!] | #187 的“文档无法加密”：ElyDoc、ElyTable、ElyShow 保存时可设打开密码（Office 格式与 … | TASKS 1849 |
| R27.100 | 已勾 | ElyTable 单元格编辑中剪切选中的字：worker 的剪切报成功、文档撤销步增加，复制随后为空，但按 Enter … | TASKS 1850 |
| R27.73 | [!] | #187 ElyTable 公式报错与加密（报告者 anteng89，2026-12-01T03:17Z，macOS，0… | TASKS 1853 |
| R27.74 | 已勾 | #188 ElyPDF 可开关的高亮刷，按钮显示激活状态，右键已有高亮可“删除此高亮”（报告者 pei-jpg，2026… | TASKS 1860 |
| R27.75 | 已勾 | #189 ElyDoc 阅读底色（文档原色、浅绿等预设与自定义），只改显示，不写入文档、不影响打印与导出（报告者 pei… | TASKS 1867 |
| R27.77 | 已勾 | Dependabot 警报 15（2026-12-01T04:48Z，critical）：`site/video/upd… | TASKS 1871 |
| R27.78 | 已勾 | ElyMark `blocks::menus` 四项测试在 main 上即败（R27.38 查出；Omarchy 以 m… | TASKS 1874 |
| R27.79 | 已勾 | Windows 打印预览图的宽随显示缩放（R27.38 查出）：`ely-platform` 的 `print::win… | TASKS 1876 |
| R27.80 | 已勾 | ely-lok `client::tests::numbering::one_item_restarts_continu… | TASKS 1879 |
| R27.81 | [!] | #127 打开大文件卡顿（报告者 anteng89，R23.9d 的续，2026-12-01T04:17Z 回）：Ely… | TASKS 1883 |
| R27.82 | 已勾 | #190 ElyDoc 双击页眉或页脚即进入其编辑，空的也能进，可输入文字、插图、加横线，双击正文退出（报告者 pei-… | TASKS 1888 |
| R27.83 | [!] | #191 ElyTable 改单元格格式时卡住，之后“代码”显示“常规”、大片格显示“常规”（报告者 anteng89，… | TASKS 1894 |
| R27.84 | 已勾 | #191 报告者追加（7303678453，2026-12-01T07:07Z）：ElyTable 左下角不显示平均值、… | TASKS 1902 |
| R27.85 | 已勾 | #192 ElyDoc 修订标记列表显示每条修订的具体时间（报告者 pei-jpg，2026-12-01T03:44Z）… | TASKS 1909 |
| R27.86 | 已勾 | #193 ElyDoc 单击左侧页边距选中整行（报告者 pei-jpg，2026-12-01T03:51Z）：自动换行只… | TASKS 1915 |
| R27.87 | 已勾 | #194 ElyDoc 页脚页码加“当前页码 / 总页数”样式（报告者 pei-jpg，2026-12-01T03:54… | TASKS 1921 |
| R27.88 | [!] | #195 ElyDoc 两页文档扩到第三页后，新页与末尾文字不显示（报告者 pei-jpg，macOS，0.1.18，2… | TASKS 1927 |
| R27.89 | 已勾 | #196 ElyPDF 滑动不流畅（报告者 bogelin，2026-12-01T04:21Z，视频未传上）：照常设“性… | TASKS 1932 |
| R27.96 | 已勾 | #197 ElyMark 正文可设“宽距展示”（报告者 i-Atom，2026-12-02T02:40Z，截图框出正文窄… | TASKS 1943 |
| R27.97 | 已勾 | #198 ElyTable 在 Linux Mint 22.3 上以 Rime 输入中文搜索即闪退（报告者 Olalal… | TASKS 1949 |
| R27.98 | 已勾 | ElyDoc、ElyTable、ElyShow 的测试程序自我繁衍，全量测试卡到 2 小时上限（R27.69 查出）：`… | TASKS 1956 |
| R27.99 | 已勾 | #199 ElyDoc 粘贴（报告者 xuyili-afk，2026-12-02T10:17Z，参考 Word）：(1)… | TASKS 1958 |
| R27.108 | [!] | ElyTable 普通拆分窗格（R27.35 第 2 轮撤出，PR #171）：`crates/ely-lok/src/… | TASKS 1968 |
| R27.109 | 已勾 | ElyTable 显示与隐藏批注（R27.36 第 2 轮撤出，PR #172）：worker 关了图块批注，Calc … | TASKS 1973 |
| R27.110 | 已勾 | DOCX 导入：样式编号只靠 `w:lvl` 的 `w:pStyle` 连到样式（样式 numPr 不带 ilvl）时，… | TASKS 1977 |
| R27.111 | [!] | #201 挂载的网盘里的文档打不开（报告者 hiwt88-dotcom，2026-12-03T14:19Z，Window… | TASKS 1989 |
| R27.112 | 已勾 | Ely 内核上三项上游 DOCX 测试失败（R27.95 第 4 轮实跑查出，撤去 0214 照败）：ooxmlexpo… | TASKS 2003 |
| R27.114 | 已勾 | 启动时打开失败后窗口留空、错误只在几秒即消的 toast 里（R27.111 顾问 (b) 查出，#201 报告者因此只… | TASKS 2008 |
| R27.115 | 已勾 | 停放的加载在另一个加载失败后不被唤醒（R27.114 第 5 轮查出）：多文件启动时前一个加载停放在后一个后面，后一个失… | TASKS 2018 |
| R27.113 | 已勾 | 0214 的两处缺口（R27.95 第 5 轮查出，0214 已提交）：(1) 经样式编号的段落在表格里时，表格样式的左… | TASKS 2022 |
| R27.107 | [!] | #200 ElyMail SMTP 发信失败（报告者 Intrimrcx，2026-12-03T04:20Z，附图为账户… | TASKS 2026 |
| R27.92 | 已勾 | ely-lok `client::tests::fonts::a_font_with_chinese_glyphs_se… | TASKS 2074 |
| R27.116 | 已勾 | Dependabot 警报 17（high，ws 落在修于 8.23.0 之前：自动 pong 无上限，可耗尽内存）与 … | TASKS 2079 |
| R27.117 | [!] | 协作改用 Amp（用户 2026-12-04 定）：主线程上两条 Amp 定时任务（每 4 小时扫描，另核 main 的… | TASKS 2081 |
| R27.118 | [!] | 协作改用 Cindy（用户 2026-12-04 定）：两条 Cindy 自动化（每 4 小时扫描，含新 PR、新议题、… | TASKS 2091 |
| R27.120 | [!] | 续做协议的余项（R27.118 第 5 轮与顾问 (b) 查出）：留言标记加用途（如 `<!-- ely:<条目>:<a… | TASKS 2100 |
| R27.121 | [!] | 冻结与审查轮数改为用户 2026-12-04 所定：冻结即本节不再加新条，本节全部做完、发布新版后才建新节、加新条；冻结… | TASKS 2105 |
| R27.122 | 已勾 | 议题与 PR 成批做（用户 2026-12-04 定）：一批至多 5 个，全部改完后合跑一次测试、合送一次审查，逐条给结… | TASKS 2109 |
| R27.119 | 已勾 | #202 ElyDoc 打开 WPS/Word 的 docx 时，按字符给的缩进（`w:firstLineChars`、… | TASKS 2112 |
| R27.123 | 已勾 | main 的 CI 败于 6d7bb580（`pr.yml`）：`scripts/compatibility.py --… | TASKS 2126 |
| R27.124 | 已勾 | ElyDoc `navigate::tests::pages::a_stopped_engine_takes_go_to… | TASKS 2128 |
| R27.125 | 已勾 | ooxmlexport21 的 testMsWordUlTrailSpace 在 Omarchy 带 Ely 内核 SI… | TASKS 2136 |
| R27.126 | 已勾 | CI：b6d02cf3（R27.45）的 `check.sh` 注释规则不过：`minibar/tests.rs` 一处… | TASKS 2151 |
| R27.127 | 已勾 | CI：4a3df8d0（R27.102）的 `check.sh` 注释规则不过：`bars/draft.rs` 三处、补… | TASKS 2153 |
| R27.128 | 已勾 | CI：747738aa（R27.103）的 `check.sh` 注释规则不过：`view/tests/heard.rs… | TASKS 2154 |
| R27.129 | 已勾 | #203 ElyMark 编辑模式下，打开文件时已有的段落在段首按退格不能并入上一段（报告者 solanonaga，20… | TASKS 2155 |
| R27.130（同号第 1 条） | 已勾 | 协作改为 Amp（2026-12-04 15:19Z 起）：`docs/standing.md` 的“审查”“定时扫描与… | TASKS 2166 |
| R27.131（同号第 1 条） | 已勾 | 新主线程 T-01a241f4（2026-12-04 16:53Z，用户的目标指令）：前一组主线程与 Worker 已归… | TASKS 2170 |
| R27.90 | 已勾 | 冻结后修完即发 0.1.20（目标版本冻结时写定 0.1.19（最新发布 v0.1.18 加 1）；2026-12-06… | TASKS 2172 |
| R27.130（同号第 2 条） | [!] | #200 代理状态错误归可重试：`Error::Proxy` 中代理回的临时状态与连不上照 Connect 进 Wait… | TASKS 2272 |
| R27.131（同号第 2 条） | 已勾 | #201 回退路径先按 Win32 规整，再把普通 UNC 写成 `\\?\UNC\`（与 final-path 同拼法… | TASKS 2274 |
| R27.132 | [!] | #175 切表回执带结果：worker 核对 `set_part` 后的当前表，未切成回执不起算；测最后一次指向已删的表 | TASKS 2275 |
| R27.133 | [!] | #200 引擎 tunnel 补齐 ureq 原支持的代理协议（`https://` 代理先建 TLS 再 CONNEC… | TASKS 2277 |
| R27.135 | 已勾 | #200 网页代理只由引擎决定（ureq Config 不再自读环境代理，绕过与解析同一判断）；测 `NO_PROXY=… | TASKS 2280 |
| R27.134 | 已勾 | #175 同表回执不动已起算的计时：`filling` 已有起点时保留；测 B 回执落地后、首块前右击 B 仍计 B 首… | TASKS 2283 |
| R27.91 | 未做 | 验收表与顾问 (d) 终审 | TASKS 2286 |

执行顺序（T 列，2026-12-04 起）：T 条是批次记录，状态以所指 R 条为准；T7（R27.129）、T14（R27.89）、T9（R27.105）的 R 条已过审，T 行未随之改。搬进下一节只按 R 条。

| 编号 | T 状态 | 所指 | R 状态 | 事 | 位置 |
| --- | --- | --- | --- | --- | --- |
| T1 | 已勾 | R27.96 | 已勾 | R27.96 #197 报告者已说宽正文够用：留言致谢（writer 撰）、关闭 #197 | TASKS 2297 |
| T2 | 已勾 | R27.1 | 已勾 | R27.1 核机：Mac（6632）、Omarchy（6689）的连通、doctor.sh、huacnlee/cargo… | TASKS 2298 |
| T3 | 已勾 | R27.130（同号两条：T3 指协作改为 Amp 的那条，已勾、第三轮过；另一条同号是 #200，`[!]`，不属 T3） | 已勾 | R27.130 standing、agents 的协作改为 Amp（12:00 前立条） | TASKS 2299 |
| T4 | 已勾 | R27.125 | 已勾 | R27.125 Omarchy 干净钉住源码，全补丁与无补丁各构建一次跑该测试（后台） | TASKS 2300 |
| T5 | [!] | R27.99 | 已勾 | 批 A1：R27.99 #199 粘贴只保留文本与多出的换行（接手 Cindy 的改动） | TASKS 2301 |
| T6 | [!] | R27.88 | [!] | 批 A1：R27.88 #195 第三页不显示 | TASKS 2302 |
| T7 | [!] | R27.129 | 已勾 | 批 A1：R27.129 #203 ElyMark 段首退格不并段（组件库；接手 Cindy 的做法） | TASKS 2303 |
| T8 | 已勾 | R27.100 | 已勾 | 批 B1：R27.100 编辑中剪切不生效 | TASKS 2304 |
| T9 | 已修未复审 | R27.105 | 已勾 | 批 B1：R27.105 自动筛选按类型认值（新补丁追加，不改 0017） | TASKS 2305 |
| T10 | 已勾 | R27.97 | 已勾 | 批 B1：R27.97 #198 Rime 上屏中文搜索闪退 | TASKS 2306 |
| T11 | 已勾 | R27.84 | 已勾 | 批 B1：R27.84 #191 状态栏合计、旧透视表报错、标签行顺序（条目下三行分记） | TASKS 2307 |
| T12 | [!] | R27.83 | [!] | 批 B1（第 6 条，由 B2 移入）：R27.83 #191 格式代码成“常规”与卡住（Mac 上量） | TASKS 2308 |
| T13 | [!] | R27.81 | [!] | 批 B2：R27.81 #127 大表卡顿（两端量帧时） | TASKS 2309 |
| T14 | [!] | R27.89 | 已勾 | R27.89 #196 ElyPDF 滚动帧时间 | TASKS 2310 |
| T15 | [!] | R27.45 | [!] | R27.45 macOS 原生菜单开关：Mac 上实测，缺桌面控制即标 `[!]` 待用户 | TASKS 2311 |
| T16 | [!] | R27.86 | 已勾 | 批 A2：R27.86 #193 单击页边距选中整行 | TASKS 2312 |
| T17 | 已勾 | R27.82 | 已勾 | 批 A2：R27.82 #190 双击页眉页脚进入编辑 | TASKS 2313 |
| T18 | [!] | R27.87 | 已勾 | 批 A2：R27.87 #194 页码“当前页 / 总页数” | TASKS 2315 |
| T19 | [!] | R27.85 | 已勾 | 批 A2：R27.85 #192 修订列表显示时间 | TASKS 2316 |
| T20 | [!] | R27.106 | [!] | 批 C：R27.106 套用表格格式做成内核命令 | TASKS 2317 |
| T21 | [!] | R27.108 | [!] | 批 C：R27.108 普通拆分窗格 | TASKS 2318 |
| T22 | 已勾 | R27.109 | 已勾 | 批 C：R27.109 显示与隐藏批注 | TASKS 2319 |
| T23 | 已勾 | R27.1 | 已勾 | R27.1 内核补丁写齐后，四台发布机的共享内核各重建一次（第 2 轮审查通过） | TASKS 2320 |
| T24 | 已勾 | R27.90 | 已勾 | R27.90 发布 0.1.20（0.1.19 作废，见 R27.90） | TASKS 2324 |
| T25 | 未做 | R27.91 | 未做 | R27.91 验收表与顾问 (d) 终审 | TASKS 2325 |
| T26 | 已勾 | R27.131 | 过审、过审 | 批 A1：R27.131 新主线程、Worker 与定时任务的记录，一批至多 6 条（16:53Z 立条，随 A1 第 … | TASKS 2326 |
| T27 | [!] | R27.132（同号两条：T27 指协作改回 Lody 的那条，`tasks/reviews/R27.132-r2.md` 审的是它；R 表的同号是 #175 切表） | [!] | R27.132 协作改回 Lody：三个会话、两条 Lody 定时任务，改 agents、standing、本文件顶部（… | TASKS 2327 |
| T28 | [!] | — | — | 审计面向智能体的文本（用户 2026-12-04 定）：盘点 agents.md、CLAUDE.md、docs/stan… | TASKS 2330 |
| T29 | [!] | — | — | 可机制化的规则移入检查，删对应文字：应用与 crate 不用 `on_window_should_close`；每个应用… | TASKS 2334 |
| T30 | [!] | — | — | 消融的预登记：两个真实任务，一个在 ElyMail 引擎、一个在 gpui 界面（考到 gpui 规则），题面给定接口，… | TASKS 2338 |
| T31 | 已勾 | — | — | 消融运行：A 全文、B 只领域、C 最简根指令，每条件每任务 3 次，各在 `.work/ablation/`（本机，未… | TASKS 2342 |
| T32 | [!] | — | — | 报告评分卡与从未打开的文档；删未过精简规则的文本；反复出现的失败转为检查或测试 | TASKS 2345 |
| T33 | 已勾 | — | — | Cindy 自动化：每 4 小时扫描新 PR、新议题、用户与报告者的回复、main 的 CI、gpui 与组件库版本是否… | TASKS 2350 |
| T34 | 已勾 | — | — | Cindy 自动化：纽约时间周五 12:00 冻结本节，修完即构建并发当前版本加 1，发布后续修 | TASKS 2352 |
| T35 | 已勾 | — | — | 单文件上限改为 1000 行（用户 2026-12-05 定）：`agents.md` 规则 5、`scripts/ch… | TASKS 2355 |
| T36 | 已勾 | — | — | 清理闲置 worktree（2026-12-05）：`git worktree list` 只有主检出，`prune` … | TASKS 2356 |

发布经过：
- v0.1.19：标签 2515780d 的 release 47686097157 在 macOS 败于 `names::tests::composed_and_decomposed_names_match_where_apple_volumes_do`（16f857cd 把组合与分解的同名判为两名）。标签不移，0.1.19 留预发布并注明被取代，版本改为 0.1.20。
- 标签前的四端 release-tests 查出四处负载下的测试时序问题，皆测试本身：bcd7bdc3、34b2f78e、9ad483db、037a7b19 修，各过审。release 47706132844 中 Mac 上 `ely-table` 的打印测试必败（`print_pdf` 须主线程），99ca0e13 修，标签改签其上重推。
- release 47715731943 第 1 次：Linux 败于 ElyMark 测试服务器计数次序（fc0ef187 修，只改测试）；Windows 败于 `ely-ui` 的 `settings::tests::the_latest_text_pick_is_kept_across_windows`（信息不足，同 tag 重跑过）；Mac arm64 的 LOK worker 在 `lcl_SlideObjects`（补丁 0027）崩溃（同 tag 重跑过）。第 2 次四端皆绿。
- 2026-12-07 01:14Z 四端上传；18 份更新清单以 `update::KEY` 验签通过、摘要相符；v0.1.20 设为正式与最新；官网更新日志与 `/release.json` 为 0.1.20。
- 已知缺陷：补丁 0027 的崩溃由测试 `client::tests::shown_part::a_batch_that_deletes_the_slide_numbers_nothing_after` 触发（命令批：删页后选对象）。ElyShow 界面在删页后也读 `.uno:SlideObjects`（`apps/ely-show/src/deck.rs` 等），用户在 Apple 芯片的 Mac 上删幻灯片能否触发未验证，信息不足；未写进发布说明，下一节先判可达性。

偏离常设（`docs/standing.md` 第 43 行），用户 2026-12-06 的原话为 “No need, after fix, launch the version” 与 “skip the test.”：
1. 标签前各发布端跑 `release-tests.sh`：未等手跑的四端结果即推标签；用户原话所指即此。`ci.sh` 各端仍以 release-tests 为门。
2. 冻结前开的议题须修好并关闭：#152、#175 未关即发布。把用户原话读作同时放行此条是 Lead 的解读，待用户确认或更正。
3. 不移标签：v0.1.20 的标签先打在 037a7b19（release 47706132844），Mac 的打印测试必败后改签到 99ca0e13，旧发布删去重建；standing 第 36、43 行规定标签所指的提交必败时不移标签、改发下一版。后果：Linux 包同名换了内容，AUR 上社区维护的 `ely-office-bin` 记的是旧包的校验值（#206，R28.4；防再犯 R28.18）。
4. 不另起版本：0.1.19 标签在 macOS 必败，照 decisions 2026-12-06 的条目改发 0.1.20（此条已写进 standing，非偏离，列此备查）。
前三处是一次性偏离，记 `docs/decisions.md`，standing 不改。

GitHub 核对（2026-12-07，`gh`）：
- 冻结后开，进下一节：#205、#204。
- 冻结前开、在等报告者回复（第 43 行允许）：#83、#124、#127、#128、#146、#187、#191、#195（末条留言为向报告者要文件、步骤或场景）。
- 冻结前开、所属条目 [!] 或未了而未关（偏离 2；R27.90 条下曾把冻结前未关的议题都写成等报告者，不准，以此行为准）：#152（字体框变空未复现，R27.8）、#175（黑屏未复现，R27.50、R27.60、R27.132）。
- 冻结前开、已答复、余下一问等报告者（第 43 行允许，不属偏离）：#176（ElyAgent 两问已答，公式栏提示 R27.102 已做，`SUMIFS` 509 等报告者在 #187 补样本）。
- 开着的 PR：#182（MagicLizi，无窗模式，与“每个应用只跑一份”相抵，R27.64 已答复）。

搬进下一节：上表 [!] 的 R 条（同号的另给新号）；补丁 0027 删页后崩溃（先判用户可达性）；Windows `settings::tests::the_latest_text_pick_is_kept_across_windows` 装日志定位。


## R28 定时扫描与每周发布（0.1.21）

2026-12-12 据 `tasks/TASKS.md` 生成（提交 4e0863cd）。表由脚本从 TASKS 逐条取出，“事”取各条前 60 字。“已勾”是 TASKS 里该条为 `[x]`，不等于有入库的通过结论（见下段）；“[!]”是轮数用尽、外部阻塞或待用户定，未解决的问题写在该条之下；证据（测试名、审查结论、提交）以 TASKS 为准；表里的“TASKS <行号>”是提交 4e0863cd 的行号。

R28 条目 88 条：`[x]` 73，[!] 11，未做 4（R28.40、R28.80、R28.95、R28.91；R28.91 即本条）。`tasks/reviews/` 下没有以 R28 开头的审查文件：本节的审查由 reviewer 回报（记 Orca 的 report id，或记“无 report_id”），结论只记在 TASKS 条下。故 73 条已勾都没有入库的审查文件，本表不称它们过审：R28.1、R28.2、R28.3、R28.4、R28.5、R28.6、R28.7、R28.8、R28.9、R28.11、R28.12、R28.13、R28.31、R28.15、R28.16、R28.17、R28.19、R28.20、R28.21、R28.22、R28.23、R28.24、R28.25、R28.26、R28.28、R28.29、R28.30、R28.33、R28.34、R28.41、R28.35、R28.32、R28.36、R28.39、R28.45、R28.46、R28.47、R28.48、R28.49、R28.50、R28.51、R28.53、R28.38、R28.54、R28.56、R28.57、R28.58、R28.59、R28.60、R28.61、R28.63、R28.64、R28.65、R28.66、R28.67、R28.68、R28.69、R28.70、R28.71、R28.72、R28.73、R28.74、R28.92、R28.93、R28.94、R28.96、R28.98、R28.99、R28.100、R28.90、R28.101、R28.104、R28.102。[!] 的 11 条：R28.10、R28.14、R28.18、R28.27、R28.44、R28.37、R28.55、R28.62、R28.75、R28.97、R28.103；其中 R28.97 的余项立为 R28.103，R28.103 的余项立为 R28.104，R28.104 第 1 轮 PASS（ely-gpui-pre 574a5d6），#220 已关，两条仍记 [!]。

同号：无。R28.42、R28.43 只在备注里用过，没有自己的条目（工作分别并在 R28.38、R28.39 下），不计入 88 条。

| 编号 | 状态 | 事 | 位置 |
| --- | --- | --- | --- |
| R28.1 | 已勾 | verify 最小版（门禁）：一条 Python 命令，直接调用仓库已有、现在就过的 Python 检查（`tests/… | TASKS 2424 |
| R28.2 | 已勾 | `agents.md` 在 git 里改名为 `AGENTS.md`，脚本、测试、`.gitattributes` 与现… | TASKS 2431 |
| R28.3 | 已勾 | #204 ElyMail 在 Windows 点正文里的链接不开浏览器：先写会失败的测试锁定根因，再修；修完由 writ… | TASKS 2438 |
| R28.4 | 已勾 | #206 `yay -S ely-office` 校验值不符：先查 AUR 上 `ely-office` 与 `ely-… | TASKS 2447 |
| R28.5 | 已勾 | #205 请求 ElyPDF 导出为 Word、PPT、Excel：取推荐项，PRD 未列、不在本期范围，writer … | TASKS 2456 |
| R28.6 | 已勾 | Mac arm64 上 LOK worker 在删幻灯片后读值时崩（`lcl_SlideObjects`，补丁 0027… | TASKS 2460 |
| R28.7 | 已勾 | Windows 上 `ely-ui` 的 `settings::tests::the_latest_text_pick_… | TASKS 2470 |
| R28.8 | 已勾 | R27.91 验收表（`docs/acceptance.md` 的“R27 定时扫描与每周发布（0.1.20）”，834… | TASKS 2477 |
| R28.9 | 已勾 | R27 的 `[!]` 余项不成批搬入（计划审查第 8 项，采纳：目标只做新的议题与 PR）：留在 R27 原处与验收表… | TASKS 2484 |
| R28.10 | [!] | `docs/standing.md` 改为新流程：协作、执行者与审查各行（dev 在 worktree、reviewer… | TASKS 2485 |
| R28.11 | 已勾 | verify 加格式检查（`cargo fmt --check`）：先量 main 上现在的差异；差异只是格式即一次格式… | TASKS 2494 |
| R28.12 | 已勾 | verify 加 lint 与类型检查（工作区 clippy，告警即败；未使用的代码由它查） | TASKS 2503 |
| R28.13 | 已勾 | verify 加构建（两个 worker 与八个应用） | TASKS 2509 |
| R28.14 | [!] | verify 加测试（不需引擎的全部测试；本机有引擎时带引擎的也跑） | TASKS 2516 |
| R28.31 | 已勾 | 重做 R28.14：以分支 failed/R28.14 的 5770834e 为底，只修第 3 轮的三条阻断，设计不再改… | TASKS 2524 |
| R28.15 | 已勾 | verify 加一次真实运行：选一个应用以本地样本走通主流程（打开样本、画出内容、退出），数据目录用临时目录，不写死端口… | TASKS 2529 |
| R28.16 | 已勾 | verify 的其余机械规则不经 shell：`check.sh` 里只在 bash 里的各项（1000 行、本文件字节… | TASKS 2539 |
| R28.17 | 已勾 | `pr.yml` 在 Windows、macOS、Linux 各跑一遍 verify；写清三端的图形会话与应用依赖（Li… | TASKS 2549 |
| R28.19 | 已勾 | R28.8 第 3 轮的待修：`docs/acceptance.md` 里“已勾而无审查文件”的清单以 R27.130 … | TASKS 2567 |
| R28.18 | [!] | 发布流程拒绝替换已发布版本的同名资产（R28.4 的根因）：标签的发布里已有同名而摘要不同的资产即失败、不覆盖；远端标签… | TASKS 2571 |
| R28.20 | 已勾 | `persist` 的同一毛病（R28.7 的根因）在别处：`crates/ely-files/src/crash.rs… | TASKS 2579 |
| R28.21 | 已勾 | 重做 R28.10（`docs/standing.md` 改为新流程，`docs/agent-text.md` 的表同改… | TASKS 2586 |
| R28.22 | 已勾 | 各发布机的共享引擎（`ELY_SHARE`）带补丁 0229 重建并验证：Mac arm64、Mac Intel（有该机… | TASKS 2594 |
| R28.23 | 已勾 | R28.6 加的回归 `a_deck_read_right_after_deleting_the_shown_slide… | TASKS 2603 |
| R28.24 | 已勾 | （优先，main 的 CI 红）`pr.yml` 的 checks 任务自 3267ceb9（R28.6 合入）起败于 … | TASKS 2611 |
| R28.25 | 已勾 | （优先，main 的 CI 红）`pr.yml` 的“Panics listed with reasons”自 R28.… | TASKS 2618 |
| R28.26 | 已勾 | #207 ElyTable 在 Windows 单独打开 csv 一直停在“正在加载”（先开一个 xlsx 再双击 cs… | TASKS 2625 |
| R28.27 | [!] | 外部 PR #208（OmarGonD，ElyPDF 大图 PDF 加载慢、半页先出）：head 2e7c5917，11… | TASKS 2632 |
| R28.28 | 已勾 | `gpui-pre` 0.3.16（crates.io 2026-12-07T04:40Z 发布；现钉 =0.3.15，… | TASKS 2663 |
| R28.29 | 已勾 | 组件库 `Ely-GPUI-Components` 升到 `gpui-pre` 0.3.16（R28.28 的前置）：三… | TASKS 2670 |
| R28.30 | 已勾 | 内核层的同类隐患（R28.26 查出，不挡 0.1.21）：过滤器带选项界面而加载没给选项时（Calc 文本过滤器、Wr… | TASKS 2678 |
| R28.33 | 已勾 | main 的 CI 红（优先）：`pr.yml` 的 deny 步自 6c122673 起败于新公告 RUSTSEC-2… | TASKS 2684 |
| R28.34 | 已勾 | 带内核的计时测试在机器忙时偶发失败（一天内见到 `busy::queued_keys_share_one_hold_of… | TASKS 2689 |
| R28.41 | 已勾 | R28.34 的余项（都是测试）：ely-lok `latency` 放行后恢复带期限的结束回执（现直接 join，漏唤… | TASKS 2700 |
| R28.35 | 已勾 | 其余四棵共享引擎树带 0230 重建（Mac arm64、Mac x86_64、Omarchy、发布 VM 7884），… | TASKS 2722 |
| R28.32 | 已勾 | 带内核的测试偶发 `version BuildId is development`（内核启动时没从 `version.i… | TASKS 2727 |
| R28.36 | 已勾 | 组件库 main 的 deny 红（heapless 0.9.3、url 2.5.8、cookie 0.18.2、ser… | TASKS 2737 |
| R28.39 | 已勾 | 议题 #209：ElyDoc 修订标记可选按操作着色（插入、删除各一色）或按修订人着色（同一人同色），仍以下划线与删除线… | TASKS 2742 |
| R28.40 | 未做 | 议题 #210：ElyDoc 两端对齐的中文段落里只有几个字的短行被拉满整行（报告在修订标记视图；是否由修订标记触发未定… | TASKS 2755 |
| R28.44 | [!] | 议题 #211（并看 #195，同是 macOS、0.1.18 的页数不跟上）：长 docx 自动分页停在第 2 页，文… | TASKS 2761 |
| R28.45 | 已勾 | `ely_ui::settings::switches::set`（AUTOSAVE、NOTIFY、STRUCK、BY_… | TASKS 2775 |
| R28.46 | 已勾 | R28.32 合入后 `version.ini gave no buildid; saying development`… | TASKS 2783 |
| R28.47 | 已勾 | 补丁 0231–0233（及届时已合入的 0234）在其余各机的共享引擎上重建：Mac（-p 6632）、Omarchy… | TASKS 2795 |
| R28.48 | 已勾 | 独占内核的 program 目录时 lok worker 以 0xc0000005 崩（R28.46 调查时所见：镜像内… | TASKS 2805 |
| R28.49 | 已勾 | 组件库 main（7bb9d71d，2026-12-08）对 pin c406cdef 有代码改动（forms 的焦点、… | TASKS 2812 |
| R28.50 | 已勾 | 议题 #212（ElyPDF）：高亮可选颜色。先由 dev 调查现状（高亮怎么建、颜色写在哪、MuPDF 注释的颜色接口… | TASKS 2821 |
| R28.51 | 已勾 | `scripts/apply-lo-patches.sh --check` 只比对当前序列里的补丁所改的文件：从序列中间… | TASKS 2831 |
| R28.53 | 已勾 | 接 R28.44：在 e00223ef 上修第 3 轮的阻断后合入。诊断的“编辑”改用与 `view/input.rs`… | TASKS 2839 |
| R28.80 | 未做 | PR #182（无界面命令行模式）：与“每个应用只跑一份”的常设决定相抵，2026-12-03 已答复由项目所有者定。取… | TASKS 2843 |
| R28.37 | [!] | gpui 的来源改成 `ELY-Open-Source/ely-gpui-pre`（用户 2026-12-07 定；先说… | TASKS 2848 |
| R28.38 | 已勾 | 接 R28.37：在 `failed/R28.37`（0025ac76）上修完第 3 轮的三条阻断与一条待修后合入（gp… | TASKS 2869 |
| R28.54 | 已勾 | main 的 pr.yml 在 bc2ca965 败于 deny.sh：serde、serde_core、serde_d… | TASKS 2882 |
| R28.55 | [!] | `pr.yml` checks 任务里 verify 没有的其余机械检查搬进 verify：`compatibility… | TASKS 2889 |
| R28.56 | 已勾 | verify 从带 `SSH_ASKPASS` 或 `GIT_ASKPASS` 的环境起（如 Git Bash 登录壳设… | TASKS 2907 |
| R28.57 | 已勾 | `ely-show tests::timer::all_slides_share_a_countdown_and_one… | TASKS 2914 |
| R28.58 | 已勾 | `ely-ui stalls::tests::a_busy_loop_is_busy_and_an_on_time_wa… | TASKS 2923 |
| R28.59 | 已勾 | `ely-platform` 的 `tests/media.rs` 在 GitHub 托管的 Windows（windo… | TASKS 2928 |
| R28.60 | 已勾 | ely-gpui-pre 0.3.16 分支头 ff4ee938（2026-12-09，两笔 Windows 窗口修复：… | TASKS 2936 |
| R28.61 | 已勾 | 议题 #213（ElyDoc，Linux）：字体 name 表有英文、中文两条家族记录（如 `FangSong`、`仿宋… | TASKS 2943 |
| R28.62 | [!] | 议题 #214（ElyTable，Windows）：在筛选箭头上按住至菜单出现再松开，选值后点“筛选”报“文档在此间已改… | TASKS 2963 |
| R28.63 | 已勾 | 补丁 0237 在其余各机的共享引擎上重建：Mac 两棵树（-p 6632，arm64 与 `~/ely-share-x… | TASKS 2978 |
| R28.64 | 已勾 | R28.41 余下的两个偶发，根因未定：ElyMail `crates/ely-mail-engine/tests/sm… | TASKS 2981 |
| R28.65 | 已勾 | `tests/scripts/workflows.py` 余下两条子串规则：`"panics.py" not in ru… | TASKS 2993 |
| R28.66 | 已勾 | ely-lok `client::tests::paged::a_long_docx_lays_out_every_pa… | TASKS 2998 |
| R28.67 | 已勾 | ElyDoc `tests::remote::body::thousands_of_tracked_deletions_… | TASKS 3006 |
| R28.68 | 已勾 | 组件库 main（b4cb53d9，2026-12-09）对 pin c4498099 有代码改动（ely-editor… | TASKS 3014 |
| R28.69 | 已勾 | ely-lok `client::tests::paged::a_long_docx_lays_out_every_pa… | TASKS 3022 |
| R28.70 | 已勾 | ely-doc `tests::markdown::a_document_exports_as_markdown` 偶发… | TASKS 3053 |
| R28.71 | 已勾 | 组件库 main 1defed22（2026-12-10）对 pin d5312025 多 2 个提交（bench 预算… | TASKS 3063 |
| R28.72 | 已勾 | 组件库 main cc77c2e4（2026-12-10）对 pin 685bcba8 多 1 个提交（只改 `Ely-… | TASKS 3068 |
| R28.73 | 已勾 | main b1dcbb2f 的 `pr`（只改 TASKS.md）verify (ubuntu-24.04) 败于 el… | TASKS 3072 |
| R28.74 | 已勾 | #216（rsspdx，2026-12-10T09:58Z，enhancement）：macOS 上 ElyPDF 不响… | TASKS 3079 |
| R28.92 | 已勾 | Omarchy 上 ElyDoc 替代字体单测又败（R21.37g 所记同一症状，当时未查到原因）：文档要 FangSo… | TASKS 3091 |
| R28.93 | 已勾 | 组件库 main 8a62e189（2026-12-10T17:49Z）对 pin cc77c2e4 多 10 个提交（… | TASKS 3101 |
| R28.75 | [!] | #217（tomjuggler，2026-12-10T20:55Z，enhancement）：ElyDoc 邮件合并生成… | TASKS 3111 |
| R28.94 | 已勾 | 重做 R28.75 第 3 轮的两条待修，设计不再改（超出三轮之规，lead 定，先例 R28.31）：①预览在点击时重… | TASKS 3123 |
| R28.95 | 未做 | #218（liusuo135，2026-12-10T23:32Z，缺陷，ElyMark macOS）：打字机模式（F9）… | TASKS 3131 |
| R28.96 | 已勾 | #219（liusuo135，2026-12-11T05:15Z，缺陷，ElyMark macOS）：编辑模式下点在段末… | TASKS 3138 |
| R28.97 | [!] | #220（CNife，2026-12-11T05:57Z，缺陷，ElyDoc Linux）：Hyprland 加载 cu… | TASKS 3146 |
| R28.98 | 已勾 | 组件库 main a048a9e0（2026-12-11T06:03Z，T87）对钉 8a62e189 改 ely-do… | TASKS 3161 |
| R28.99 | 已勾 | main 75c0e870 的 pr.yml（run 48790574617）checks 任务败：cargo-deny… | TASKS 3167 |
| R28.100 | 已勾 | 发布机 7884（Windows 发布任务的机器）内核源码树 `engines/lo-src` 的 `apply-lo-… | TASKS 3174 |
| R28.90 | 已勾 | 冻结后修完即发 0.1.21（最新发布 v0.1.20 加 1）：前置照 `docs/standing.md` 的发布条… | TASKS 3183 |
| R28.101 | 已勾 | 重定向取消测试的证据（R28.90 下取消修复的 [!] 余项，发布阻断）：证明调用方离开后下载线程不再跟随重定向 | TASKS 3217 |
| R28.103 | [!] | R28.97 的 [!] 余项（#220，发布阻断）：所绑 seat 换成另一个时，剪贴板、拖放、primary sel… | TASKS 3224 |
| R28.104 | 已勾 | R28.103 的 [!] 余项（#220，发布阻断）：退役源的 `Cancelled`、`DndFinished` 销… | TASKS 3237 |
| R28.102 | 已勾 | 先取前台的恢复副本也让给后开的文件（R28.90 下恢复前台修复的 [!] 余项，发布阻断） | TASKS 3244 |
| R28.91 | 未做 | 0.1.21 验收：核对表写进 `docs/acceptance.md`，逐条列冻结清单里议题的关闭或等待状态、整体审查… | TASKS 3250 |

整体审查：
- 范围：R28.90 的发布准备（版本改 0.1.21、`site/changelog/0.1.21.md`、`docs/releases/0.1.21.md`），不含发布前置。
- 第 1 轮 FAIL（report bfr7inynvkmfz6vc6qg8nqfc）：免测与“等上游不挡”与 standing 相抵；标签须指向测过的提交；`[!]` 数；0.1.20 是替换版；更新日志三处说过头。改后 #218、#219、#220 挡发布（`docs/decisions.md` 2026-12-11）。
- 第 2 轮 FAIL：更新日志的 #218 与 ElyTree 两处仍缺条件。第 3 轮 PASS。
- 其后用户 2026-12-12T01:35Z 定 #218 不挡发布（`docs/decisions.md`）。
- 冻结后的修复各自送审：R28.96 改钉 fa6d58d6 第 2 轮 PASS；R28.101 第 3 轮 PASS；R28.102、R28.104 第 1 轮 PASS。三轮未过的：R28.90 下的取消修复与恢复前台修复（余项另立 R28.101、R28.102），R28.97、R28.103（余项至 R28.104）。
- 全节的终审：TASKS 无记录；本表尚未送审。

发布经过：
- 2026-12-12T04:04:45Z 推 `v0.1.21`（签名标签，指 59172fed），release 运行 48928693007。05:22:25Z 四个任务皆 success（macos 04:31:41Z、linux 04:45:49Z、windows 05:02:21Z、macos-intel 05:22:25Z）。
- 标签前的 release-tests：27b84364 上 Omarchy 02:18:53–02:33:50Z RT_EXIT=0（122 组），Mac arm64 02:18:57–02:36:06Z RT_EXIT=0（117 组）；7884 于 59172fed 03:15:31–03:45:54Z rc=0（119 组 0 败，补丁 `--check` 过，vendor 四包过）。59172fed 与 27b84364 只差 TASKS、发布记录、front.rs 的 rustfmt 折行与 Windows 重启首开记录（`docs/perf/2026-12-11-13th-Gen-Intel-R-Core-TM-i5-13500H-Windows-reboot.md`，4b56bd8f）。Rosetta 下的 Intel 由 release.yml 的 `ci.sh` 门跑。
- 03:55Z：59172fed 的 pr（48922994319）与 Push on main 皆 success；三端 `baseline.py --check 0.1.21` 过；`release-gate.py 0.1.21` 过。
- Windows 八份清单写成 `"version": "0.1.20"`，URL 指 `v0.1.20/`（sha256 与 setup.exe 摘要相符）。根因：7884 上 `ely-ci/ElyOffice` 是 release 任务的检出，04:59:04Z（makensis 打包中）被本项目早先留在 7884 的一次性计划任务改动：`elyrt0121`（`git checkout --force --detach d6b63f0d` 后跑 release-tests）与 `elybench21`（在同一检出跑 `bench.py`）的触发时刻都写作 2026-12-11T23:59（本地，即 04:59Z），到点自起。检出因此到 d6b63f0d（0.1.20 的 Cargo.toml），其后 `packaging/manifest.sh` 读到旧版本。05:50Z 停 `elyrt0121`、杀其进程，删 7884 上本项目已跑完的一次性任务。安装包不受影响：Windows 任务日志（job 150485357727）里各 release 构建皆编 `v0.1.21`，最后一次 04:53:36Z 完成，早于检出被移；安装包的内容取自未跟踪的 `target/stage`，`git checkout --force` 不动它，`release-tests.sh` 与 `tests/perf` 也不写它；版本由 `-DVERSION` 在改动前传入。d6b63f0d 与 59172fed 之间 `scripts`、`packaging`、`.github` 只差 `scripts/build-libreoffice.sh` 与 `scripts/README.md`，故检出被移后跑的打包、上传与核对步骤与标签上的同为一份。未静默安装已发布的 setup.exe 读版本（移交下一节）。
- 以本机 `update-key.txt` 重写这八份清单（只改版本与 URL 的标签），`packaging/sign.sh` 重签，`gh release upload --clobber` 替换清单与 `.sig`。
- 复核：18 份清单皆以 `update::KEY` 验签通过，版本 0.1.21，URL 指 `v0.1.21/`；所指文件在资产里，`state` 为 uploaded，`digest` 与清单 sha256 一致。
- 补证（2026-12-12，R29.12）：06:32–06:55Z 一次在原装 0.1.21 之上以 `/S` 尝试安装，命令到 900 秒超时被终止，无退出码，只核得原装处现有文件，作废。06:52–07:01Z 重做：7884 以公开链接下载 `ElyOffice-0.1.21-windows-x86_64-setup.exe`，SHA-256 7dedfa3a…cde7f8070 与已发布的 `ely-office-windows-x86_64.json` 所记一致；先以原装处 `uninstall.exe /S _?=装处` 卸载（数据保留），退出码 2，装处 `ely-doc.exe`、`ely-pdf.exe`、`ely-login.exe` 剩 0 个，卸载项仍在（`_?=` 令卸载程序在装处运行、删不掉自身，`packaging/windows/installer.nsi` 的 ElyLast 即报错并留下卸载项，属本次调用方式）；再以 `Start-Process -PassThru` 加 `WaitForExit` 运行安装包 `/S`，退出码 0。装出的三个程序各 1 份，与 7-Zip 从安装包取出的同名文件 SHA-256 两两相同（6f1350e6…、da86a870…、f8b4c2fb…）；三者含 “0.1.21” 分别 6、5、1 处，含 “0.1.20” 0 处；卸载项 DisplayVersion 0.1.21；文件时间 2026-12-12T04:42–04:53Z（安装包保留原时间），早于检出被移的 04:59:04Z。下载目录与脚本已删。
- 发布说明取 `site/changelog/0.1.21.md`（去标题），设为正式与最新：`releases/latest` 为 v0.1.21，46 件资产（2026-12-12 以 `gh api` 复核）。
- 留言 #195（7645357541）、#218（7645357760），两者保持开启。官网 `pnpm run deploy`（Cloudflare 版本 c186cdb6），`/release.json` 与 `/changelog` 为 0.1.21。

GitHub 核对（2026-12-12，`gh`）：冻结时刻为 2026-12-11T17:00Z（周五 12:00 纽约），TASKS 记“已冻结 2026-12-11T17:03Z”。开着的议题 5 个、PR 2 个，皆开于冻结前；冻结后无新开的议题与 PR。
- 冻结前开、在等报告者（末条留言为本方）：#128（末条 2026-11-26）、#187（2026-12-02）、#195（2026-12-12，R28.90 发布后请报告者在 0.1.21 上重试，R28.44）、#210（2026-12-08，未复现，R28.40 未做）。
- 冻结前开、用户定不挡：#218（用户 2026-12-12 定；部分修复随 0.1.21，余两处在组件库 #38，R28.95 未做）。
- 冻结前开的 PR：#182（MagicLizi，head e38da84d 未变，与“每个应用只跑一份”相抵，待项目所有者定，R28.80 未做；末条留言为本方，2026-12-03）、#208（OmarGonD，head 43115688 未变，R28.27 [!]；末条留言为本方，2026-12-07）。
- #94（AUR）、#177（Windows 签名）已于 2026-12-06 关闭，用户 2026-12-07 定仍跳过，不在开着之列。
- R28 期间关闭、TASKS 有记录的：#204（R28.3）、#205（R28.5）、#206（R28.4）、#207（R28.26）、#209（R28.39）、#211（R28.44、R28.66、R28.69）、#212（R28.50）、#213（R28.61）、#214（R28.62）、#215（并入 R28.60）、#216（R28.74）、#217（R28.75）、#219（R28.96）、#220（R28.97、R28.103、R28.104）。
- 冻结补扫记：维护者于 2026-12-11T16:19–16:22Z 关闭 #83、#124、#127、#146、#152、#175、#176、#191，不留言。

CI 与 verify：
- main 头 4e0863cd：`pr` 48936490820 success，CodeQL（Push on main）48936492469 success（2026-12-12T06:05Z 查）。其前 80076d6d 的 pr 48936176298、CodeQL 48936175640 皆 success。
- verify：main 头 4e0863cd 的 pr 运行 48936490820，三端第 9 步 verify 皆成功，汇总为“verify: every check passed”：Ubuntu（任务 150510971558）cargo test 1877 过 0 败 6 忽略，macOS（150510971560）1832 过 0 败 6 忽略，Windows（150510971631）1821 过 0 败 6 忽略。带引擎的门 `release-tests.sh` 见上“发布经过”：Omarchy 122 组 RT_EXIT=0，Mac arm64 117 组 RT_EXIT=0（皆 27b84364），7884 119 组 rc=0（59172fed）。

顾问终审（2026-12-12，(d)，report sph70vau2yerwt8fko2xwy8c）：PASS。独立核了最新发布、标签、main 头 CI、开着的议题与 PR；建议补的 Windows 安装包理由、R28.42/43 的说明与搬进下一节的三条已补，静默安装读版本移交下一节。reviewer 两轮，第 2 轮 PASS。

搬进下一节：
- 上表 [!] 中仍有余项的：R28.18、R28.27、R28.55、R28.62。其余 [!] 的余项已由后续条做完，不再移交：R28.10→R28.21，R28.14→R28.31，R28.37→R28.38，R28.44→R28.53、R28.69，R28.75→R28.94，R28.97、R28.103→R28.104（#220 已关）。
- 未做的 R28.40（#210）、R28.80（#182）。
- #218 的余项（R28.95）：刚在一块键入后按另一块仍居中；超 128 KiB 的文档按下后仍延迟滚动。等组件库 #38。
- 等报告者的四条（`docs/releases/0.1.21.md` 所列）：#128、#187、#195（在 0.1.21 上重试，R28.44）、#210（未复现，R28.40）。
- 新：`scripts/ci.sh` 不核发布运行中检出仍在标签的提交；计划任务以“到点自起”的触发时刻建。7884 的 `ely-ci/ElyOffice` 于 04:59:04Z 被本项目留下的一次性任务 `elyrt0121` 检出到 d6b63f0d，Windows 清单因此写成 0.1.20。发布核对加一步：清单里的版本与 URL 的标签须与发布的标签相符，拦住各种成因。
- 新：发布机的共享状态被发布之外的工作改动而无人知，同类两起：上条的计划任务；Omarchy 共享引擎的 `engines/openssl` 于 12-09 被以宿主编译器重建（R28.90 下 2026-12-11T22:25Z 记）。
- 新：在 7884 或本机静默安装已发布的 0.1.21 setup.exe，读装出的应用版本，补直接证据。
- R28.18 带过去时注明：规则须给更正留一条有记录的路（本次以 `--clobber` 替换了八份清单与 `.sig`）。
- Windows（7884）ElyShow、ElyMail 日常起动 P95 仍慢过三成（859 对 625、344 对 250），缘由未明（R28.90 下记“带到下一节”）。
  - 补查（2026-12-12，R29.13）：同机同时段交替起动 0.1.19 与 0.1.21（572e6f86）各 30 次，`ELY_SMOKE=1`。起动到退出（基准的量法）P95：ElyShow 1657 对 1800 ms（+8.6%），ElyMail 850 对 821 ms（−3.4%）；首帧 P95：ElyShow 463 对 545 ms（+17.7%），ElyMail 546 对 568 ms（+4%）。本轮未重现三成的差；原记录的差（复跑为 e3ca371b，其后 pin 换过）原因未定，假设为 7884 的时段差。慢的几次与 worker 起动重叠（ElyShow 窗口显示到根建成 850 ms）或停在 ElyMail 收集内嵌字体一段（300 ms），未分段计时；代码追读显示该路径不同步等 worker。细节见 TASKS R29.13。


## R29 定时扫描与每周发布（0.1.22）

2026-12-19 据 `tasks/TASKS.md` 生成（提交 1a0e0f39，main 头）。表由脚本从 TASKS 的 R29 节逐条取出（`- [x]`、`- [!]`、`- [ ]` 开头的 R29 条），“事”取各条前 60 字。“已勾”是 TASKS 里该条为 `[x]`，不等于有入库的通过结论（见下段）；“[!]”是轮数用尽、外部阻塞或待用户定，未解决的问题写在该条之下；证据（测试名、审查结论、提交）以 TASKS 为准；表里的“TASKS <行号>”是提交 1a0e0f39 的行号。

R29 条目 77 条：`[x]` 66，[!] 2，未做 9（R29.5、R29.6、R29.7、R29.8、R29.29、R29.30、R29.59、R29.60、R29.91；R29.91 即本条）。`tasks/reviews/` 下以 R29 开头的审查文件 74 份，文件名带上编号的已勾条 34 条：R29.36、R29.37（合审 `tasks/reviews/R29.36-R29.37-r1..r3.md`）、R29.40、R29.41、R29.42（合审 `tasks/reviews/R29.40-R29.42-r1..r3.md`）、R29.43、R29.45、R29.46、R29.47、R29.48、R29.49、R29.51、R29.52、R29.53、R29.54、R29.55、R29.56、R29.57、R29.58、R29.61、R29.62、R29.63、R29.64、R29.65、R29.67、R29.68、R29.69、R29.70、R29.71、R29.72、R29.73、R29.74、R29.75、R29.90（`R29.90-r1..r2`、`-lok-`、`-notes-`、`-film-` 四组）。其中末轮文件首行为 FAIL 的：R29.43、R29.46、R29.49、R29.52、R29.64、R29.74，三轮用尽后照常合并，余项另立复审 R29.45、R29.47、R29.53、R29.54、R29.67、R29.75，复审皆 PASS（各条首行写明“复审通过”）；R29.36、R29.37 的合审第 3 轮文件首行 FAIL：其中 R29.36 PASS，R29.37 的三处余项（跳转地址解析、每跳重置 20 秒、测试可能挂住）修后未再审，用户 2026-12-14 接受并关闭 #230（R29.37 条下记），该条为 `[x]` 而非 `[~]`，未计入 `docs/releases/0.1.22.md` 所报“2 fixes … not been reviewed again”。R29.50 与 R29.58 合审，结论在 `tasks/reviews/R29.58-r1..r3.md`（第 3 轮 PASS），文件名不带 R29.50。其余 31 条已勾没有入库的审查文件，审查由 reviewer 回报，结论只记在 TASKS 条下，本表不称它们过审：R29.1、R29.2、R29.3、R29.4、R29.9、R29.10、R29.11、R29.12、R29.13、R29.16、R29.17、R29.15、R29.14、R29.19、R29.20、R29.21、R29.22、R29.23、R29.24、R29.25、R29.26、R29.27、R29.28、R29.31、R29.32、R29.33、R29.34、R29.35、R29.38、R29.39、R29.66；其中 R29.39 的改钉随 R29.51 审（`tasks/reviews/R29.51-r1.md`），R29.66 只是答复 #236，不涉代码。[!] 的 2 条：R29.18（#223，第 3 轮 FAIL 的两条余项由 R29.19 做完，第 3 轮 PASS，#223 于 2026-12-12T11:10Z 关闭，条仍记 [!]）、R29.44（#234 之二，等报告者的内嵌样本）。

同号：无。R29.76–R29.89 未用（R29.90 发布、R29.91 验收沿 R28 的编号），不计入 77 条。表照 TASKS 的先后排列（R29.18 在 R29.16 之前，R29.15 在 R29.14 之前）。

| 编号 | 状态 | 事 | 位置 |
| --- | --- | --- | --- |
| R29.1 | 已勾 | 接 R28.18：发布流程拒绝替换已发布版本的同名资产，换设计（见 R28 提案：脚本从不自动删资产，标签一次请求解到提… | TASKS 3271 |
| R29.2 | 已勾 | 接 R28.27：外部 PR #208（ElyPDF 大图 PDF 加载慢、半页先出），head 43115688；第 … | TASKS 3274 |
| R29.3 | 已勾 | 接 R28.55：`pr.yml` checks 任务里 verify 没有的其余机械检查搬进 verify（余项见 R… | TASKS 3280 |
| R29.4 | 已勾 | 接 R28.62：#214（ElyTable，Windows）筛选箭头按住至菜单出现再松开的余项（见 R28.62） | TASKS 3286 |
| R29.5 | 未做 | 接 R28.40：#210 等报告者（末条 2026-12-08，未复现）；每次扫描看回复 | TASKS 3292 |
| R29.6 | 未做 | 接 R28.80：外部 PR #182，head e38da84d，等作者 | TASKS 3293 |
| R29.7 | 未做 | 接 R28.95：#218 余项（刚在一块键入后按另一块仍居中；超 128 KiB 的文档按下后仍延迟滚动），等组件库 … | TASKS 3294 |
| R29.8 | 未做 | 等报告者：#128（末条 2026-11-26）、#187（2026-12-02）、#195（2026-12-12，请在… | TASKS 3295 |
| R29.9 | 已勾 | 组件库 pin 跟上 main：526c41e → 906b3861（其间 3 个提交只改组件库的任务与审查记录，无源码… | TASKS 3296 |
| R29.10 | 已勾 | 发布核对加一步：清单里的版本与 URL 的标签须与发布的标签相符；`scripts/ci.sh` 核发布运行中检出仍在标… | TASKS 3299 |
| R29.11 | 已勾 | 发布机的共享状态被发布之外的工作改动而无人知：Omarchy `engines/openssl` 12-09 被以宿主编… | TASKS 3302 |
| R29.12 | 已勾 | 在 7884 或本机静默安装已发布的 0.1.21 setup.exe，读装出的应用版本，补 R28.91 的直接证据 | TASKS 3310 |
| R29.13 | 已勾 | Windows（7884）ElyShow、ElyMail 日常起动 P95 慢过基线三成（859 对 625、344 对… | TASKS 3313 |
| R29.18 | [!] | 新议题 #223（I-have-an-intellectual-disability，09:12Z）：ElyMail 收… | TASKS 3324 |
| R29.16 | 已勾 | main 6ed68890 的 pr（48952260858）只败 verify (macos-15)：`crates/… | TASKS 3336 |
| R29.17 | 已勾 | main 97fffc01 的 pr（48952485168）只败 verify (windows-2025) 的 pe… | TASKS 3342 |
| R29.15 | 已勾 | 外部 PR #222（pf-sjtu，head c2862981）：为 #221 加 `windows-arm64.ym… | TASKS 3347 |
| R29.14 | 已勾 | 批末三机全量（R29.2–R29.4、R29.9–R29.13 合跑，main ac06c643） | TASKS 3351 |
| R29.19 | 已勾 | #223 续（R29.18 第 3 轮未决 2 条）：连续看失败只请求一次全量同步；全量同步与只发改动开始前先登出 `h… | TASKS 3429 |
| R29.20 | 已勾 | 新议题 #224（I-have-an-intellectual-disability，2026-12-12T09:25Z… | TASKS 3438 |
| R29.21 | 已勾 | CI：936aab97 的 pr 在 windows-2025 败于 `tests/perf/test_lineage.… | TASKS 3449 |
| R29.22 | 已勾 | 组件库 pin 跟上 main：906b3861 → 0c63e31b（其间 1 个提交只改 `Ely-GPUI-Com… | TASKS 3453 |
| R29.23 | 已勾 | 新议题 #225（balupton，23:45Z）：想先看截图或演示视频再装 | TASKS 3458 |
| R29.24 | 已勾 | 组件库 pin 跟上 main：0c63e31b → d340e955（其间 1 个提交只改 `Ely-GPUI-Com… | TASKS 3465 |
| R29.25 | 已勾 | 新议题 #226（rplague，09:04Z）：ElyDoc/Linux 文档字体写“宋体”、内核字体列表只有“Sim… | TASKS 3469 |
| R29.26 | 已勾 | R29.25 第 2 轮登记：组件库 `Select` 以 info 记选中值（`Ely-GPUI-Components… | TASKS 3479 |
| R29.27 | 已勾 | R29.26 登记：菜单选中项以 info 记标签（`ely_core::menus::menu`），数据验证下拉与拼写… | TASKS 3484 |
| R29.28 | 已勾 | R29.27 登记：公式补全（`ely_editor::hints`）与收件人建议（`ely_core::forms::… | TASKS 3489 |
| R29.29 | 未做 | 新议题 #227（WebbYoung，10:24Z，功能请求）：希望 ElyDoc 显示 Word、WPS 建的文档与 … | TASKS 3495 |
| R29.30 | 未做 | 组件库日志里的选中值（R29.25–R29.28 的后续）：组件库许多控件在 info 记用户选中、输入或打开的标签、标… | TASKS 3500 |
| R29.31 | 已勾 | CI：main 的 pr 在托管 Ubuntu 上两次败于 `apt-get update`：镜像自带的 package… | TASKS 3503 |
| R29.32 | 已勾 | 组件库 pin 跟上 main：d340e955 → c76a876c 或其后（PR #41–#43、T96a：ely-… | TASKS 3507 |
| R29.33 | 已勾 | 组件库 pin 跟上 main：c76a876c → fb775e0a（其间 1 个提交只改 `Ely-GPUI-Com… | TASKS 3511 |
| R29.34 | 已勾 | 新议题 #228（tooclassyforthisworld，2026-12-14 03:04Z）：默认界面字体应随系统… | TASKS 3514 |
| R29.35 | 已勾 | 组件库 pin 跟上 main：fb775e0a → 98fbb441（只改 `Ely-GPUI-Components/… | TASKS 3522 |
| R29.36 | 已勾 | 新议题 #229（pnexus-wikii，2026-12-14 07:34Z，功能请求）：ElyMail 登录系统时自… | TASKS 3525 |
| R29.37 | 已勾 | 新议题 #230（pnexus-wikii，07:34Z，功能请求）：远程图片加全局选项“始终／询问（默认）／从不”，保… | TASKS 3531 |
| R29.38 | 已勾 | 新议题 #231（pnexus-wikii，07:34Z，Windows，0.1.18）：QQ 邮箱网页带格式的信在 E… | TASKS 3538 |
| R29.39 | 已勾 | 组件库 pin 跟上 main：98fbb441 → 21094ed3（随 R29.51 跟到 22e9664f）（PR… | TASKS 3549 |
| R29.40 | 已勾 | 新议题 #233 之一（维护者代 B 站用户 lili_p，19:58Z，Windows）：MS、WPS 做的表里原有的… | TASKS 3553 |
| R29.41 | 已勾 | 新议题 #233 之二：合并单元格等常用项只在菜单栏二级菜单里，右键菜单与右侧面板都没有 | TASKS 3561 |
| R29.42 | 已勾 | 新议题 #233 之三：PDF 图纸的细线与浅灰在 ElyPDF 里比 MS Edge、WPS 淡，后两者在小缩放下会加… | TASKS 3570 |
| R29.43 | 已勾 | 新议题 #234 之一（dfdsfg43s，08:15Z，Windows；R29.45 复审通过）：所附表格 B2 是指… | TASKS 3576 |
| R29.44 | [!] | 新议题 #234 之二（等报告者）：Excel 以“插入→对象→由文件创建”内嵌的 MP4（OLE 包，`xl/embe… | TASKS 3588 |
| R29.45 | 已勾 | R29.43 第 3 轮两条修复的复审（三轮已满后合成的后续任务）：`crates/ely-office/src/out… | TASKS 3592 |
| R29.46 | 已勾 | 新议题 #236（kubendorphin，03:43Z，Windows，0.1.21；R29.47 复审通过；#235… | TASKS 3595 |
| R29.47 | 已勾 | R29.46 第 3 轮两条修复的复审（三轮已满后合成的后续任务）：`crates/ely-office/src/fil… | TASKS 3605 |
| R29.48 | 已勾 | Ely 自己的风险检查读不懂 Office 包时不令打开失败（R29.46 顾问的根因建议，#236）：内核已载入（`o… | TASKS 3609 |
| R29.49 | 已勾 | 新议题 #237（R29.53 复审通过；ywxzm03，10:26Z，macOS，0.1.21）：.doc 封面“专业… | TASKS 3617 |
| R29.50 | 已勾 | 新议题 #238（LfufuL，14:42Z，Windows，0.1.21）：滚动条滑块不顾其下的底色，深色主题叠在白色… | TASKS 3629 |
| R29.51 | 已勾 | PR #240（维护者，#239）：gpui 由 `gpui-pre` =0.3.16 换为 Zed 官方的 `gpui… | TASKS 3640 |
| R29.52 | 已勾 | R29.49 拆出（#237；R29.54 复审通过）：行尾带下划线的空格在屏幕上不画线：`MsWordCompTrai… | TASKS 3643 |
| R29.53 | 已勾 | R29.49 第 3 轮一条修复的复审（三轮已满后合成的后续任务）：补丁 0242 的 `lcl_PapPair`（`w… | TASKS 3661 |
| R29.54 | 已勾 | R29.52 第 3 轮一条修复的复审（三轮已满后合成的后续任务）：补丁 0243 的 `portxt.cxx` 只在非… | TASKS 3664 |
| R29.55 | 已勾 | 新议题 #241（rsspdx，01:20Z，macOS，功能请求）：macOS 上 Ely 各应用不响应 Comman… | TASKS 3672 |
| R29.56 | 已勾 | 新议题 #242（determined-zhang，04:55Z，功能请求）：ElyPDF 加演示（全屏放映）：F5 从… | TASKS 3680 |
| R29.57 | 已勾 | Dependabot 警报 20、22（critical，2026-12-16T21:43Z）：`site/packag… | TASKS 3699 |
| R29.58 | 已勾 | 组件库 pin 跟上 main：22e9664f → 11be6d25（2f98a008 修 #56：`layout::… | TASKS 3705 |
| R29.59 | 未做 | ElyShow 的放映改用 `ely_office::present`（R29.56 顾问建议，发布后做，不挡 0.1.… | TASKS 3709 |
| R29.60 | 未做 | ElyPDF 演示的 Beamer 备注（#242 的第二步，不挡 0.1.22）：Beamer 以 `show not… | TASKS 3711 |
| R29.61 | 已勾 | 外部 PR #243（OmarGonD，head f7e4b84e，未签名）：ElyTable 列筛选对话框里搜索或“显… | TASKS 3713 |
| R29.62 | 已勾 | 组件库 pin 跟上 main：11be6d25 → 1709da4b（其 PR #57–#61 与 T113–T117… | TASKS 3722 |
| R29.63 | 已勾 | 新议题 #244（ochi-y，02:29Z，Windows，0.1.21）：ElyDoc 打开含多张上下环绕浮动图片的… | TASKS 3730 |
| R29.64 | 已勾 | 新议题 #245（ochi-y，02:56Z，Windows，0.1.21）：有更宽的横向页时，纵向页按整份文档宽度定留… | TASKS 3735 |
| R29.65 | 已勾 | 新议题 #246（ochi-y，03:10Z，Windows，0.1.21）：装了仿宋、楷体而无 GB2312 旧字库时… | TASKS 3743 |
| R29.66 | 已勾 | #236 报告者 01:48Z 回：删去内容后的副本 ElyShow 能开，原文件不能上传。做法：writer 撰答复，… | TASKS 3751 |
| R29.67 | 已勾 | R29.64 第 3 轮后修复的复审（三轮已满后合成的后续任务）：所拖之框、手柄按 `grip.from` 的页放，表格… | TASKS 3753 |
| R29.68 | 已勾 | 新议题 #247（ochi-y，05:50Z，Windows，0.1.21）：#244 之后 ElyDoc 首屏仍等到几… | TASKS 3754 |
| R29.69 | 已勾 | 新议题 #248（ochi-y，05:50Z，Windows，0.1.21）：DOCX 设了 `w:characterS… | TASKS 3760 |
| R29.70 | 已勾 | 新议题 #250（ochi-y，06:31Z，Windows，0.1.21）：约 60 页 DOCX 里快速上下拖纵向滑… | TASKS 3766 |
| R29.71 | 已勾 | 新议题 #251（ochi-y，06:57Z，Windows，0.1.21）：ElyDoc 打开样本后格式面板分批补齐：… | TASKS 3773 |
| R29.72 | 已勾 | 新议题 #249（like-kk，06:31Z，Windows，0.1.21）：ElyMark 打开附件 `显示错误.m… | TASKS 3779 |
| R29.73 | 已勾 | 新议题 #252（ywenhao，09:56Z，功能请求）：ElyMark 查看状态下点任务列表复选框直接切换 `[ ]… | TASKS 3783 |
| R29.74 | 已勾 | 新议题 #253（magisk-for-arm，13:25Z，功能请求）：ElyDoc、ElyTable、ElyShow… | TASKS 3790 |
| R29.75 | 已勾 | R29.74 第 3 轮余项的复审：lead 所修四条（LOK 安全上限、PDF 减少动效一屏、PDF 先选轴、只整数行… | TASKS 3798 |
| R29.90 | 已勾 | 冻结后修完即发 0.1.22（最新发布 v0.1.21 加 1）：前置照 `docs/standing.md` 的发布条… | TASKS 3804 |
| R29.91 | 未做 | 0.1.22 验收：核对表写进 `docs/acceptance.md`，逐条列冻结清单里议题的关闭或等待状态、整体审查… | TASKS 3829 |

整体审查：
- 范围：R29.90 的发布准备（版本改 0.1.22：`Cargo.toml`、`Cargo.lock` 只改本仓库 20 个包的版本，`docs/compatibility.md`；`site/changelog/0.1.22.md`；`docs/releases/0.1.22.md`），第 1 轮于 de47a3b3；不含发布前置（基准、首开、release-tests）。
- 第 1 轮 FAIL（`tasks/reviews/R29.90-notes-r1.md`）：① #218 的放行依据只写 0.1.21（`docs/decisions.md` 2026-12-12）；②–⑪ 更新日志十处条件说宽（#234、#243、#223 与 #224、#231、#208、#237、#238、#247、#249、#253 与 #228）；登记两节漏了 R29.62 的长行横滚与 R29.72 带入的 ElyTree 双击选词、三击选行。
- 第 2 轮 FAIL（`tasks/reviews/R29.90-notes-r2.md`）：#234、#253、#238 三处用词。第 3 轮 PASS（`tasks/reviews/R29.90-notes-r3.md`），`release-gate.py 0.1.22` 退出 0。
- #218：用户 2026-12-19 答“以后都不挡”，等上游修的余项一律不挡发布，写进 `docs/standing.md` 发布条前置与 `docs/decisions.md`（2026-12-19），发布记录改引此决定。
- 冻结后、标签前的修复各自送审：ElyPDF 单测不退出 app（托管 Ubuntu 的 verify 被压垮）改为 `Quitting`，`tasks/reviews/R29.90-r1.md` FAIL（漏三条）、`tasks/reviews/R29.90-r2.md` PASS；ely-lok 首屏让路的暂停在屏幕已整时撤去（release-tests 三端败于 `view::tests`），`tasks/reviews/R29.90-lok-r1.md` FAIL（缺不推时钟的回归测试）、`tasks/reviews/R29.90-lok-r2.md` PASS；R29.72、R29.73 改钉组件库 3c87fb10 第 2 轮 PASS；R29.74 三轮未过，余项复审 R29.75 第 1 轮 PASS。更新短片 `tasks/reviews/R29.90-film-r1.md` FAIL、`tasks/reviews/R29.90-film-r2.md` PASS。
- 三轮未过而照常合并的见上段；R29.37 的余项未再审（用户接受）。
- 全节的审查：reviewer 第 1 轮 FAIL（`tasks/reviews/R29.91-r1.md`），改后第 2 轮 PASS（`tasks/reviews/R29.91-r2.md`）；advisor 终审 PASS（`tasks/reviews/R29.91-final.md`），其带进 R30 的十条风险与待办在 R30 节立条。

发布经过：
- 四台机器的共享引擎带补丁 0242–0246 重建：7884 内核 25fe8328，Mac arm64 1494fdef，Mac Intel 0f63bc0f，Omarchy ee52ba4e（`apply-lo-patches.sh` 报 238 个补丁皆在）；Mac 两份共享引擎的 `engines/lo-src` 已无构建树，整套重建（R29.90 条下）。
- 基准与首开：三端 `baseline.py --check 0.1.22` 退出 0，记录 `docs/perf/2026-12-18-Mac16,10.md`、`docs/perf/2026-12-19-Mac16,10-install.md`、`docs/perf/2026-12-19-13th-Gen-Intel-R-Core-TM-i5-13500H-Linux.md`、`docs/perf/2026-12-19-13th-Gen-Intel-R-Core-TM-i5-13500H-Linux-install.md`、`docs/perf/2026-12-19-13th-Gen-Intel-R-Core-TM-i5-13500H-Windows.md`、`docs/perf/2026-12-19-13th-Gen-Intel-R-Core-TM-i5-13500H-Windows-install.md`、`docs/perf/2026-12-19-13th-Gen-Intel-R-Core-TM-i5-13500H-Windows-reboot.md`；慢过三成的重跑与缘由写在各记录里。7884 的计划任务 `elybench22` 已删，未建到点自起的任务。
- release-tests：c8b6b189 上三端皆 RT_EXIT=101，败在 ely-lok `view::tests`；Mac 上逐提交定位到 06bdb10f（合入 ochi-y 的 17b90cc3，首屏让路的暂停在屏幕已整后不撤），修于 18ab4513。18ab4513 上 Omarchy 15:52–16:09Z RT_EXIT=0（124 组），Mac arm64 15:52–16:10Z RT_EXIT=0（119 组）；7884 先败于 ElyTree `a_refused_credential_says_so`（计划任务的登录壳带 `SSH_ASKPASS`，同 R28.56），去掉三个 ASKPASS 变量后于 4798c043 16:25–16:54Z RT_EXIT=0（121 组），计划任务 `elyrt0122` 已删。18ab4513 与 4798c043 只差回归测试 `a_whole_screen_ends_the_pause_and_asks_again_at_once`（`crates/ely-lok/src/view/tests/reveal.rs`，Mac 上三次过）与审查记录；4798c043 与 da7462c9 只差 TASKS 与 `tasks/reviews/R29.90-lok-r2.md`（`git diff --stat` 核过）。Rosetta 下的 Intel 由 release.yml 的 `ci.sh` 门跑。
- 2026-12-19T17:43Z：da7462c9 的 pr（50513878633）与 CodeQL（50513878469）皆 success；推 `v0.1.22`（签名标签，指 da7462c9；本机 `git tag -v v0.1.22` 报 Good signature），release 运行 50518975408。四个任务皆 success：linux（155879805207）18:22:01Z、macos-intel（155879805009）18:38:06Z、windows（155879804876）18:42:43Z、macos（155879805052）19:04:41Z。
- 清单：TASKS 记 18 份清单 `.sig` 皆以 `update::KEY` 验签通过，四份统一清单与其包的 GitHub 摘要相符。本表另于 2026-12-19 下载 18 份清单复核：版本皆 0.1.22，URL 皆在 `v0.1.22/` 下（未重验签名）。`releases/latest` 为 v0.1.22，46 件资产，`state` 皆 uploaded（`gh api` 复核）。
- 发布说明（writer，中英，`.work/release-0.1.22.md`（本机，未入库））已贴，设为最新。更新短片 `site/video/update-0.1.22/`（九章，60 秒）；成片 `site/video/out/update-0.1.22.mp4`（本机，未入库）。官网部署：2026-12-19T20:05Z 于 1a0e0f39 `pnpm run deploy`（Cloudflare 版本 226b8f79）；之后 https://office.elygpui.com/changelog 列到 0.1.22，`/release.json` 为 0.1.22（部署前 `/changelog` 仍到 0.1.21，第 1 轮审查查出）。
- 发布后未在等待中的议题留言（各议题末条时刻见下）。

GitHub 核对（2026-12-19T19:10–20:00Z，`gh`）：冻结时刻为 2026-12-18T17:00Z（周五 12:00 纽约），TASKS 记“已冻结 2026-12-18T17:00Z”。R29 节提到的本仓库议题与 PR 中，开于冻结前而仍开着的议题 10 个、PR 1 个，与 `docs/releases/0.1.22.md` 所列相符。
- 冻结前开、在等报告者（末条留言为本方，除注明者）：#128（末条 2026-11-26T21:35Z，R29.8）、#187（2026-12-02T16:32Z，R29.8）、#195（2026-12-12T05:25Z，留言 7645357541，请在 0.1.21 上重试，R29.8）、#210（2026-12-08T07:30Z，未复现，R29.5）、#224（2026-12-12T16:31Z，留言 7655607607，请在 0.1.22 删除账号后重新添加验证发信，R29.8、R29.20）、#227（2026-12-13T11:15Z，留言 7671186800，请给样本与对比截图，R29.29）、#233（2026-12-14T22:18Z，留言 7715786109，问“错乱”的样本，R29.40；三件事 R29.40–R29.42 已勾）、#234（末条为报告者 2026-12-15T10:26Z，留言 7731658197“好的，感谢”，未附内嵌样本，R29.44 [!]；链接部分 R29.43 已勾）、#236（2026-12-18T06:15Z，留言 7832095600，请在 0.1.22 用原文件再试，R29.66；zip64 一类 R29.46–R29.48 已修）。
- 冻结前开、等组件库：#218（末条为本方 2026-12-12T05:25Z，留言 7645357760；余两处等组件库 #38，该议题仍开，R29.7；用户 2026-12-19 定等上游的余项不挡发布）。
- 冻结前开的 PR：#182（MagicLizi，head e38da84d 未变，末条为本方 2026-12-03T14:09Z，等作者，R29.6）。
- R29 期间关闭或合并、TASKS 有记录的：PR #208 合并 2026-12-12T08:11Z（R29.2）；#221 以 not planned 关 2026-12-12T08:19Z（报告者 08:31Z 接受，不立条）；PR #222 不合入、关 08:27Z（R29.15）；#223 关 2026-12-12T11:10Z（R29.18、R29.19）；#225 关 2026-12-13T00:13Z（R29.23）；#226 关 09:51Z（R29.25）；#228 关 2026-12-14T06:07Z（R29.34）；#229 关 15:00Z（R29.36；其后 PR #232 的作者 nDhnzr6r 与维护者的争执留言至 17:07Z，本流程不代答）；#230 关 15:00Z（R29.37）；#231 关 09:59Z（R29.38）；PR #232 作者自关 15:40Z、未合并（扫描记）；#235 报告者自关 2026-12-16T03:38Z（同 #236）；#237 关 2026-12-17T07:54Z（R29.49、R29.52；报告者 08:09Z 致谢）；#238 关 10:17Z（R29.50）；#239 随 PR #240 合并于 2026-12-16T21:42Z 关（R29.51）；#241 关 2026-12-17T07:52Z（R29.55）；#242 关 14:39Z（R29.56）；PR #243 合并 17:42Z（R29.61）；#244 关 2026-12-18T06:15Z（R29.63）；#245 关 07:11Z（R29.64）；#246 关 06:15Z（R29.65）；#247、#248、#250、#251 关 10:59Z（R29.68–R29.71）；#253 关 18:26Z（R29.74、R29.75，冻结前开、冻结后修）；#249、#252 关 2026-12-19T03:01Z（R29.72、R29.73，冻结前开、冻结后修）。
- R29 建节前已关、本节只做余项的：#214（2026-12-09 关，R29.4）、#220（2026-12-12T02:17Z 关，R28.104）。#155（已关）报告者 2026-12-14T08:46Z 致谢，无需动作。
- 冻结后新开、不在本节：#254（SinVC，2026-12-18T17:32Z，ElyShow 放映时阴影透明度）、#255（2026-12-19T14:29Z，Linux GNOME Wayland 窗口阴影与拖动缩放）、#256（2026-12-19T18:36Z，ElyTable 从右到左的工作表），皆开着，归下一节的扫描。

CI 与 verify：
- main 头 1a0e0f39（2026-12-19T19:05Z 推；与标签所指 da7462c9 只差 `site/video/update-0.1.22/`、TASKS 与两份短片审查记录）：`pr` 50527542437 success，CodeQL（dynamic）50527541594 success（2026-12-19T20:00Z 查）。其前 4363579e 的 pr 50523122583 success、CodeQL 50523121688 success。
- 其后的提交 f6688895 与本条的提交只改记录（验收表、TASKS、审查记录），CI 以 1a0e0f39 为证。
- 标签所指 da7462c9：`pr` 50513878633 success，三端 verify 皆汇总为“verify: every check passed”：Ubuntu（任务 155863947371）cargo test 1969 过 0 败 6 忽略，macOS（155863947335）1922 过 0 败 6 忽略，Windows（155863947365）1913 过 0 败 6 忽略；CodeQL 50513878469 success。
- verify：main 头 1a0e0f39 的 pr 运行 50527542437，三端 verify 皆汇总为“verify: every check passed”：Ubuntu（任务 155906448004）cargo test 1969 过 0 败 6 忽略，macOS（155906448048）1922 过 0 败 6 忽略，Windows（155906448124）1913 过 0 败 6 忽略；checks（155906447803）success。
- 本机（Windows）于本表写入后跑 `python3 scripts/verify.py --rules .`，末行“verify: every rule holds”；全量 verify 未在本条重跑。带引擎的全部测试以发布的门为证：`release-tests.sh` 于 18ab4513（Omarchy 124 组、Mac arm64 119 组）与 4798c043（7884 121 组）皆 RT_EXIT=0，见上“发布经过”与 R29.90 条下（TASKS 3823、3825）。

搬进下一节：
- 上表 [!] 中仍有余项的：R29.44（#234 内嵌 OLE 包，等样本）。R29.18 的余项已由 R29.19 做完，不再移交。
- 未做的：R29.5（#210）、R29.6（#182）、R29.7（#218，等组件库 #38）、R29.8（#128、#187、#195、#224）、R29.29（#227）、R29.30（组件库 #44，仍开）、R29.59（ElyShow 放映改用 `ely_office::present`）、R29.60（ElyPDF 演示的 Beamer 备注）。
- 等报告者而 TASKS 无未做条的：#233（R29.40 下等“错乱”的样本）、#236（R29.66，等报告者在 0.1.22 上用原文件再试）。
- 冻结后新开的 #254、#255、#256。
- 组件库 #66、#68 的修复已在所钉的 3c87fb10，两议题仍开着（组件库维护者关）。
- R29.37 的三处余项修后未再审，用户 2026-12-14 接受，条目 `[x]`、#230 已关；照 R28 的记法不标 `[~]`，发布记录的“2 fixes … not reviewed again”只计 `[~]`，不改。
- 待用户定：Outlook 个人账号的 Microsoft Graph 后端是否进后续计划（R29.20）；组件库只记 id 与个数（R29.28 另记，由 R29.30 与组件库 #44 跟进）。
- R29.56 的双屏演讲者视图未实测（三台测试机都只有一块屏）。
- Windows（7884）ElyMail 键到帧 P95 17 → 32（重跑 68），尾部未明（R29.90 下记“带到下一节”）。

## R30 定时扫描与每周发布（0.1.23）

2026-12-27 据 `tasks/TASKS.md` 生成（提交 11d0163f）。表由脚本从 TASKS 的 R30 节逐条取出，“事”取各条前 60 字，“TASKS <行号>”是提交 11d0163f 的行号。“已勾”是 TASKS 里该条为 `[x]`；“[!]”是轮数用尽或在等外部，未解决的问题写在该条之下；证据以 TASKS 为准。

R30 条目 112 条：`[x]` 84，[!] 9，未做 19（R30.91 即本条）。`tasks/reviews/` 下以 R30 开头的审查文件 184 份（不含本条自己的 bx），分属 78 个审查编号（多数以批次命名，如 R30-bw），入库的末份通过的 51 个，未过的 27 个。未过的里，R30-u 的第 2 轮通过只记在 TASKS，没有另存文件；其余都用满三轮或换编号再审，去向写在各条之下，下面“整体审查”另列发布前的几个。

| 编号 | 状态 | 事 | 位置 |
| --- | --- | --- | --- |
| R30.1 | 未做 | 接 R29.5：#210 等报告者（末条 2026-12-08，未复现）；每次扫描看回复 | TASKS 3846 |
| R30.2 | 未做 | 接 R29.6：外部 PR #182，head e38da84d，等作者 | TASKS 3847 |
| R30.3 | 未做 | 接 R29.7：#218 余项（刚在一块键入后按另一块仍居中；超 128 KiB 的文档按下后仍延迟滚动），等组件库 #… | TASKS 3848 |
| R30.4 | 未做 | 等报告者：#128、#187、#195、#233（#236 已回，转 R30.43）；每次扫描看回复（#224 报告者 … | TASKS 3849 |
| R30.5 | 未做 | 接 R29.29：#227（功能请求）ElyDoc 显示 Word、WPS 建的文档与 MS Office、WPS 一致 | TASKS 3850 |
| R30.6 | 未做 | 接 R29.30：组件库控件在 info 日志里记用户选中、输入或打开的值（违反 R27.65），等组件库 #44；记什… | TASKS 3851 |
| R30.7 | 未做 | 接 R29.44：#234 之二，Excel 内嵌的 MP4（OLE 包）在 ElyTable 里放不了，等报告者的样本 | TASKS 3852 |
| R30.8 | 已勾 | 接 R29.59：ElyShow 的放映改用 `ely_office::present` | TASKS 3853 |
| R30.9 | 已勾 | 接 R29.60：ElyPDF 演示的 Beamer 备注（#242 的第二步） | TASKS 3856 |
| R30.10 | 已勾 | Windows ElyMail 键到帧 P95 17 → 32 ms，同提交重跑 68，P50 不变，原因未明（R29.… | TASKS 3859 |
| R30.11 | 已勾 | 带引擎的测试不只在发布门上跑（终审第 2 条）：17b90cc3 的回归到发布当天才由 release-tests.s… | TASKS 3862 |
| R30.12 | 已勾 | ElyPDF 双屏演讲者视图从未在两块屏上跑过（终审第 3 条）：找一台双屏机器实测一次，或在帮助里写明未经双屏验证 | TASKS 3866 |
| R30.13 | 已勾 | Mac 两份共享引擎（`~/ely-share`、`~/ely-share-x86_64`）的构建树 12-14 后无故… | TASKS 3870 |
| R30.14 | 已勾 | `release-tests.sh` 在带 `SSH_ASKPASS`、`GIT_ASKPASS` 的环境里，ElyTr… | TASKS 3874 |
| R30.15 | 已勾 | 直接核对已发布的 0.1.22 安装包（终审第 6 条）：静默安装已发布的 setup.exe 并读出版本，另验证 0.… | TASKS 3878 |
| R30.16 | 已勾 | 基准的机器状态（终审第 7、8 条）：7884 跑全量前先核空闲；Windows 上 `bench.py --redo`… | TASKS 3883 |
| R30.25 | 已勾 | 新议题 #259（StarsInDmajor，2026-12-20T07:34Z，bug，0.1.20，Linux Wa… | TASKS 3890 |
| R30.26 | 已勾 | 新议题 #258（hiwt88-dotcom，2026-12-20T07:21Z，enhancement）：ElyTab… | TASKS 3893 |
| R30.27 | 已勾 | 新议题 #260（magisk-for-arm，2026-12-20T08:50Z，enhancement，App 填 … | TASKS 3896 |
| R30.27e | 未做 | ElyDoc 的合并形状：Writer 无 `SID_POLY_MERGE`，要内核补丁（形状的 SwDrawConta… | TASKS 3910 |
| R30.27f | 未做 | ElyDoc 拖动时的半透明副本：内核拖动中不报框，要补丁让 `MovDragObj` 报，或 ElyDoc 改走 ca… | TASKS 3911 |
| R30.24 | 已勾 | main 的 pr.yml 红（dec74465，运行 50591144846）：checks 与 ubuntu、mac… | TASKS 3913 |
| R30.17 | 已勾 | 新议题 #254（SinVC，2026-12-18T17:32Z）：ElyShow 放映时，Agent 生成的形状的低透… | TASKS 3921 |
| R30.18 | 已勾 | 新议题 #255（danxcheng，2026-12-19T14:29Z）：Linux GNOME Wayland 下客… | TASKS 3925 |
| R30.19 | 已勾 | 新议题 #256（Yasser-Cloud，2026-12-19T18:36Z）：ElyTable 打开 sheetV… | TASKS 3933 |
| R30.20 | 已勾 | 组件库 pin 3c87fb10 → 0dbb432e（等其 CI 绿）；第 3 轮后的修复经 R30.21 复审通过 | TASKS 3937 |
| R30.21 | 已勾 | R30.20 第 3 轮后修复的复审（三轮已满后合成的后续任务）：edge.rs 的底部拇指起点取中线 300 − t… | TASKS 3940 |
| R30.22 | 已勾 | 外部 PR #257（OmarGonD，2026-12-19T23:02Z，head c44d7c74，+215 −49… | TASKS 3944 |
| R30.23 | 已勾 | R30.22 的余项（等上游）：更新对话框经组件库 `open_hosted` 开窗，构建闭包在组件库内，系统文本缩放 … | TASKS 3956 |
| R30.28 | 已勾 | 组件库 pin 0dbb432e → c7709f71（等其 CI 绿）：带来 #74（R30.18 的阴影）与 #75… | TASKS 3959 |
| R30.29 | 已勾 | 新议题 #262（yaoyao368345，2026-12-21T03:49Z，Ubuntu 22.04，0.1.22 … | TASKS 3989 |
| R30.30 | 已勾 | 新议题 #263（同上，2026-12-21T03:49Z）：装字体或改 fontconfig 后重开 ElyDoc，常… | TASKS 3997 |
| R30.31 | 已勾 | 新议题 #264（同上，2026-12-21T03:50Z，feature）：ElyDoc 顶部“本机缺少字体”提示可点… | TASKS 4001 |
| R30.32 | 已勾 | 新议题 #261（Rosmeowtis，2026-12-21T01:37Z，enhancement）：ElyTable … | TASKS 4006 |
| R30.33 | 已勾 | 新议题 #265（obcda，2026-12-21T10:51Z，Windows）：WPS 里一页的文档在 ElyDoc… | TASKS 4011 |
| R30.34 | 已勾 | 新议题 #266（Murderd1，2026-12-21T11:17Z，macOS，0.1.21；留言 79106583… | TASKS 4022 |
| R30.35 | 已勾 | 新议题 #267（ek2536，2026-12-21T15:55Z，Windows，功能请求）：多页文档里单击鼠标中键进… | TASKS 4026 |
| R30.36 | 已勾 | 组件库 pin c7709f71 → c7fe5bf6（其 main 于 2026-12-21T18:54Z 前进两个提… | TASKS 4036 |
| R30.37 | 已勾 | R30.35 的缺陷（第 3 轮后的修复经 R30.38 复审通过）：中键自动滚动停在文档头或尾时，每次别处引起的重画都… | TASKS 4040 |
| R30.38 | 已勾 | R30.37 第 3 轮后修复的复审（三轮已满后合成的后续任务） | TASKS 4046 |
| R30.39 | 已勾 | 新议题 #268（pnexus-wikii，2026-12-22T05:16Z，Windows 11，0.1.21）：微… | TASKS 4053 |
| R30.40 | 已勾 | 新议题 #269（Mooling0602，2026-12-22T05:44Z，Linux，Nix）：flake.nix… | TASKS 4063 |
| R30.41 | 已勾 | （R30.49、R30.53 复审通过）新议题 #270（yaoyao368345，2026-12-22T05:49Z，… | TASKS 4069 |
| R30.49 | 已勾 | （R30.53 复审通过）R30.41 第 3 轮后修复的复审（三轮已满后合成的后续任务）：双击公式的第二下按住并拖出视… | TASKS 4078 |
| R30.53 | 已勾 | R30.49 第 3 轮后修复的复审（三轮已满后合成的后续任务）：双击公式被截留、松开又丢失时，边缘滚动的计时器一直空转 | TASKS 4087 |
| R30.42 | 已勾 | 新议题 #271（同上，2026-12-22T05:49Z，feature）之一：Word 原生公式（OMML）打开、编… | TASKS 4094 |
| R30.43 | [!] | （等报告者）接 R30.4：#236 报告者 2026-12-22T07:05Z 回（留言 7940678688）：0.… | TASKS 4102 |
| R30.50 | 已勾 | （R30.54 复审通过）R30.43 收窄为诊断：内核拒绝的包在日志里记下异常的种类与计数，不含文件名与条目名；打开的… | TASKS 4109 |
| R30.54 | 已勾 | R30.50 第 3 轮后修复的复审（三轮已满后合成的后续任务） | TASKS 4118 |
| R30.44 | 已勾 | 组件库 pin c7fe5bf6 → 7dd28c09（其 #79：`Choice::keys`，选项的快捷键画成键帽） | TASKS 4126 |
| R30.55 | 已勾 | 组件库 pin 7dd28c09 → d1f40b8b（`MarkdownDocument` 的 `scrolled` … | TASKS 4132 |
| R30.56 | 已勾 | 新议题 #272（luth1nk，2026-12-22T20:20Z，Windows，0.1.22）：七个 ely-*… | TASKS 4137 |
| R30.57 | 已勾 | #267 之二（报告者 2026-12-22T19:26Z，留言 7964605545；维护者 20:55Z 重开）：E… | TASKS 4145 |
| R30.59 | 已勾 | （R30.62 复审通过）新议题 #273（yaoyao368345，2026-12-23T05:39Z，Linux，0… | TASKS 4155 |
| R30.62 | 已勾 | R30.59 第 3 轮后修复的复审（三轮已满后合成的后续任务） | TASKS 4169 |
| R30.63 | 已勾 | （R30.64 复审通过）新议题 #274（Leightan，2026-12-23T10:17Z，Windows，功能请… | TASKS 4178 |
| R30.64 | 已勾 | R30.63 第 3 轮后修复的复审（三轮已满后合成的后续任务） | TASKS 4193 |
| R30.65 | 已勾 | 测试 `a_volume_is_named_by_its_kind` 把暂时连不上的网络盘当成空字母（原有，R30.63… | TASKS 4201 |
| R30.66 | 已勾 | 组件库 pin d1f40b8b → 9f9e583b（其 T139、#80：滚动区可不留滚动条的位置，ScrollA… | TASKS 4208 |
| R30.67 | 已勾 | 组件库 pin 9f9e583b → 0cc3a837（只改它自己的任务记录，源码相同；其 CI 已绿，运行 51461… | TASKS 4214 |
| R30.68 | 已勾 | ElyDoc 测试 tests::points::a_point_owed_a_minute_no_longer_gi… | TASKS 4219 |
| R30.70 | [!] | 测试 `a_long_document_loads_before_its_layout_ends` 在 7884 上败一… | TASKS 4228 |
| R30.71 | 已勾 | R30.70 第 3 轮的修复：长文档排版测试结束后重读页数再断言 | TASKS 4239 |
| R30.69 | 未做 | 打开长 DOCX 后不久键入再停顿，头一次恢复点把整篇排版一次做完，其间键入要等（424 页约 5 至 10 秒），违反… | TASKS 4245 |
| R30.60 | 已勾 | #273 之二：逐字、逐词错峰的动画（<p:iterate>）与重复播放：两者的总时长内核另有 getAbsolu… | TASKS 4249 |
| R30.61 | 已勾 | #273 之三：放映与预览里的动作路径、强调效果与其余进入、退出效果（对角方块、轮子、翻转等，现以淡入淡出代替或静止） | TASKS 4296 |
| R30.58 | 未做 | ElyMark 可视模式：正在编辑的块滚出去（滚轮 60 像素即可）再滚回来，键入不再进正文，焦点仍在（做 R30.57… | TASKS 4321 |
| R30.45 | 已勾 | Nix 停在 0.1.16（R30.40 查出）：`nix/release.json` 自 0.1.17 改成统一包后没… | TASKS 4323 |
| R30.48 | 已勾 | Linux 内核没开 autogroup（如 WSL）时空闲引擎起不来（R30.45 实测查出）：<slug> eng… | TASKS 4331 |
| R30.51 | 未做 | #236 之二：打开内核判为损坏、实际完好的包（下一节做，不挡 0.1.23）。先等报告者的日志确认属哪一类。判据须更严… | TASKS 4337 |
| R30.52 | 未做 | 左键松开丢失（如窗口失去鼠标捕获）后，旧的手柄、搬动与表格边框还留着（原有问题，advisor 审 R30.49 时指出… | TASKS 4339 |
| R30.46 | 已勾 | #271 之二：ElyDoc 公式框收 LaTeX。advisor 定：用 Rust 把 ratex-parser 的语… | TASKS 4341 |
| R30.47 | 已勾 | #271 之三：ely-doc formula insert｜list｜set。现有 formula.insert… | TASKS 4361 |
| R30.72 | [!] | 发布的 Windows、Linux 两端在台式机上直接跑（R30.90 第 3 轮后的替换） | TASKS 4384 |
| R30.73 | 已勾 | R30.72 第 3 轮的修复：`scripts/release-here.sh`（已移除） 判断是否在跑 | TASKS 4391 |
| R30.74 | [!] | `scripts/apply-lo-patches.sh` 核补丁在 Windows 上要一个多小时（原有；台式机满载时… | TASKS 4399 |
| R30.75 | 已勾 | R30.74 第 3 轮的修复：`scripts/apply-lo-patches.sh` | TASKS 4407 |
| R30.76 | [!] | main 的 CI 未绿：6c56bfa3 的 pr 败在 `tests/perf` 单测（checks 与 ubunt… | TASKS 4421 |
| R30.87 | 已勾 | R30.76 第 3 轮的修复：`scripts/README.md` 写明两个下载脚本的重试 | TASKS 4431 |
| R30.77 | 已勾 | 协作与定时任务改回 Lody：顶部协作行、`docs/standing.md` 的执行者与审查行、AGENTS.md；两… | TASKS 4442 |
| R30.78 | 已勾 | 新议题 #275（Raiden-MeixElysia，2026-12-24T16:37Z，缺陷，表单选 Linux）：所… | TASKS 4451 |
| R30.79 | 已勾 | 组件库 main 在 8756fcc6（pin 为 0cc3a837，其间只改它自己的扫描记录）：换 pin。crate… | TASKS 4458 |
| R30.86 | 已勾 | Dependabot 警报 24（medium，2026-12-23T05:19Z，GHSA-67xj-gfww-g73… | TASKS 4464 |
| R30.88 | 已勾 | 测试 `a_layout_held_after_it_grew_is_noted_too` 在机器忙时败（Mac Int… | TASKS 4469 |
| R30.89 | 已勾 | 发布的 Linux 端在 WSL 上过不了测试门：an_app_takes_the_checked_idle_engi… | TASKS 4482 |
| R30.93 | 已勾 | 发布包里的 LibreOffice 内核带着构建机的账户名（R30.80 建内核时查出） | TASKS 4492 |
| R30.95 | 已勾 | 云机器上的测试环境：没有 /proc/thread-self/schedstat（gVisor）时 ely-ui … | TASKS 4506 |
| R30.97 | 已勾 | 新议题 #276（ywenhao，2026-12-25T04:03Z，缺陷，0.1.22，Fedora 45）：简体中文… | TASKS 4518 |
| R30.99 | 已勾 | R30.97 第 3 轮的修复：同一家族的名字合成一份；点选别的行后不再跟随原行（#276，挡 0.1.23） | TASKS 4531 |
| R30.100 | 已勾 | R30.99 第 3 轮的修复：以英文家族名认字体；搜索后回车选中最相符的一行（#276，挡 0.1.23） | TASKS 4541 |
| R30.101 | 已勾 | R30.100 第 3 轮的修复：下拉框的测试只认这一次回车送出的值（#276，挡 0.1.23） | TASKS 4555 |
| R30.102 | 已勾 | 组件库 pin b9ea75c1，字体框的端到端用例（#276，挡 0.1.23） | TASKS 4565 |
| R30.103 | [!] | Windows 云机器测试与内核查出的两处（挡 0.1.23）：ElyDoc 选替代字体的测试点错行；厂商名变了，内核文… | TASKS 4577 |
| R30.104 | 未做 | （下一节做，不挡 0.1.23）`tests/scripts/records.py` 对以批次命名的审查记录（如 R30… | TASKS 4586 |
| R30.105 | 已勾 | R30.103 第 3 轮的修复：R30.104 的描述只及以批次命名的记录；R30.103 在 Windows 云机器… | TASKS 4589 |
| R30.106 | 已勾 | main 的 CI 又败在取 OCR 数据：raw.githubusercontent.com 答 503（挡 0.1.… | TASKS 4596 |
| R30.107 | [!] | 组件库 main 的 CI 红（b9ea75c1，运行 51754228831），两处，都不影响产品 | TASKS 4605 |
| R30.108 | 已勾 | R30.107 第 3 轮的修复：两处记录；推送组件库并看 CI（挡 R30.102） | TASKS 4618 |
| R30.109 | 已勾 | 组件库 main 在 0201e1c8（pin 为 b9ea75c1）：换 pin（冻结补扫） | TASKS 4626 |
| R30.96 | [!] | 0.1.23 的 Windows、Linux x86_64 改由云机器编译与测试，Mac 的 worker 签名并上传（… | TASKS 4634 |
| R30.98 | 已勾 | R30.96 第 3 轮的修复：人工补齐的端算已成；`publish.yml` 不作 main 的 CI（挡 0.1.2… | TASKS 4645 |
| R30.94 | 未做 | （下一节做，不挡 0.1.23）发布的程序里有构建机用户文件夹的路径：本机装着的 Windows 版有 398 个文件含… | TASKS 4654 |
| R30.92 | 未做 | （下一节做，不挡 0.1.23）Linux 没设“文档”目录（没有 `~/.config/user-dirs.dirs`… | TASKS 4656 |
| R30.82 | 已勾 | Linux arm64 的机器雷电芽衣（16 核，31 GB）：恢复 f0090111 删去的 aarch64 分支（六… | TASKS 4658 |
| R30.110 | [!] | Windows 的装机脚本 `scripts/machine-windows.sh`（用户 2026-12-25 要；只… | TASKS 4684 |
| R30.83 | 已勾 | Mac（登录可用，10 核 24 GB）：核对 huacnlee/cargo 与两棵共享引擎树。所见（2026-12-2… | TASKS 4704 |
| R30.80 | 已勾 | Windows x64 的机器 `wrk-95b18882`（Windows Server 2022，8 线程，16 G… | TASKS 4710 |
| R30.81 | 已勾 | Linux x86_64 的机器（ExoRig，Modal 沙箱，无 Docker、无 root）：整个 ci.sh … | TASKS 4739 |
| R30.111 | 未做 | Windows x64 与 Linux x86_64 的编译、全量测试（含开窗口的）与 GitHub 运行器迁到用户自己… | TASKS 4761 |
| R30.90 | 已勾 | 冻结后修完即发 0.1.23（最新发布 v0.1.22 加 1）：前置照 `docs/standing.md` 的发布条… | TASKS 4795 |
| R30.91 | 未做 | 0.1.23 验收：核对表写进 `docs/acceptance.md`，逐条列冻结清单里议题的关闭或等待状态、整体审查… | TASKS 4921 |
| R30.85 | 未做 | （下一节做，不挡 0.1.23，在建下一节的那次提交里搬过去）其余 GitHub 工作流迁到上述机器（假设 C）；发布的… | TASKS 4926 |

整体审查：
- 更新日志与发布记录：`tasks/reviews/R30-bf-r1.md`、`tasks/reviews/R30-bf-r2.md`、`tasks/reviews/R30-bf-r3.md` 三轮皆打回，改后并入 `tasks/reviews/R30-bu-r1.md` 至 r3，仍打回，换编号后 `tasks/reviews/R30-bv-r1.md` 打回一处，改在 d7c0e3d3，`tasks/reviews/R30-bv-r2.md` PASS。
- 冻结后的修复各自送审：#271 的公式（R30.46 `tasks/reviews/R30-br-r3.md`、R30.47 `tasks/reviews/R30-bi-r2.md`，皆 PASS）、补丁 0258（`tasks/reviews/R30-bk-r2.md` PASS）、#273 的动画（R30.60、R30.61，`tasks/reviews/R30-bo-r3.md`、`tasks/reviews/R30-bq-r2.md` PASS）、公式刚插入时的占位位置（R30.111 下，`tasks/reviews/R30-bs-r3.md` PASS）、更新短片（`tasks/reviews/R30-bt-r2.md` PASS）、Linux arm64 的签名与上传（R30.82，`tasks/reviews/R30-bw-r3.md` PASS）。
- 冻结前已过审、冻结后才补勾的：#276 的字体名。R30.97、R30.99、R30.100 各三轮未过，修复由 R30.101、R30.102 过审（`tasks/reviews/R30-ay-r2.md`、`tasks/reviews/R30-az-r3.md`，2026-12-25T08:26Z、08:56Z 入库）；三条的勾选是 2026-12-27 补的。
- 三份装机脚本末轮未过（`tasks/reviews/R30-bj-r3.md`、`tasks/reviews/R30-bg-r3.md`），它们不进安装包，照 `docs/decisions.md` 2026-12-25 不挡发布，余项搬进下一节。

发布经过：
- 门：都在标签所指的 d7c0e3d3 上，`scripts/release-tests.sh` 退出码 0、0 败。推标签（2026-12-27T00:21Z）之前过的四端：macOS arm64 与 Rosetta 下的 Intel 各 4992 过，Windows（`ely-windows`）5008 过，Linux x86_64（`ely-linux`）5091 过。Linux arm64（雷电芽衣）是推标签之后才跑的（00:39Z 至 01:38Z，经 `scripts/machine-debian.sh`），5090 过；细则要求先过门再推标签，这一端是例外，因为用户在推标签后才要它。Mac 两端首轮各败一条，查过原因后整轮重跑才过（R30.90 条下）。五棵引擎树都有 251 个内核补丁（到 0259），`scripts/share-check.sh` 退出码 0：`ely-linux`（内核 a09dba82）与 Mac 两棵（17764bde、d4242087）于 2026-12-27T07:11Z 重核，`ely-windows`（b149cf81）与雷电芽衣（ce9fcd6d）见 R30.90、R30.82 条下。Windows 的内核是在已删除的 ExoRig 机器上编的，整树搬到 `ely-windows` 后核过散列；`ely-windows` 自己还没有编成过内核。
- Linux arm64 是打标签之后加的（用户 2026-12-26 要），用同一个标签构建；标签里的发布记录因此仍写着不出 arm64，main 上的已改。
- 没有完成的基准：用户 2026-12-26 定不跑，Linux 那轮量过前三项后停掉，数字没有采用；装后首开也没有量，是 lead 对这句话的理解。门沿用 0.1.22 的记录。所以没有证据说 0.1.23 比 0.1.22 快或慢。
- 标签：v0.1.23 是签名的附注标签（142de65c），指 d7c0e3d3；2026-12-27 `git tag -v` 报 Good signature，远端与本机相同。
- 签名与上传：macOS 两端为 `release.yml` 运行 52030781896。arm64 成功；Intel 的测试、打包、签名、公证都过，只在新建发布时得 403，由维护者账号建预发布并补传原包，摘要相同。Linux x86_64、Windows、Linux arm64 为 `publish.yml` 运行 52038065729、52045225364、52058676957，皆 success。
- 核对（2026-12-27）：66 件资产皆 uploaded；26 份清单都以 `crates/ely-platform/src/update/signature.rs` 的 `KEY` 验签通过，版本、平台、下载路径与 GitHub 的摘要相符；`releases/latest` 为 v0.1.23。
- 发布说明（中英）已贴。更新短片 `site/video/update-0.1.23/`，成片 `site/video/out/update-0.1.23.mp4`（本机，未入库）。`nix/release.json` 指 0.1.23。官网自 d21dee28 部署（Cloudflare 版本 653b1d7d），更新日志页列到 0.1.23，下载区有 Linux ARM64。
- 没有做：没有在装好的 0.1.23 上逐个应用手动走一遍；#275 的“打开方式”图标没有在装好的 0.1.23 上看过；arm64 的包没有在另一台 arm64 桌面上装过。

GitHub 核对（2026-12-27T06:00Z，`gh`）：冻结时刻为 2026-12-25T17:00Z（周五 12:00 纽约）。
- 本节期间关闭：#224（报告者自行关闭）、#254、#255、#256、#258、#259、#260、#261、#262、#263、#264、#265、#266、#267、#268、#269、#270、#271、#272、#273、#274、#275、#276；PR #257 合并于 2026-12-20T01:44Z。冻结前开的议题都已关闭，或属下面两类。
- 冻结前开、在等报告者（末条留言的时刻）：#128（2026-11-26T21:35Z）、#187（2026-12-02T16:32Z）、#195（2026-12-12T05:25Z）、#210（2026-12-08T07:30Z）、#227（2026-12-13T11:15Z）、#233（2026-12-14T22:18Z）、#236（2026-12-23T05:19Z，留言 7980574325）；#234 的末条是报告者 2026-12-15T10:26Z 的致谢，没有附内嵌样本。
- 冻结前开、等组件库：#218。它等的组件库 #38 已于 2026-12-27T01:40Z 关闭，换到新的组件库版本后可以收尾。
- 冻结前开的 PR：#182，head 仍为 e38da84d，等作者（末条 2026-12-03T14:09Z）。
- 冻结后新开、不在本节：议题 #277、#285；PR #278 至 #284、#286 至 #301（23 个，皆 OmarGonD）。归下一节的扫描。

CI 与 verify：
- 标签所指 d7c0e3d3：`pr` 运行 52005174329 与 CodeQL 运行 52005173401 皆 success；三端 verify 末行皆为“verify: every check passed”：Ubuntu 2001 过，macOS 1954 过，Windows 1958 过，皆 0 败 6 忽略。
- main 头 d4d45223：`pr` 运行 52066903443 与 CodeQL 运行 52066902439 皆 success；三端 verify（无内核）末行皆为“verify: every check passed”：Ubuntu 2001 过，macOS 1954 过，Windows 1958 过，皆 0 败 6 忽略。
- 带内核的整份 verify：Mac arm64 上 `python3 scripts/verify.py`（d4d45223，内核 17764bde，2026-12-27T06:15:45Z 至 06:37:14Z）退出码 0，3671 过、0 败、10 忽略，末行“verify: every check passed”。
- main 上 6dd69dc2：`pr` 运行 52061219028 与 CodeQL 运行 52061218080 皆 success，三端 verify 的数目与上同。它与标签差 25 个文件：`.github/workflows/publish.yml`、`scripts/` 与 `tests/scripts/` 的发布部分、`site/`、`AGENTS.md`、两份 README、`docs/`、`tasks/`；`apps/`、`crates/`、`patches/`、`packaging/`、`vendor/` 没有改动。
- f030f575 的 `pr`（52045424425）没过，只因 macos-15 任务没分到托管机器而被取消，一步未跑；其后的提交已过。
- 6dd69dc2 之后到 d4d45223，只改 `nix/release.json`、`tasks/TASKS.md` 与本文件；其后的提交只改 `docs/` 与 `tasks/`，CI 以 d4d45223 为证。
- 本机规则检查（`scripts/check.sh`，即 `scripts/verify.py --rules`）在写入本表最后一次改动的工作区上跑，末行“verify: every rule holds”；`tests/scripts/records.py` 退出码 0。

上表的 9 条 [!]：R30.70、R30.72、R30.74、R30.76、R30.96、R30.103、R30.107 三轮未过，依次由已勾的 R30.71、R30.73、R30.75、R30.87、R30.98、R30.105、R30.108 修完；R30.43、R30.110 搬进下一节。

搬进下一节：
- 等报告者的：R30.1、R30.4、R30.5、R30.7、R30.43 与 R30.51（#236）；PR #182（R30.2）；#218（R30.3）；组件库 #44（R30.6）。
- 未做的：R30.27e、R30.27f（不排期）、R30.52、R30.58、R30.69、R30.85、R30.92、R30.94、R30.104、R30.111。
- #273 的放映动画没有做的验证：与 Impress、PowerPoint 逐帧对照（录屏），低配电脑的帧时间（R30.60、R30.61，`docs/decisions.md` 2026-12-26）。
- 各条下记着“下一节立条”的余项：macOS 上引擎分到残留的进程号时起不来；在应用里键入嵌套太深的公式时引擎退出，以及 `table insert --after` 的报错不准；三份装机脚本的末轮余项（R30.110、R30.90）；统一三个项目的 huacnlee/cargo，装机脚本不再把较新的换旧。
- ElyTable 打印测试 `a_windows_print_shows_its_pages_then_prints` 败过一次，原因未定（R30.110）；之后的发布门没有再败。
- 在 `ely-windows` 上从头编成一次内核；定下 0.1.24 的基准在哪台机器上量（这一版的门沿用 0.1.22 的记录，机器已换，arm64 从没量过）；在装好的 0.1.23 上逐个应用走一遍。
- R30.111 搬走的是机器迁移的余项；记在它条下的“公式刚插入时的占位”已随 0.1.23 发出（更新日志“插入公式后页面不再偶发跳到文档末尾”）。

## R31 定时扫描与每周发布（0.1.24）

据 `tasks/TASKS.md` 生成（提交 acbb864e4）。“事”取各条前 60 字，“TASKS <行号>”是该提交的行号。“已勾”是该条为 `[x]`；“[!]”是轮数用尽或受阻，各写明余项。

R31 条目 107 条：已勾 68，[!] 16，未做 23。

| 编号 | 状态 | 事 | 位置 |
| --- | --- | --- | --- |
| R31.1 | 未做 | 接 R30.1：#210 等报告者（末条 2026-12-08，未复现）；每次扫描看回复 | TASKS 4952 |
| R31.2 | 未做 | 接 R30.2：外部 PR #182，head e38da84d，等作者 | TASKS 4953 |
| R31.3 | 未做 | 接 R30.4：等报告者 #128、#187、#195、#233；每次扫描看回复 | TASKS 4954 |
| R31.4 | 未做 | 接 R30.5：#227（功能请求）ElyDoc 显示 Word、WPS 建的文档与 MS Office、WPS 一致，… | TASKS 4956 |
| R31.5 | 已勾 | 接 R30.7：#234 之二，Excel 内嵌的 MP4（OLE 包）在 ElyTable 里放不了，等报告者的样本 | TASKS 4957 |
| R31.6 | 未做 | 接 R30.43：#236 等报告者（请求留言 7980574325）；0.1.22 上原文件仍报错，原文件不能给 | TASKS 4959 |
| R31.7 | 已勾 | 组件库 pin 换到 main 7c9193aa（2026-12-27T07:15Z 扫到；0201e1c8 之后 57… | TASKS 4963 |
| R31.8 | 已勾 | 新议题 #285（tanlei888，2026-12-26T19:29Z）：读文档包的部件时只核长度，不核已读到的 CR… | TASKS 4970 |
| R31.9 | 已勾 | 新议题 #277（siluoke，2026-12-26T04:51Z，填的版本 0.1.8，附表格与截图）：ElyTab… | TASKS 4977 |
| R31.10 | 未做 | 接 R30.51：#236 之二，打开内核判为损坏、实际完好的包；判据与做法照 R30.51，R31.8 之后做 | TASKS 4986 |
| R31.11 | 已勾 | 在 ElyDoc 里键入嵌套太深的公式（`formula.insert`），引擎以 SIGABRT 退出（R30.47 … | TASKS 4988 |
| R31.12 | 已勾 | 接 R30.69：打开长 DOCX 后不久键入再停顿，头一次恢复点把整篇排版一次做完，其间键入要等约 5 至 10 秒；… | TASKS 4995 |
| R31.13 | 未做 | 在 `ely-windows` 上从头编成一次内核，不等发布日：现用的 b149cf81 是搬来的，那台上唯一一次尝试没… | TASKS 5001 |
| R31.14 | 未做 | 接 R30.111 与 R30.85：两台机器的 GitHub 运行器与工作流迁移。Windows 的未登记，差无管理员… | TASKS 5004 |
| R31.15 | 未做 | 接 R30.110 与 R30.90 的装机脚本余项：三份脚本末轮打回的修复换新编号送审；统一三个项目的 huacnle… | TASKS 5025 |
| R31.16 | 未做 | 基准：0.1.23 沿用 0.1.22 的记录，机器已全换，arm64 从没量过，`ely-linux` 是软件渲染。定… | TASKS 5026 |
| R31.17 | 未做 | 在装好的 0.1.23 上逐个应用走一遍；看 #275 的“打开方式”图标；arm64 包在另一台 arm64 桌面上装… | TASKS 5027 |
| R31.18 | 已勾 | 雷电芽衣的包经服务器送到 Mac 的做法写成发布步骤（0.1.23 已走通，密钥长期保留，用户 2026-12-27 定… | TASKS 5028 |
| R31.19 | 已勾 | 接 R30.58：ElyMark 可视模式，正在编辑的块滚出去再滚回来，键入不再进正文 | TASKS 5030 |
| R31.20 | [!] | 接 R30.52：左键松开丢失后，旧的手柄、搬动与表格边框还留着 | TASKS 5034 |
| R31.21 | 已勾 | 接 R30.92：Linux 没设“文档”目录时，新文档不能保存、导出 | TASKS 5135 |
| R31.22 | 已勾 | 接 R30.94：发布的程序里有构建机用户文件夹的路径；换了机器，先重数 | TASKS 5139 |
| R31.23 | 未做 | 接 R30.104：`tests/scripts/records.py` 查不出以批次命名的记录里“已勾选而末轮未过”的… | TASKS 5157 |
| R31.24 | 已勾 | macOS 上引擎分到登记表里残留的进程号时起不来，应换一个进程重起一次（crates/ely-lok/src/ffi… | TASKS 5159 |
| R31.25 | 已勾 | 不稳的测试：ElyTable `a_windows_print_shows_its_pages_then_prints`… | TASKS 5166 |
| R31.26 | 未做 | #273 放映动画的两项验证：与 Impress、PowerPoint 逐帧对照，低配电脑的帧时间 | TASKS 5184 |
| R31.27 | 未做 | 接 R30.27e、R30.27f：ElyDoc 的合并形状与拖动时的半透明副本，都要内核补丁；不排期 | TASKS 5185 |
| R31.28 | 已勾 | 合 23 个 PR 之前：一张表列出各 PR 加的快捷键、菜单项与命令，查互相之间和与现有绑定的冲突；重复的功能（格式标… | TASKS 5280 |
| R31.29 | 已勾 | 外部 PR #299（OmarGonD，2026-12-27T01:44Z，head cf839760，+391 −41… | TASKS 5297 |
| R31.30 | 已勾 | 外部 PR #295（OmarGonD，2026-12-26T21:50Z，head 328c8624，+473 −34… | TASKS 5301 |
| R31.31 | 已勾 | 外部 PR #297（OmarGonD，2026-12-26T22:32Z，head 396f0c7e，+1208 −4… | TASKS 5305 |
| R31.32 | 已勾 | 外部 PR #278（OmarGonD，2026-12-26T14:34Z，head 2b3419ac，+1957 −9… | TASKS 5327 |
| R31.33 | 已勾 | 外部 PR #289（OmarGonD，2026-12-26T20:19Z，head 8547fc86，+1074 −2… | TASKS 5348 |
| R31.34 | [!] | 外部 PR #294（OmarGonD，2026-12-26T21:47Z，head ebdd1547，+1419 −3… | TASKS 5363 |
| R31.35 | [!] | 外部 PR #293（OmarGonD，2026-12-26T21:47Z，head bc5d382d，+1298 −1… | TASKS 5377 |
| R31.36 | [!] | 外部 PR #281（OmarGonD，2026-12-26T15:46Z，head 616942c3，+406 −37… | TASKS 5404 |
| R31.37 | 已勾 | 外部 PR #288（OmarGonD，2026-12-26T20:11Z，head e1f76201，+298 −1）… | TASKS 5432 |
| R31.38 | 已勾 | 外部 PR #296（OmarGonD，2026-12-26T22:05Z，head e5531799，+118 −18… | TASKS 5444 |
| R31.39 | 已勾 | 外部 PR #283（OmarGonD，2026-12-26T17:32Z，head 81eeef38，+177 −6）… | TASKS 5456 |
| R31.40 | 已勾 | 外部 PR #286（OmarGonD，2026-12-26T19:41Z，head 06f7af98，+392 −4）… | TASKS 5470 |
| R31.41 | 已勾 | 外部 PR #280（OmarGonD，2026-12-26T15:29Z，head 17437177，+400 −3）… | TASKS 5478 |
| R31.42 | [!] | 外部 PR #292（OmarGonD，2026-12-26T21:43Z，head 4b8b72b3，+287 −1）… | TASKS 5490 |
| R31.43 | 已勾 | 外部 PR #284（OmarGonD，2026-12-26T18:34Z，head 9395e24f，+319 −17… | TASKS 5502 |
| R31.44 | 已勾 | 外部 PR #298（OmarGonD，2026-12-27T01:36Z，head 401dc552，+307 −19… | TASKS 5514 |
| R31.45 | [!] | 外部 PR #300（OmarGonD，2026-12-27T01:54Z，head 610c617a，+277 −4）… | TASKS 5527 |
| R31.46 | 已勾 | 外部 PR #301（OmarGonD，2026-12-27T02:22Z，head 67d7960c，+345 −5）… | TASKS 5543 |
| R31.47 | 已勾 | 外部 PR #279（OmarGonD，2026-12-26T14:56Z，head 41dc6148，+485 −14… | TASKS 5562 |
| R31.48 | 已勾 | 外部 PR #291（OmarGonD，2026-12-26T21:33Z，head 2ae3af7c，+295 −10… | TASKS 5579 |
| R31.49 | [!] | 外部 PR #290（OmarGonD，2026-12-26T20:26Z，head 4bcad51a，+334 −0）… | TASKS 5593 |
| R31.50 | 已勾 | 外部 PR #282（OmarGonD，2026-12-26T17:22Z，head 00698262，+437 −8）… | TASKS 5615 |
| R31.51 | 已勾 | 外部 PR #287（OmarGonD，2026-12-26T20:00Z，head ef91b528，+563 −22… | TASKS 5627 |
| R31.52 | 已勾 | RUSTSEC-2026-0724（2026-12-26 公布，Ely-GPUI-Components 会话 2026-… | TASKS 5196 |
| R31.53 | 已勾 | 审阅的“原稿”在前时，查找框搜的是后面的可编辑文档：数到的是它的匹配，跳转也只移动它，屏幕上看不出变化。先前就有，R31… | TASKS 5204 |
| R31.54 | 已勾 | 逐步求值改按参数类别判定（接 R31.34，用户经 #294 的功能，未发布）：比较数值的判法三轮各漏一种形态（advi… | TASKS 5211 |
| R31.55 | [!] | 迷你图随行列移动（接 R31.35；上游内核的毛病）：插入行后迷你图对象记的仍是旧行号，删除行时连存储也不动；导出、撤销… | TASKS 5222 |
| R31.56 | [!] | 跳转不用格式刷改文档（接 R31.36；平常跳转的毛病先前就有）：跳转靠一次点击落光标，格式刷开着时点大纲、批注或修订条… | TASKS 5239 |
| R31.57 | 已勾 | 拖动单元格后撤销，迷你图读回原处；受保护的工作表上插入被拒，合并还在（接 R31.55，末轮 tasks/review… | TASKS 5255 |
| R31.58 | 已勾 | 图片拖到正在键入的单元格上，键入的内容留下（接 R31.56，末轮 tasks/reviews/R31-e-r3.md… | TASKS 5270 |
| R31.59 | 已勾 | 接 R31.52：`vendor/zbus` 收到未知消息类型（5 以上）时 `PrimaryHeader::read`… | TASKS 5644 |
| R31.60 | 已勾 | ElyShow 只选中文本框、不在编辑时，点项目符号没有反应（编号正常）；查 R31.45 的回归时发现，以前就这样 | TASKS 5647 |
| R31.61 | 已勾 | F9 与旧式子表里的公式（接 R31.42，末轮 `tasks/reviews/R31-h-r3.md`） | TASKS 5653 |
| R31.62 | [!] | 命令失败时只收回自己做的，已有的字距与跨段大小写（接 R31.45，末轮 tasks/reviews/R31-h-r3… | TASKS 5657 |
| R31.63 | 已勾 | ElyShow 插入一个文本框后按 Esc（或正在键入时），再点“插入文本框”没有反应；写 R31.60 的测试时查出，… | TASKS 5682 |
| R31.64 | 已勾 | ElyTable 编辑单元格时“清除格式”后，粗体等按钮仍亮着；写 R31.62 的测试时查出，以前就这样 | TASKS 5688 |
| R31.65 | 已勾 | 接 R31.62（advisor 2026-12-28）：命令做没做成的判法还有两处靠替身 | TASKS 5695 |
| R31.66 | 已勾 | 接 R31.62（末轮 `tasks/reviews/R31-i-r3.md`）：撤销关不掉，命令做没做成不再靠“历史为… | TASKS 5704 |
| R31.67 | 已勾 | #303（ltznhy-dev，2026-12-28T15:57Z，macOS，无版本、无日志、无样本）：ElyTabl… | TASKS 5713 |
| R31.68 | [!] | 待用户定 #304（shadapang，2026-12-29T04:55Z，功能请求）：ElyMark 标题栏加“整篇复… | TASKS 5722 |
| R31.69 | [!] | 流程文字随 2026-12-29 的接管改（自 R31.66 拆出，三轮用尽）：docs/standing.md、… | TASKS 5727 |
| R31.70 | 已勾 | 0.1.24 的发布前置里还缺的三项：`scripts/upload.sh` 改成先建草稿、窗口内再公开；两个 macO… | TASKS 5825 |
| R31.71 | [!] | 接 R31.69：改掉上面四处。周五 2027-01-01 12:00 冻结之前做完 | TASKS 5812 |
| R31.72 | 已勾 | ely-windows 全量测试（9633e1764，2026-12-29T11:06Z 至 11:45Z，scr… | TASKS 5738 |
| R31.73 | 已勾 | Linux 编不过补丁 0287（2026-12-29T14:04Z，Omarchy arm64 主机，AlmaLinu… | TASKS 5748 |
| R31.74 | 已勾 | ElyDoc 测试 an_object_not_laid_out_hides_the_bar_and_leads_th… | TASKS 5752 |
| R31.75 | 已勾 | Mac 的 Intel 共享引擎树没了：`~/ely-share-x86_64` 与 `~/ely-ci-x86_64`… | TASKS 5757 |
| R31.76 | [!] | 接 R31.71：改掉末轮剩下的六处，推 v0.1.24 的标签之前过审。01-01 的冻结按时做，截止与基线不改，清单… | TASKS 5762 |
| R31.77 | 已勾 | Mac 忙时必败的两条测试，机器空了才过：a_long_paragraph_of_styles_answers_its… | TASKS 5786 |
| R31.78 | 已勾 | `main` 的 CI 在“许可、公告与来源”一步败：RUSTSEC-2026-0741，`zvariant` 5.15… | TASKS 5798 |
| R31.79 | 已勾 | RUSTSEC-2026-0740（2026-12-29 公布，与上条同一 GHSA）：`zbus` 5.19.2 之前… | TASKS 5804 |
| R31.80 | 已勾 | 接 R31.49：试进页眉、页脚被拒时，几处同时选中的选区只剩最后一处 | TASKS 5608 |
| R31.81 | 已勾 | 接 R31.20：拖文件进窗口时，丢了松开的旧边框、手柄与搬动也要清掉 | TASKS 5042 |
| R31.82 | 已勾 | X11：文件数据在落下之后才到，下一次在正文单击会把那份文件插进去（R31.81 第 2 轮审查查出，0.1.23 就有… | TASKS 5050 |
| R31.83 | 已勾 | ElyDoc：把图片拖到已有的图片上落下，插入失败，只在日志里见到 `image.insert failed`（R31.… | TASKS 5061 |
| R31.84 | 已勾 | ElyDoc（DOC-16）：目录先到、内核还没报光标时就跳转，返回里没有起点；已有旧历史时，返回可能跳到别的标签（R3… | TASKS 5069 |
| R31.85 | 已勾 | 拖入的文件数据已给到，目标窗口随即关闭且没有离开或落下的消息：旧文件可能留着，下一次在别的窗口单击时插进去（R31.82… | TASKS 5073 |
| R31.86 | [!] | 新议题 #305（austin-koo，2026-12-29T10:07Z，ElyDoc 0.1.21，Linux/X1… | TASKS 5079 |
| R31.87 | 已勾 | 新议题 #306（Churk-Ben，2026-12-30T02:27Z，ElyPDF 0.1.22，Fedora 44… | TASKS 5099 |
| R31.88 | 未做 | 新议题 #308（Trsitamskull，2026-12-30T05:46Z，功能请求）：ElyDoc 右键图片另存为… | TASKS 5133 |
| R31.89 | 已勾 | 接 R31.86：几个窗口轮流慢慢恢复时，也要到得了放弃条件 | TASKS 5093 |
| R31.90 | 未做 | 冻结后修完即发 0.1.24（最新发布 v0.1.23 加 1）：前置照 `docs/standing.md` 的发布条… | TASKS 5936 |
| R31.91 | 未做 | 0.1.24 验收：核对表写进 `docs/acceptance.md`，逐条列冻结清单里议题的关闭或等待状态、整体审查… | TASKS 5941 |
| R31.92 | 已勾 | 接 R31.83：补丁 0293 在 Windows 上让引擎崩溃（挡 0.1.24，没有发布过） | TASKS 5114 |
| R31.93 | 已勾 | Dependabot 警报 26 至 29（high，2026-12-30T23:17Z）：`ws` 低于 8.23.2… | TASKS 5130 |
| R31.94 | 未做 | 接 R29.16：macOS 上媒体暂停后偶尔仍在放。main b0bb4bf3 的 pr（52897618370）只败… | TASKS 5180 |
| R31.95 | 已勾 | 接 R31.22：整包检查把别人的文件夹认成我们的，挡住 Windows 的 ElyTree 包（挡 0.1.24） | TASKS 5154 |
| R31.96 | 未做 | 新议题 #309（Marcus112-CS，2026-12-30T07:53Z，功能请求）：ElyTable 查找加范围… | TASKS 5834 |
| R31.97 | 未做 | 新议题 #310（Phantomcyber-ai，2026-12-30T12:01Z；#311 是十一秒后重发的同一份）… | TASKS 5836 |
| R31.98 | 未做 | 新议题 #312（zrmin，2026-12-30T14:47Z，功能请求）：ElyPDF 加护眼底色 | TASKS 5854 |
| R31.99 | 已勾 | tests/perf/test_child.py 的 test_a_ready_line_in_bytes_is_… | TASKS 5856 |
| R31.100 | [!] | 打开标了“建议只读”或设了修改密码的 xlsx，引擎永久卡住，同一引擎里别的文档也跟着停（查 R31.97 时发现，挡 … | TASKS 5860 |
| R31.101 | 已勾 | 接 R31.100：协议版本升到 19，补上实走保存的测试（挡 0.1.24） | TASKS 5870 |
| R31.102 | 已勾 | Mac 上按下 Escape 后马上来的命令，会抢在 Escape 前面执行；ElyDoc 里按 Escape 放开图片… | TASKS 5880 |
| R31.103 | 已勾 | 按 `Ctrl+Shift+M`（编辑模式）或 `Ctrl+Alt+E`（扩展管理器）引擎即崩溃（做 R31.102 时… | TASKS 5893 |
| R31.104 | 已勾 | ElyDoc 两条测试在机器忙时会败（0296 整套查出，2026-12-31） | TASKS 5904 |
| R31.105 | 已勾 | Windows 上没有人在等，Writer 的恢复点也会停下让路，要拖满 60 秒才写成（R31.12 的补丁 0294… | TASKS 5913 |
| R31.106 | 未做 | ely-pdf-worker 的 a_dense_page_lists_its_blocks_in_one_pas… | TASKS 5925 |
| R31.107 | 未做 | RUSTSEC-2026-0752（推送前的 scripts/deny.sh 查出，2026-12-31）：zbu… | TASKS 5931 |

### 草稿：发布前已有的证据（2027-01-01T00:00，纽约时间）

还没冻结，也没锁候选；下面没有写明结果的都是还没做，发布时整节重新生成。

本节议题与 PR 现状（`gh` 查）：

- 已合并：OmarGonD 的 #278 至 #284、#286 至 #301，共 23 个。
- 已关：#218、#233、#234、#277、#285、#302、#305、#306、#307、#311。
- 仍开：#128、#187、#195、#210、#227、#236 等报告者；#182 等作者；#303、#304、#308、#309、#310、#312。
- 2026-12-31 新开、还没扫描归条：#313、#314、#315、#316，由 2027-01-01 02:30 的每日扫描处理。

整套测试（`scripts/release-tests.sh`，提交 b08a016e9，内核补丁到 0297，各机 `scripts/share-check.sh` 过）：

| 端 | 内核 | 结果 |
| --- | --- | --- |
| Linux arm64（`ely-arm`） | 23781ede | 2027-01-01T01:14Z 退出 0，5274 过、0 败、13 忽略 |
| Linux x86_64（`ely-linux`） | 1dd09d7f | 01:28Z 退出 0，5274 过、0 败、13 忽略 |
| macOS arm64 | 到 0297 | 01:27Z 退出 0，5213 过、0 败、10 忽略 |
| macOS Intel | 到 0297 | 02:20Z 退出 0，5213 过、0 败、10 忽略 |
| Windows x64（`ely-windows`） | af0f8c81 | 04:23Z 第一遍止于 `ely-pdf-worker` 一条限时测试（R31.106，已改），第二遍全部包 3906 过、0 败、10 忽略；`vendor` 04:36Z 在 60bb4665b 上补跑过 |

main 远端头 9726e486f 的 `pr` 52914561654：checks 与三端 verify 都是 success（曾败过，重跑后过）。b08a016e9 之后还有 R31.106（只改测试）与 R31.107（`zbus` 5.19.3），上表的结果不含它们；候选提交上五端还要各跑完整一遍。

还没有的：冻结清单与逐条核对、候选 SHA 的 `pr` 与 verify、终审结论、五端安装包与签名的核对、基准。
