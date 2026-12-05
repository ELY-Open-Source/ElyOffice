# Ely Office

单一事实来源。技术栈或产品方向变更时，同步改本文件。决策记录在 `docs/decisions.md`。需求以 `PRD.md` 为准。进度以 `tasks/TASKS.md` 为准。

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

## 组件映射

依赖 `ely-gpui-component`（pin ef90e59，gpui 为 crates.io 的 `gpui-pre` =0.3.15，Rust 1.100.1）。名字取自与本仓库并列的组件库检出 `../Ely-GPUI-Components`（不在 `reference/`；总包 `src/lib.rs` 列出各模块在哪个 crate，gpui 用法规则见其 `AGENTS.md`）；`tests/scripts/agents_md.py` 核对下表每个名字都是组件库公开项，没有那个检出即失败。

| 需要 | 用 |
| --- | --- |
| 窗口外壳 | `shell::{TitleBar, TabBar, StatusBar, Toolbar, ToolbarGroup, WindowSwitcher, ZoomControl}` `layout::{AppShell, SplitPane, Sidebar, Dock}` |
| 命令与菜单 | `menus::{MenuBar, ContextMenu, DropdownMenu}` `navigation::{CommandPalette, QuickOpen}` |
| 反馈 | `feedback::{Toaster, ToastViewport, SaveState, SavingIndicator, SyncStatus, Alert, Banner, EmptyState, ErrorView}` `shell::{OfflineIndicator, CrashReporter, UpdateDialog}` |
| Mail | `mail::{MailboxList, MailList, MailThreadView, MailReader, MailComposer, SignatureEditor, ScheduleSend}`；正文以 `documents::{MarkdownRenderer, RightPress}` 的 `selectable` 选中复制，右键菜单由 ElyMail 建 |
| 动效 | `motion::{duration, Flip, Reorder, Transition, Stagger, ProgressBar, Spinner, Skeleton}` |
| 主题 | `theme::{Theme, Mode}`；Omarchy 色板由 `ely-ui` 映射成组件库的调色板 |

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

## 规则

1. 界面优先用 Ely-GPUI-Components。通用交互回组件库，不在应用里复制。
2. 出错就暴露。不吞错，不写兜底，不用默认值遮挡缺失数据。
3. 修根因。不打补丁式小修。
4. 关键路径有日志（`log`，与 gpui 一致）。日志不含正文、附件、密钥、提示词。
5. 文件不超过 500 行。注释一行，十字以内，只在必要时写。
6. 无 dead code，无 v1/v2 接口，无过期代码。
7. 禁止大框套小框。禁止无用说明文字和小标题。
8. 不过度设计。不加预留扩展，不加无第二个使用者的抽象。
9. 动效只在交互时运行，每段不超过 220 毫秒，遵守系统“减少动效”，渲染器在 CPU 上（软件模拟，如 WARP、llvmpipe）时同样减少，设置里明选完整动效除外；等待中的进度动画可循环到等待结束，减少动效下静止。空闲时不重绘。目标设备含 potato computer。
10. 未验证的能力不写成已完成。

## 命令

日常用的在下面；全部脚本（取上游、建引擎、打包、发布）在 `scripts/README.md`，测试脚本在 `tests/scripts/README.md`。加了、改了脚本，改那里。

```text
scripts/doctor.sh              本系统构建所需的工具与系统包
scripts/check.sh [根]          规则检查：文件行数、本文件字节数、注释、测试的等待、横幅、行尾；先在 site/ 跑 pnpm install
scripts/deny.sh                cargo-deny：安全公告、yanked、许可、来源、重复版本
scripts/panics.py              非测试代码的 expect、unwrap、panic! 与 scripts/panics.tsv 相符
scripts/test-map.py            写 docs/test-map.md（勾任务的提交前跑）
scripts/review.sh ID 轮次 路径  审查一条任务，结论进 tasks/reviews/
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
- 语言：英文、简体中文、西班牙语、法语、德语、日语、韩语、越南语，每个应用各语言都全，缺键即失败，不以英文补；英文、中文以外的六种标“预览”。内核界面固定英文，其固定文字由 Ely 按界面语言重写。ElyTable 公式为 Excel A1、数字按 en-US；拼写词典只随英文。
- 外观：Doc、Table、Show、PDF 的页面照文件原色，只有四周的界面随深浅色；邮件正文、Mark、Agent 随深浅色。深色底 `#252525`，不用纯黑；设置可选六套主题（默认 Ely，其余深色底不深于 `#252525`），作用于所有应用或只本应用。主题为 Ely 时有 Omarchy 即随 Omarchy，选了别的主题即不随。放映时盖在幻灯片上的记分牌、倒计时与激光点（与编辑器里它们的预览）属放映画面，固定用组件库的深色调色板，不随主题与 Omarchy。
- 性能：八个应用都不许卡顿（120 FPS 手感，potato computer 也要流畅），输入延迟与帧时间实测验收；界面线程不等内核、不持 worker 锁，空闲不做事；保存与恢复点给键入让路。
- ElyMail：IMAP 与 POP3 由引擎自写，SMTP 用 mail-send；Microsoft 走 OAuth，客户端 ID 构建时注入（本机 `cred.txt`，CI 为组织机密）；发布构建（`scripts/ci.sh`）缺即失败，本机与 PR 构建缺时不注入，Microsoft 登录不可用；Gmail 与 iCloud 走应用专用密码，QQ 邮箱、163 邮箱、126 邮箱走授权码。网络随系统代理。
