# Ely Office

单一事实来源。技术栈或产品方向变更时，同步改本文件。决策记录在 `docs/decisions.md`。需求以 `PRD.md` 为准。进度以 `tasks/TASKS.md` 为准。

## 产品

八个桌面应用：ElyDoc、ElyTable、ElyShow、ElyPDF、ElyMail、ElyTree、ElyMark、ElyAgent。离线优先，文件在用户目录。

## 技术栈

| 层 | 选型 |
| --- | --- |
| 界面 | Rust + GPUI + Ely-GPUI-Components |
| Doc / Table / Show | LibreOfficeKit，独立工作进程 |
| Show 媒体 | 各平台原生：macOS AVFoundation，Windows Media Foundation，Linux GStreamer（LOK 不放媒体） |
| PDF | MuPDF（C 接口），Tesseract OCR，独立工作进程 |
| Mail | mail-send、mail-parser、mail-builder；IMAP（imap-proto 解析）与 POP3 由引擎自写（`crates/ely-mail-engine`，应用进程内的后台任务，无 worker）+ SQLite（FTS5）；正文解析、净化后由 GPUI 绘制；写信用 `documents::MarkdownDocument` |
| Tree | Git CLI，参数数组启动 |
| Mark | 组件库 `documents::MarkdownDocument`（原文即文本）与其 Markdown 树（pulldown-cmark）；RaTeX 公式，mermaid-rs-renderer 图；PDF 经 `ely-pdf-worker` 由 MuPDF 排版 |
| Agent | Kigi CLI 的 Rust 代码直接嵌入（不用 ACP），沿用其提供商登录与模型配置 |

## 目录

```text
apps/        八个应用，各自一个二进制
crates/      ely-ui  ely-platform  ely-ipc（应用与 worker 之间的帧与停止）  ely-files  ely-lok  ely-office（文档应用共用的外壳）  ely-pdf-engine  ely-pdf-worker（只它编 MuPDF）  ely-mail-engine  ely-mail-fake（测试用的邮件服务器）  ely-start（启动动画的规格与 Windows 启动器）  ely-login（Windows 登录后起空闲引擎）
reference/   上游源码，只读，不属于本项目，不审查
engines/     下载的二进制与引擎构建产物，不入库，不审查
patches/     对上游的补丁，随源码发行（libreoffice、mupdf）
vendor/      crates.io 上游 crate 的副本加本项目的修复，经 `[patch.crates-io]` 换入；首个提交原样，其后修复；gpui 不在此
packaging/   三端打包脚本；apps.tsv 是八个应用的名字、批次与许可，types.tsv 是文件类型
assets/      icons/ 是图标母版与渲染出的各端格式
dist/        打包产物，不入库
docs/        决定（decisions.md）、发布记录（releases/，门要的未复审数与间隔原因）、其细则（standing.md）、缺口（gaps.md）、兼容、无障碍、帮助、许可、性能记录、test-map.md（由 scripts/test-map.py 生成）
scripts/     构建、检查、发布的脚本，逐个的说明在 scripts/README.md
tests/       scripts 与 engines 下是脚本测试（说明在 tests/scripts/README.md）；engines 缺二进制时报 SKIP；fixtures 是共用样本（说明在 tests/fixtures/README.md）
examples/    独立的脚本示例，各带依赖与测试，CI 不跑
tasks/       TASKS.md 进度真相
site/        官网（Vite、pnpm、TypeScript，无框架）；site/video 是发布视频
```

## 组件映射

依赖 `ely-gpui-component`（pin f95ba282，gpui 为 Zed 官方的 `gpui` =0.3.0，五个 crate 取自 ely-gpui-pre，Rust 1.100.1）。名字取自与本仓库并列的组件库检出 `../Ely-GPUI-Components`（不在 `reference/`；总包 `src/lib.rs` 列出各模块在哪个 crate，gpui 用法规则见其 `AGENTS.md`）；`tests/scripts/agents_md.py` 核对下表每个名字都是组件库公开项，没有那个检出即失败。

| 需要 | 用 |
| --- | --- |
| 窗口外壳 | `shell::{TitleBar, TabBar, StatusBar, Toolbar, ToolbarGroup, WindowSwitcher, ZoomControl}` `layout::{AppShell, SplitPane, Sidebar, Dock}` |
| 命令与菜单 | `menus::{MenuBar, ContextMenu, DropdownMenu}` `navigation::{CommandPalette, QuickOpen}` |
| 导航 | `navigation::{EditorTabs, Tabs, Breadcrumb, TableOfContents}` `lists::{Tree, Outline, FileTree, SelectableList}` |
| 属性与表单 | `data_display::{PropertyGrid, DescriptionList}` `forms::{Select, FontPicker, ColorPicker, NumberInput, ScrubInput, Switch, SearchInput, TextInput}` `buttons::{Button, IconButton, ToggleButton, SegmentedControl}` |
| 对话框 | `overlays::{Dialog, ConfirmDialog, AlertDialog, PromptDialog, Popover}` |
| 反馈 | `feedback::{Toaster, ToastViewport, SaveState, SavingIndicator, SyncStatus, Alert, Banner, EmptyState, ErrorView}` `shell::{OfflineIndicator, CrashReporter, UpdateDialog}` |
| 设置 | `settings::{SettingsLayout, SettingsSection, SettingsRow, ThemeSelector, KeyboardShortcutsList, StorageSettings, PrivacySettings}` |
| Doc | `documents::{TemplatePicker, WordCount, PageThumbnailList}` `editor::{FindWidget}` `collab::{CommentSidebar, Thread, Comment, Peer}` `lists::{List, ListItem}` |
| Table | `tables::{PivotTable, FilterBuilder, SortBuilder}` `misc::{CsvImporter, ExportDialog}` `editor::{CompletionMenu, SignatureHelp, FindWidget}` `forms::{CheckboxGroup, ColorPalette}` |
| Mail | `mail::{MailboxList, MailList, MailThreadView, MailReader, MailComposer, SignatureEditor, ScheduleSend}`；正文以 `documents::{MarkdownRenderer, RightPress}` 的 `selectable` 选中复制，右键菜单由 ElyMail 建 |
| Tree | `git::{ChangesList, CommitInput, CommitList, lanes, DiffViewer, ConflictResolver, BlameView, BranchList, TagList, StashList, FileHistory}` |
| Mark | `documents::{MarkdownDocument, MarkdownRenderer, ZenMode, MarkdownReader, MarkdownBlock, alert, is_toc, BlockCommand, InlineFormat, TableEdit, EditRefusal, TableRefusal, DocumentTarget, TargetBlock}` `editor::{CodeEditor, FindWidget}`；导出与复制调用可视同一组读法；段落、格式与表格菜单经文档的 `block`、`format`、`edit_table`；右键菜单听 `DocumentEvent::Pointed` |
| Agent | `agent::{ToolCallCard, PermissionPrompt, ToolApprovalDialog, AgentStepList, FileChangeCard, MultiFileDiffReview, ArtifactPanel, CostBreakdown}` `chat::{MessageList, PromptInput, StreamingMarkdown, ConversationList}` |
| 动效 | `motion::{duration, Flip, Reorder, Transition, Stagger, ProgressBar, Spinner, Skeleton}` |
| 主题 | `theme::{Theme, Mode}`；Omarchy 色板由 `ely-ui` 映射成组件库的调色板 |

## 缺口

组件库没有的，在本项目内建；每条为什么缺、怎么做的在 `docs/gaps.md`。

| 缺口 | 位置 |
| --- | --- |
| LOK 图块画布与输入桥 | `crates/ely-lok` |
| 富剪贴板（gpui 无 HTML） | `ely_platform::clipboard`（arboard） |
| LOK 的无障碍只报当前段落 | `LokView` 的 `view/reading.rs`（补丁 0105）；ElyPDF 的 `reading.rs` |
| 选中对象的框、手柄与拖动 | `LokView` 的 `handles.rs`、`carry.rs` |
| 虚拟化 PDF 页面栈 | `crates/ely-pdf-engine`、`crates/ely-pdf-worker`、`apps/ely-pdf` |
| `lists::Outline` 无无障碍角色 | 上游待办 |
| `documents::ZenMode` 与正文宽度设置冲突 | ElyMark 原生重做 |
| 表格公式栏与名称框 | `apps/ely-table` |
| Doc 工具栏 | ElyDoc 的 `props/bar.rs` |
| CSV 导入的编码、分隔符、引号、列类型 | `apps/ely-table` 的 `text.rs` |
| 导出格式与说明 | 各 app，用 `overlays::Dialog` 组合 |
| Windows 打印预览的设置 | `ely_office` 的 `preview/` |
| 幻灯片缩略图条 | `apps/ely-show` 的 `slides.rs` |
| PDF 页面缩略图 | `apps/ely-pdf` 的 `side.rs` |
| 演示的参考线 | 补丁 0027，`apps/ely-show` 的 `guides.rs` |
| 倒计时警示色（主题深色警告色衬不住白字） | `apps/ely-show` 的 `timer/draw.rs` |
| 行内公式（gpui 文本里不能嵌图片） | 组件库 `render/math_text.rs` |
| Omarchy 色板的对照规则 | `ely-ui` 的 `omarchy/palette.rs` |
| 无障碍语义、禁用状态与内部文案 | 上游待办，见 `docs/accessibility.md` |
| PPTX 的章节 | `ely_office::files::sections` |
| 内置样式名的各语言名字 | ElyDoc 的 `props/builtin.rs` |

## gpui 规则

取自组件库的 `AGENTS.md`、`src/lib.rs` 与 `examples/docs/hello.rs`，应用必须遵守。

- 首帧用 `Theme::set_mode_now`。之后 `Theme::set_mode` 渐变。
- 根元素包进 `FocusScope`，调 `.root()`，聚焦它的句柄。
- 渲染之外改了状态，调 `cx.notify()`。绘制中改的，再调 `window.request_animation_frame()`。不用 `request_animation_frame` 轮询布局。
- 颜色、控件尺寸、圆角、阴影取自 `cx.theme()`。间距用 gpui 的 rem 阶梯。边框用 `border_1`。
- 盖在页面上的东西走 `primitives::raise`。对话框走 `overlays::Dialog`。每个窗口一个 `Toaster`，一个 `ToastViewport`。
- 可按压的元素都是 Tab 停靠点：`tab_index(0)` 加 `focus_ring`。`hover()` 需要元素 id。
- 动效时长取 `motion::duration()`，它遵守减少动效。重复动画在减少动效下静止。动画只包住移动的部分：动画 id 传给子孙，换 id 会重建它们的焦点与拖动状态。
- 文本框是 `forms::TextInput` 实体。文案走 `i18n::I18n`，缺键即失败。
- 可复用组件内的 id 带上属主的 id。`uniform_list` 的行设 `w_full`。盖在内容上的层按需用 `block_mouse_except_scroll`。

## 命令

日常用的在下面；全部脚本（取上游、建引擎、打包、发布）在 `scripts/README.md`，测试脚本在 `tests/scripts/README.md`。加了、改了脚本，改那里。

```text
scripts/doctor.sh              本系统构建所需的工具与系统包
scripts/check.sh [根]          规则检查：文件行数、本文件字节数、注释、测试的等待、横幅、行尾；先在 site/ 跑 pnpm install
scripts/deny.sh                cargo-deny：安全公告、yanked、许可、来源、重复版本
scripts/panics.py              非测试代码的 expect、unwrap、panic! 与 scripts/panics.tsv 相符
scripts/test-map.py            写 docs/test-map.md（勾任务的提交前跑）
scripts/release-tests.sh       发布的门：建好两个 worker，严格模式跑全部测试
CARGO_CHECK_SHARED_DEPS=0 cargo check --workspace   clippy 同
cargo test --workspace         `-p` 的 ely-files、ely-mail、ely-agent 与组件库的包重名，写 `ely-mail@0.1`
cargo build -p ely-lok --bins  LOK 单测前先建 worker；单测不会自动重建它
cargo build -p ely-pdf-worker  ElyPDF 与 ElyMark 的 worker
ELY_LOK_WORKER、ELY_PDF_WORKER  带内核的单测须设：huacnlee/cargo 的测试程序不在 ./target 下
ELY_REQUIRE_ENGINES=1 cargo test  缺引擎的测试即失败（不设时打 SKIP 后通过）
ELY_GIT=路径 cargo test -p ely-tree  用该 Git；不设即用 engines/git 的，都没有即失败
cargo run -p ely-doc           启动一个应用；ELY_LOG 设日志级别；ELY_SMOKE=1 画一帧即退出
rm -rf target/debug/incremental   标准 Cargo 下每次构建或测试后都删
```

## 常设决定

每条只写规定；全文（实现、范围、任务编号）在 `docs/standing.md`，按日期的完整记录在 `docs/decisions.md`。新的决定追加到 decisions；改变下列常规的，同时改本节与 standing.md。

- 上游：LibreOffice 26.2.6、MuPDF 1.28.5、Git 2.56.0 加 git-lfs 3.8.0，以 `scripts/fetch-references.sh` 为准；组件库跟随其 main，修复在组件库仓库里做并推上去，再改 pin。gpui：`gpui`、`gpui_renderer_d3d11`、`gpui_platform_linux`、`gpui_platform_macos`、`gpui_platform_windows` 经 `[patch.crates-io]` 取自 `ELY-Open-Source/ely-gpui-pre` 的 gpui-0.3.0 分支的同一个 rev，ELYTerminal、ElyOffice、Ely-GPUI-Components 三个项目共用；gpui 的修复只在 ely-gpui-pre 里做并推上去，再改这里的 rev，不放进 `vendor/`；上游升级时在 ely-gpui-pre 开新版本分支，三个项目一起换。
- 仓库与发布：GitHub 组织 ELY-Open-Source。推 `v*` 标签后，五端（macOS arm64、Intel，Windows x64，Linux x86_64、arm64；Linux arm64 自 0.1.23 起出，用户 2026-12-26 定；Windows 不出 arm64）以 `scripts/ci.sh` 构建：macOS 由 `release.yml` 在 Mac 上建、签、传；Windows、Linux 在自有服务器与 Omarchy arm64 主机上只建与测，不放密钥，由 `publish.yml` 在 Mac 上核散列、签名并上传（用户 2026-12-25 定）；cargo 不是 huacnlee/cargo 即不建；`ci.sh` 先过门（更新日志只许新功能与修复、发布记录、基准记录、`release-tests.sh`），不过即不出包；该提交的 `pr.yml` 须已过：macOS 由 `ci.sh` 构建前核，Windows、Linux 由 lead 起之前查、`upload.sh` 上传前再核；各端都上传并核对后才设为最新。新的 LibreOffice 补丁须先在各机的共享引擎（`ELY_SHARE`）上重建。
- 构建一律用 [huacnlee/cargo](https://huacnlee.github.io/cargo/)；带内核的单测须设 `ELY_LOK_WORKER`、`ELY_PDF_WORKER`，`cargo check` 与 clippy 须设 `CARGO_CHECK_SHARED_DEPS=0`；PR 的机器（GitHub 托管）是标准 Cargo，main 推送的自有机是 huacnlee/cargo，脚本两者都得过。
- Git：main 的历史不改写；提交签名。
- 许可：自有代码 MIT；随包引擎照各自的许可，Linux 包的许可字段取 `packaging/apps.tsv`。
- macOS 发布以 Developer ID 签名并公证，缺即失败，不出未公证的包。
- 首批发布 ElyDoc、ElyTable、ElyShow、ElyPDF、ElyMail、ElyTree、ElyMark；ElyAgent 第二批，加进同一个包；用户 2026-11-19 定先不做，C15 暂缓到用户重开。
- 安装包：每个平台一个 ElyOffice 安装包（macOS 为 `.pkg`），不出单个应用的包；Windows、macOS 可选装哪几个，Linux 全装；Doc、Table、Show 共用一份内核，内核、常驻引擎与登录项是隐藏组件，选了任一文档应用即装。
- 常驻引擎：登录后每个已装的文档应用常驻一个已过自检的空闲引擎，三端都做，不给开关；按物理内存少留或不留；空闲不占 CPU（Windows 上系统库的定时上报除外）；不在时应用自己起。
- 横幅：只留 ElyDoc 的字体缺失；其余信息去状态栏、出后果时的对话框、错误页或 toast。
- 数据只在 `ely_platform::data_dir` 给出的目录；用户文档永不碰；卸载先问；数据文件夹可在设置“存储”里换。
- 文件类型与 URL 方案只写在 `packaging/types.tsv`，只进“打开方式”，从不设为默认。任何脚本都不挂载 LibreOffice 镜像。
- 语言：英文、简体中文、西班牙语、法语、德语、日语、韩语、越南语，每个应用各语言都全，缺键即失败，不以英文补；英文、中文以外的六种标“预览”。内核界面固定英文，其固定文字由 Ely 按界面语言重写。ElyTable 公式为 Excel A1、数字按 en-US；拼写词典只随英文。
- 外观：Doc、Table、Show、PDF 的页面照文件原色（ElyDoc 可选阅读底色，只在屏幕上，#189），只有四周的界面随深浅色；邮件正文、Mark、Agent 随深浅色。深色底 `#252525`，不用纯黑；设置可选六套主题（默认 Ely，其余深色底不深于 `#252525`），作用于所有应用或只本应用。主题为 Ely 时有 Omarchy 即随 Omarchy，选了别的主题即不随。放映时盖在幻灯片上的记分牌、倒计时与激光点（与编辑器里它们的预览）属放映画面，固定用组件库的深色调色板，不随主题与 Omarchy；ElyPDF 演示的激光点同此。
- 性能：八个应用都不许卡顿（120 FPS 手感，potato computer 也要流畅），输入延迟与帧时间实测验收；界面线程不等内核、不持 worker 锁，空闲不做事；保存与恢复点给键入让路。
- 动效：只在交互时运行，每段不超过 220 毫秒，遵守系统“减少动效”，渲染器在 CPU 上（软件模拟，如 WARP、llvmpipe）时同样减少，设置里明选完整动效除外；等待中的进度动画可循环到等待结束，减少动效下静止。空闲时不重绘。目标设备含 potato computer。
- LOK：界面只经 `ely_lok::commands::COMMANDS` 发 UNO 命令；外部链接打开时显示保存的值，用户点“更新链接”才读源；内核弹出的对话框即刻关闭并报错，需要的由 Ely 自建；内核改动只以 `patches/libreoffice` 的补丁序列进入；worker 启动时关掉 OpenCL 与打印机查找（点名打印机或按打印机度量排版的文档才问）；应用与 worker 只经本用户的端点相连（Windows 命名管道，macOS、Linux 0600 套接字），握手核对版本与内核编号（`ely-kernel-id`）。
- 更新：每个平台一份清单，更新整套，读 GitHub 的最新发布，不通则读官网转发的同一路径；清单以 ed25519 签名，缺签名或不符即拒；种子 `ELY_UPDATE_KEY`（本机 `update-key.txt`，不入库）丢失即旧版再也收不到更新；自动检查默认关，从不静默安装；包管理器与 Nix 装的只提示。
- 每个应用只跑一份，再次启动把文件交给运行中的那份。ElyDoc、ElyTable、ElyShow、ElyPDF 可开多个窗口（文件菜单“新建窗口”、`--new-window`），共用一个引擎与一份文档记录；应用经 `ely_ui::run` 的 `more` 声明，其余应用一个窗口。
- 命令行读写已打开的文档：`ely-table` 的 cell、range、format、sheet、rows、columns，`ely-doc` 的 text、format、table、image、formula，`ely-show` 的 text、notes、slide、image，`ely-mark text`；每次改动一步撤销，不动用户的光标、选区与所在幻灯片；请求走实例门（本机回环、令牌只给同一用户）；ElyPDF 不设；范围见 `docs/help.md`。
- ElyTable 的 R 宏（实验性）：只在用户点运行时起 `Rscript`，不是沙箱，从不代装；细则见 `docs/r-macros.md`。
- ElyMark 原生实现（组件库 Markdown 组件与其 Markdown 树），不用 CEF、Electron；Typora 只作参照，读同一文件不同时随 GitHub（GFM）。
- ElyMail：IMAP 与 POP3 由引擎自写，SMTP 用 mail-send；Microsoft 走 OAuth，客户端 ID 构建时注入（本机 `cred.txt`，CI 为组织机密）；发布构建（`scripts/ci.sh`）缺即失败，本机与 PR 构建缺时不注入，Microsoft 登录不可用；Gmail 与 iCloud 走应用专用密码，QQ 邮箱、163 邮箱、126 邮箱走授权码。网络随系统代理。
- ElyAgent 以 Rust 依赖直接嵌入 Kigi CLI，不用 ACP。
- 合并前：`pr.yml` 在每个 PR 与 main 的推送上跑 check.sh、deny.sh、panics.py、整个工作区的 clippy（告警即败）、官网的单测与不需引擎的测试，并在 Ubuntu、Windows、macOS 上各跑一遍 verify（无 LOK 内核）；PR（含 fork）全在 GitHub 托管机上，从不上自托管机器；main 的推送 Linux、Windows 在 `ely-linux`、`ely-windows` 先后跑，macOS 仍托管；自有机用不了时手动起 `pr.yml`，全在托管机上跑；带引擎的全部测试是发布的门。
- 审查：lead 在 main 上亲自实现（不建 worktree、分支，不让别的会话写代码，verify 跑测试时同一检出不跑别的 cargo），三个常驻的 Cindy Orca Worker：reviewer 审、advisor 只在拆分后、第二次打回、排错两轮无根因、终审时问、writer 写文案，三者只读（用户 2026-12-29 定，前为 Lody 会话）；至多三轮，三轮不过标 `[!]`；日常议题与 PR 至多 8 条合审一次、6 条合跑一次全量测试；完成的证据是 `python3 scripts/verify.py` 通过。
- 定时扫描与每周发布（用户 2026-12-29 定）：只有五仓库维护的 Cindy 会话执行，别的会话读到即停。时刻都是纽约时间：每天 02:30 扫描新 PR、新议题、报告者与维护者的回复、main 的 CI 与 gpui、组件库的版本，扫完即修；每周五 12:00 冻结到期的节，此后的新条进后一节；各批按冻结先后发布，一批全部修完才发，版本为最新正式版加 1（CI 未绿即挡发布，尚未接受的提议不挡，没有可发布的改动不升版）；推标签、正式构建与公开发布只在 02:30 至 09:00 开始，平时的编译与测试不限；带中英双语说明与约 1 分钟的更新视频；步骤只在 `docs/standing.md`。


