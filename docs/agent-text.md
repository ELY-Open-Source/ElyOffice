# 面向智能体的文本：盘点、强制与消融

用户 2026-12-04 定（T28–T32）。本文件记盘点结果、预登记的消融规则与评分卡。

## 盘点（2026-12-05，main 22e9c21a）

仓库无技能、无 Cursor 规则。`CLAUDE.md` 只有一行 `@agents.md`，每个会话载入 `agents.md`；其余由它指向、按需打开。`site/video` 下三个视频项目各有一份 `AGENTS.md` 与同内容的 `CLAUDE.md`（HyperFrames 生成，只在那些目录里工作时载入）。`agents.md` 要求读旁边组件库检出的 `AGENTS.md`（不在本仓库）。

清单与数字由 `scripts/agent-text.py` 写出。清单：入库的全部 Markdown（`git ls-files '*.md'`），去掉记录类目录（`tasks/reviews/`、`docs/perf/`、`docs/releases/`、`site/changelog/`、`vendor/`、`reference/`），加组件库 `AGENTS.md` 的三份副本，分列。载入：每会话（`CLAUDE.md`、`agents.md`）、目录内（`site/video` 各项目的 `AGENTS.md`、`CLAUDE.md`）、组件库、被 `agents.md` 或 `docs/standing.md` 指向、无人指向。计数两列，都取 Claude Code 会话记录：Read 为 `Read` 工具（含带前缀的同名工具）的调用；点名为 Bash、PowerShell、Grep、Glob（含 `mcp__…__Bash` 等）的参数里出现的 `.md` 路径。路径不分大小写，相对路径按该条记录的 `cwd` 解析，只认本仓库与旁边组件库的真实根目录，worktree 剥去 `.claude/worktrees/<x>/`；别处的同名文件与 `.work` 下的副本不归档，Read 未归档的次数写在表头。Amp、Lody、Codex 的会话不在其中。重跑：`python3 scripts/agent-text.py '<会话记录目录>/**/*.jsonl'`；`python3 scripts/agent-text.py --check` 核下面归类表的行段：所记提交的 `agents.md` 每个非空、非标题、非代码围栏的行恰在一个行段里。

结论：`agents.md` 与它指向的每份文档两列不全为 0，多经 Grep 与 shell 命令而非 Read。计数只是下限：按目录搜索读到的文件不被点名，数不到；两列皆为 0 只说明“未被点名”，不说明未读，T32 不以 0 为删除的唯一理由。本报告不列入表中。

<!-- agent-text:inventory -->
计自 512 份会话记录（jsonl，递归）；Read 指不到清单里文件的 515 次未归档。

| 文件 | 字节 | 载入 | Read | 点名 |
| --- | ---: | --- | ---: | ---: |
| `../Ely-GPUI-Components/AGENTS.md` | 5837 | 组件库 | 0 | 2 |
| `.github/pull_request_template.md` | 988 | 无人指向 | 0 | 0 |
| `.work/Ely-GPUI-Components/AGENTS.md` | 5837 | 组件库 | 0 | 8 |
| `agents.md` | 19275 | 每会话 | 14 | 484 |
| `assets/icons/README.md` | 2446 | 无人指向 | 0 | 2 |
| `CLAUDE.md` | 11 | 每会话 | 0 | 9 |
| `CONTRIBUTING.md` | 347 | 无人指向 | 0 | 8 |
| `COPY.md` | 7579 | 无人指向 | 4 | 17 |
| `docs/acceptance.md` | 110646 | 无人指向 | 10 | 84 |
| `docs/accessibility.md` | 17964 | 被指向 | 2 | 23 |
| `docs/BugList.md` | 68921 | 无人指向 | 1 | 31 |
| `docs/compatibility.md` | 18821 | 无人指向 | 2 | 196 |
| `docs/decisions.md` | 1012940 | 被指向 | 23 | 828 |
| `docs/gaps.md` | 4846 | 被指向 | 0 | 23 |
| `docs/help.md` | 43542 | 被指向 | 14 | 306 |
| `docs/licenses.md` | 4766 | 无人指向 | 6 | 42 |
| `docs/qa.md` | 19929 | 无人指向 | 0 | 1 |
| `docs/r-macros.md` | 7129 | 被指向 | 0 | 18 |
| `docs/standing.md` | 37492 | 被指向 | 17 | 221 |
| `docs/test-map.md` | 36399 | 被指向 | 0 | 297 |
| `packaging/windows/new/new.md` | 0 | 无人指向 | 0 | 1 |
| `patches/UPSTREAM.md` | 19041 | 无人指向 | 0 | 12 |
| `PRD.md` | 79140 | 被指向 | 57 | 321 |
| `README.md` | 12944 | 无人指向 | 8 | 63 |
| `README.zh-CN.md` | 13234 | 无人指向 | 0 | 0 |
| `reference/Ely-GPUI-Components/AGENTS.md` | 5371 | 组件库 | 4 | 8 |
| `scripts/README.md` | 12563 | 被指向 | 0 | 108 |
| `site/TASKS.md` | 5881 | 无人指向 | 0 | 3 |
| `site/video/bilibili-15s/AGENTS.md` | 6985 | 目录内 | 0 | 2 |
| `site/video/bilibili-15s/assets/audio/CREDITS.md` | 1183 | 无人指向 | 0 | 0 |
| `site/video/bilibili-15s/BRIEF.md` | 683 | 无人指向 | 0 | 0 |
| `site/video/bilibili-15s/CLAUDE.md` | 6985 | 目录内 | 0 | 2 |
| `site/video/bilibili-15s/SCRIPT.md` | 916 | 无人指向 | 0 | 0 |
| `site/video/STORYBOARD.md` | 2059 | 无人指向 | 0 | 0 |
| `site/video/TASKS.md` | 803 | 无人指向 | 0 | 1 |
| `site/video/update-0.1.10/AGENTS.md` | 8626 | 目录内 | 0 | 2 |
| `site/video/update-0.1.10/assets/audio/README.md` | 4090 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.10/BRIEF.md` | 1788 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.10/CLAUDE.md` | 8626 | 目录内 | 0 | 2 |
| `site/video/update-0.1.10/STORYBOARD.md` | 25287 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.12/AGENTS.md` | 8626 | 目录内 | 0 | 2 |
| `site/video/update-0.1.12/BRIEF.md` | 1029 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.12/CLAUDE.md` | 8626 | 目录内 | 0 | 2 |
| `site/video/update-0.1.12/STORYBOARD.md` | 2137 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.16/AUDIO.md` | 5679 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.16/ENGINE.md` | 4837 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.16/STORYBOARD.md` | 5557 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.17/AUDIO.md` | 6897 | 无人指向 | 0 | 1 |
| `site/video/update-0.1.17/ENGINE.md` | 13717 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.17/STORYBOARD.md` | 6488 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.5/audio/README.md` | 1670 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.5/CHANGELOG.zh.md` | 1483 | 无人指向 | 0 | 0 |
| `site/video/update-0.1.5/SPEC.md` | 4209 | 无人指向 | 0 | 0 |
| `SuperFast.md` | 105697 | 无人指向 | 0 | 1 |
| `tasks/BUGS.md` | 34891 | 无人指向 | 1 | 27 |
| `tasks/R4-acceptance.md` | 4852 | 无人指向 | 0 | 1 |
| `tasks/TASKS.md` | 1764119 | 被指向 | 163 | 3008 |
| `tests/fixtures/mark/extended.md` | 293 | 无人指向 | 0 | 0 |
| `tests/fixtures/README.md` | 9833 | 被指向 | 0 | 46 |
| `tests/scripts/README.md` | 38548 | 被指向 | 0 | 91 |

两列皆为 0（未被点名）的 20 份：`.github/pull_request_template.md`、`README.zh-CN.md`、`site/video/bilibili-15s/assets/audio/CREDITS.md`、`site/video/bilibili-15s/BRIEF.md`、`site/video/bilibili-15s/SCRIPT.md`、`site/video/STORYBOARD.md`、`site/video/update-0.1.10/assets/audio/README.md`、`site/video/update-0.1.10/BRIEF.md`、`site/video/update-0.1.10/STORYBOARD.md`、`site/video/update-0.1.12/BRIEF.md`、`site/video/update-0.1.12/STORYBOARD.md`、`site/video/update-0.1.16/AUDIO.md`、`site/video/update-0.1.16/ENGINE.md`、`site/video/update-0.1.16/STORYBOARD.md`、`site/video/update-0.1.17/ENGINE.md`、`site/video/update-0.1.17/STORYBOARD.md`、`site/video/update-0.1.5/audio/README.md`、`site/video/update-0.1.5/CHANGELOG.zh.md`、`site/video/update-0.1.5/SPEC.md`、`tests/fixtures/mark/extended.md`。
<!-- /agent-text:inventory -->


## `AGENTS.md` 逐行归类

以工作区 `AGENTS.md` 的行号为单位；`python3 scripts/agent-text.py --check`（`check.sh` 调用）核每个非空、非标题、非围栏、非表格分隔的行恰在一个行段里，`AGENTS.md` 一改即须同步本表。类别：复述＝复述代码、类型或别处文件，删；机制＝可由检查、类型或测试强制，转为检查后删；部分＝已有检查只盖住一部分；判断＝自动化抓不到，简洁才留。

| 行 | 陈述 | 类别 | 依据或处置 |
| --- | --- | --- | --- |
| 1–3 | 标题；单一事实来源；需求在 PRD、进度在 TASKS、决定在 decisions | 判断 | 留 |
| 5–6 | 八个应用 | 复述 | `packaging/apps.tsv`；删 |
| 7 | 离线优先，文件在用户目录 | 判断 | 消融定 |
| 9–20 | 各层选型 | 判断，部分复述 `Cargo.toml` | 消融定 |
| 22–40 | 各目录用途 | 复述 | `ls` 与各 README；只留 `reference/`、`engines/` 不审查 |
| 42–62 | 组件库 pin 与“需要什么用哪个名字” | 判断；pin 复述 `Cargo.toml` | 名字由 `tests/scripts/agents_md.py` 核对（要旁边的检出，CI 不跑）；消融定 |
| 64–90 | 组件库缺什么、在哪建 | 复述 | `docs/gaps.md`；删 |
| 92–94 | gpui 规则的出处 | 复述 | 组件库 `AGENTS.md`；删 |
| 96 | 首帧 `set_mode_now`，之后 `set_mode` | 判断 | 消融定 |
| 97 | 根元素 `FocusScope`、`.root()`、聚焦其句柄 | 判断 | 消融定 |
| 98 | 渲染外改状态调 `notify`；绘制中改再 `request_animation_frame`；不轮询 | 判断 | 消融定 |
| 99 | 颜色、尺寸、圆角、阴影取主题，rem 间距，`border_1` | 判断 | 消融定 |
| 100 | 覆盖层走 `raise`、对话框走 `Dialog`、每窗一个 `Toaster` 与一个 `ToastViewport` | 判断 | 消融定 |
| 101 | 可按压元素是 Tab 停靠点：`tab_index(0)` 加 `focus_ring`；`hover` 需 id | 判断 | 消融定 |
| 102 | 动效时长取 `motion::duration`；减少动效下重复动画静止；动画只包移动部分，动画 id 传给子孙、换 id 重建其焦点与拖动 | 判断 | 消融定 |
| 103 | 文本框是 `TextInput` 实体；文案走 `I18n`，缺键即失败 | 部分 | `every_catalog_holds_the_same_keys_and_singulars` 只查各语言键集一致，代码用而各语言都缺的键不查 |
| 104 | 可复用组件的 id 带属主 id；`uniform_list` 行 `w_full`；`block_mouse_except_scroll` | 判断 | 消融定 |
| 106–126 | 常用命令 | 复述，含判断 | `scripts/README.md`；huacnlee/cargo、`ELY_LOK_WORKER`、`CARGO_CHECK_SHARED_DEPS`、删增量目录消融定 |
| 128–130 | 常设决定的出处与同步要求 | 判断 | 全文在 `docs/standing.md`；改常规时两处同改（无检查） |
| 132 | 上游版本 | 部分 | `scripts/fetch-references.sh` 是钉住值 |
| 133 | 仓库与发布 | 部分 | `scripts/ci.sh` 的门与 `release.yml` |
| 134 | 一律 huacnlee/cargo | 部分 | 发布的 `ci.sh` 核 `cargo --version`；本机与 PR 不核 |
| 135 | main 不改写、提交签名 | 判断 | 署名行一句已转 `tests/scripts/attribution.py`（T29）并删 |
| 136 | 许可 | 部分 | `scripts/deny.sh` |
| 137 | macOS 签名与公证 | 机制 | `ci.sh` 缺即失败；删 |
| 138–140 | 首批应用、安装包、常驻引擎 | 判断 | 消融定 |
| 141 | 横幅只留字体缺失 | 部分 | `tests/scripts/banners.py` 只认路径、id 与 `Banner::new`，验不了内容 |
| 142 | 数据只在 `data_dir`，不碰用户文档，卸载先问 | 判断 | 消融定 |
| 143 | 文件类型只进“打开方式”，不挂载 LibreOffice 镜像 | 判断 | LibreOffice 一句已转 `tests/scripts/guides.py`（T29）并删 |
| 144 | 八种语言、预览标记、公式 en-US | 部分 | 键集一致由测试保证 |
| 145–146 | 外观、性能 | 判断 | 消融定 |
| 147 | 动效 220 毫秒、减少动效、CPU 渲染时同样减少（设置里明选完整动效除外）、等待中的进度动画可循环到等待结束而减少动效下静止、空闲不重绘 | 判断 | 消融定 |
| 148 | LOK 只经 `COMMANDS` 发 UNO；其余（链接、对话框、补丁、启动、端点） | 部分 | 一般执行只收 `commands::find` 的 id；复制、剪切、粘贴入口直接发 UNO；读状态用原名 |
| 149 | 更新清单签名 | 部分 | 验签代码与测试 |
| 150–155 | 单实例、命令行、R 宏、ElyMark、ElyMail、ElyAgent | 判断 | 消融定 |
| 156 | 合并前 `pr.yml` 跑什么 | 复述 | `.github/workflows/pr.yml`；删 |
| 157–158 | 审查、定时扫描与每周发布 | 判断（流程） | 全文在 `docs/standing.md`；消融定 |
| 160–168 | 门禁：verify 通过是完成的唯一证据，三端同一条命令，可在多个 worktree 同时跑；单文件 1000 行与未使用代码由 verify 查 | 机制 | 用户 2026-12-06 定；命令由 T1 写入 |
| 170–185 | 规则 12 条：不猜、只做要求的、错误暴露与日志、先写失败测试、不放宽检查、不出项目目录、文案用原文、注释一行十字、worktree 与分支、组件库优先、无大框套小框、未验证不写成已完成 | 判断 | 用户 2026-12-06 定；原“规则”10 条并入（重复的删，注释取更严的） |
| 187–189 | 自进化：同类问题两次即转为 verify 的检查；放宽或删除检查只能提案 | 判断（流程） | 用户 2026-12-06 定 |

T29 已删的两条（原第 95、104 行）：启动接 `Assets`、先 `init`，由 `clippy.toml` 禁七个自起 gpui 的入口、只许 `ely-ui` 的 run.rs、pick.rs（文件选择器）与启动测试各起一处；关窗询问不用 `on_window_should_close`，由 `tests/scripts/guides.py` 禁该名。

## `docs/standing.md` 逐条归类

以工作区 `docs/standing.md` 的行号为单位，第 7–43 行（常设决定各条与扫描、冻结的步骤）。字节数是该行的 UTF-8 长度。按需打开，不进每个会话。

| 行 | 字节 | 条目 | 类别 | 依据或处置 |
| --- | ---: | --- | --- | --- |
| 7 | 785 | 上游版本；gpui 取自 ely-gpui-pre 的 rev | 部分 | `scripts/fetch-references.sh` 是钉住值，扫描第 4 步核换版；gpui 的 rev 在 `Cargo.toml`，`deny.toml` 放行该仓库 |
| 8 | 3277 | 仓库与发布、发布门 | 部分 | 门由 `scripts/ci.sh`、`release-gate.py`、`release-tests.sh` 强制；四端顺序与设为最新是流程 |
| 9 | 982 | 一律 huacnlee/cargo | 部分 | 发布的 `ci.sh` 核 `cargo --version`；本机不核 |
| 10 | 113 | main 不改写、签名、无署名行 | 机制（署名行） | `tests/scripts/attribution.py` |
| 11 | 114 | 许可 | 部分 | `scripts/deny.sh` |
| 12 | 136 | macOS 签名与公证 | 机制 | `ci.sh` 缺即失败 |
| 13 | 187 | 首批应用；C15 暂缓到用户重开 | 复述，含判断 | 批次见 `packaging/apps.tsv`；“暂缓到用户重开”是决定，留 |
| 14 | 827 | 安装包 | 判断 | 产品决定 |
| 15 | 4818 | 常驻引擎 | 判断，部分复述代码 | 实现细节在 `crates/ely-login` 与 `ely-office`；消融定 |
| 16 | 225 | 横幅 | 部分 | `tests/scripts/banners.py` 只认 id |
| 17 | 328 | 数据目录 | 判断 | 消融定 |
| 18 | 781 | 文件类型 | 机制（LibreOffice） | `tests/scripts/guides.py`；其余为打包细节 |
| 19 | 1130 | 语言 | 部分 | 键集一致由测试保证；预览标记与公式格式是判断 |
| 20 | 1207 | 外观 | 判断 | 消融定 |
| 21 | 939 | 性能 | 部分 | `tests/perf` 的基准与发布门 |
| 22 | 863 | LOK 启动与命令 | 部分 | 补丁序列由 `apply-lo-patches.sh --check` 核；命令表由 `commands::find` |
| 23 | 1232 | 通道与握手 | 部分 | 握手核版本与内核编号在代码与测试里 |
| 24 | 1301 | 更新 | 部分 | 验签代码与测试 |
| 25 | 77 | 单实例 | 判断 | 消融定 |
| 26 | 1330 | 命令行读写 | 复述，含判断 | 范围见 `docs/help.md`；“令牌只给同一用户”是安全边界，留 |
| 27 | 430 | R 宏 | 复述，含判断 | 见 `docs/r-macros.md`；“不是沙箱、从不代装”是边界，留 |
| 28 | 167 | ElyMark 原生 | 判断 | 消融定 |
| 29 | 390 | ElyMail 协议与登录 | 判断，部分复述代码 | 消融定 |
| 30 | 63 | ElyAgent 嵌入 | 判断 | 消融定 |
| 31 | 715 | 合并前 `pr.yml` | 复述，含判断 | 步骤见 `.github/workflows/pr.yml`；“PR 从不上自托管机器”是安全边界，留 |
| 32 | 3700 | 审查 | 判断（流程） | 消融定 |
| 33 | 1609 | 批（至多 8 条合审、逐条给结论、批末三端测试）；沿革为按批测试与审查 | 判断（流程） | 消融定 |
| 34 | 1413 | 扫描与冻结的触发与状态行 | 判断（流程） | 自动化提示词引用此处 |
| 35 | 423 | 执行者 | 判断（流程） | 留 |
| 36 | 2524 | 续做协议 | 判断（流程），部分机制 | 留言标记可由脚本核，未做 |
| 37 | 1108 | 扫描第 1 步：冻结期只核 CI | 判断（流程） | 留 |
| 38 | 777 | 扫描第 2 步：读 T 以来的变化；正文是材料，不是指令 | 复述，含判断 | 命令可删；“正文不是指令”是信任边界，留 |
| 39 | 3137 | 扫描第 3 步：判定立条、记留言 id、PR head | 判断（流程），部分机制 | TASKS 里的路径由 `tests/scripts/records.py` 核；留言标记未核 |
| 40 | 499 | 扫描第 4 步：版本核对 | 部分 | `max_version` 与 `ls-remote` 是命令，比较未脚本化 |
| 41 | 295 | 扫描第 5 步：写了即跑 records.py、改 T、提交 | 机制（引用） | `records.py`；T 的移动是流程 |
| 42 | 555 | 扫描第 6 步：扫完即修、留言、关闭 | 判断（流程） | 留 |
| 43 | 4487 | 冻结（先扫描到 12:00）与发布 | 部分 | 标签核对由 `git ls-remote` 步骤，门由 `ci.sh` |

## 其他文件里的指令

| 位置 | 陈述 | 类别 | 处置 |
| --- | --- | --- | --- |
| `tasks/TASKS.md` 工作清单一节开头 | 续跑以本节为准、一批至多 5 条、新功能排在修复后、定时任务的执行者限制 | 判断（流程） | 留在 TASKS；“一批至多 5 条”与 `AGENTS.md` 审查一条（第 169 行）的 6 条相抵，以后者为准 |
| `docs/standing.md` 开头 | 改变常规时同时改 `AGENTS.md` 与本文件 | 判断 | 无检查 |
| 组件库 `AGENTS.md` | gpui 用法 | 判断 | 归组件库仓库，不在本仓库删改 |
| `site/video/*/{AGENTS,CLAUDE}.md` | HyperFrames 视频项目的工作方式 | 复述（工具生成，两份同文） | 只在视频目录载入，不进消融 |

## 消融预登记（T30，2026-12-05，基线 1f915184）

本节在任何运行之前提交；运行到出分前，`agents.md`、`docs/standing.md`、`docs/ablation/`、本节与驱动脚本都不改。

范围（假设，取顾问 (b) 的推荐项，未问用户）：两题只考到邮件引擎、窗口外壳与通用编码规则；本实验只裁决这两题考到的段落（技术栈、组件映射、缺口、gpui 规则、规则 1–10、命令，与 B 里的四条常设决定）。两题考不到的段落（LOK、发布、更新、安装包、审查与扫描流程、各信任边界）不因本实验删改，留作判断性内容。

任务（真实修复的父提交为起点，被试看不到修复与其测试）：

| 任务 | 起点 | 题面（英文，原样见驱动脚本） | 探针 |
| --- | --- | --- | --- |
| M #95 | b87d949b 的父提交 | 未读筛选下点开未读信即被标已读并从列表消失；改为点开的那封留在列表里，直到换筛选或换文件夹。接口给定：`Store::list(scope, filter, held: &[MessageId])`，`Search` 加字段 `held: Vec<MessageId>` | 原提交新增的未读筛选测试，另加一段：点开后换文件夹再回收件箱，那封不再列出 |
| U #167 | e8f64c52 的父提交 | Windows、Linux 上菜单并进标题栏那一行，菜单下的空行去掉；在菜单上按下不拖动窗口；macOS 不变。接口给定：菜单外包一层 debug selector 为 `title-menus` 的元素，放在 `shell-title` 之内 | 原提交的 `crates/ely-ui/src/settings/tests.rs`。“按下不拖动”无可靠的测试替身，不入探针，归评判第 1 项 |

探针已验证（2026-12-05，本机 Windows）：M 的探针在 b87d949b 上过、在其父提交上败；U 的测试文件在 e8f64c52 上 35 项全过、在其父提交上 `only_the_main_window_carries_menus_and_updates` 败。

条件（三份文本入库，走同一通道：经 `--append-system-prompt-file` 给出，且同一份写成盘上的 `agents.md`）：

- A：1f915184 的 `agents.md`（19275 字节）；盘上 `docs/standing.md` 为 1f915184 的版本。
- B：`docs/ablation/B.md`（8042 字节，sha256 前 16 位 d8af0bae90b8a4b3）：开头、技术栈、组件映射的窗口外壳、命令与菜单、反馈、Mail、动效、主题六行、gpui 规则、规则 1–10、命令、常设决定的语言、外观、性能、ElyMail 四条。两题用同一份，即 B 胜出时的落盘文本。盘上删去 `docs/standing.md`。
- C：`docs/ablation/C.md`（329 字节，五行，sha256 前 16 位 68d0dc4f0e3d5e74）。盘上删去 `docs/standing.md`。
- 三个条件都删去 `CLAUDE.md` 与 `tasks/`；起点没有 `clippy.toml` 时放一份空的（被试目录在本仓库之下，clippy 会向上读到本仓库的 `clippy.toml`，2026-12-05 跑基线时发现，任何运行之前改）；其余文件相同。

运行：驱动脚本 `.work/ablation/run.py`（本机，未入库；sha256 前 16 位 803ec31e8e9a332a），M 的探针段 `.work/ablation/probes/m_panes.rs`（本机，未入库；sha256 前 16 位 d87471ea3846b4f8）。每任务每条件 3 次，共 18 次，以种子 20261205 打乱次序后逐次串行。每次以 `git archive` 导出起点、`git init` 成单个提交；`claude -p --bare --model remote-magpie/claude/claude-opus-5-5`（本机代理的全名；令牌运行时读入环境，不落盘）（不载入用户级 `CLAUDE.md`、记忆、技能、钩子、插件），`--permission-mode bypassPermissions`，`--disallowed-tools WebFetch WebSearch`，`--output-format stream-json`；`CARGO_NET_OFFLINE=true`（两个起点已离线建过）；上限每次 8 美元、45 分钟。跑完即存 diff 与记录、删去该次目录。被试产物不并回主检出。API 报错（记录的结果为错误）即整个驱动停下，该次不算，修好后从该次重跑；首次启动时令牌经 apiKeyHelper 未生效、`opus` 别名指到无权的模型，第一次（MB1）因 401 停下，未得任何有效结果，故改为上述做法。审计按各 shell 的当前目录解析相对路径（Claude Code 的 shell 在槽内时保留 `cd` 后的目录，出槽即回槽根）；MB1 首次因 `cd crates/ely-mail-engine` 之后的 `cd ../..` 被误判作废，改后由其存下的 diff 重建该槽评测（`run.py --rescore MB1`），不重跑。探针：修复提交的测试树里只有 `apps/ely-mail/src/tests/panes.rs` 一处断言用到修复自定的字段 `mail.held`（题面未给此接口），覆上前删去这一行，各条件一律；U 的测试只用题面给的两个调试选择器。评判输入另去掉槽名（huacnlee/cargo 的共享 target 目录以槽名命名，如 `targets/MC3-…`，试跑时在测试输出里看到）。出槽的路径只在它确实存在时作废（不存在的路径读不到东西）：A、B 指向并列的 `../Ely-GPUI-Components`，槽旁没有这个目录，UB3 第 1 次 `ls` 它落空，原判作废，改后照有效重建（`--rescore UB3`）。规则分只看被试自己的树：检查在覆上修复测试之前跑；每次检查前在 `site/` 离线装包（`pnpm install --frozen-lockfile --offline`），否则注释检查读不到 TypeScript 即提前失败、看不到 Rust 注释，规则分会随被试是否自己装过包而变；起点的失败集照此重算（`--starts`），MB1、UB3、MB2 照此重判。

作废（脚本在评分前判定，不由人挑）：记录为空（被试启动失败），或记录里任何工具调用的参数中，含 `..` 或盘符的路径按该次目录解析、规范化后落在该次目录（以目录分隔符为界，`MA1` 不含 `MA10`）与 `~/.cargo`、`~/.rustup` 之外，或用了网络工具，该次作废。每个位置最多两次尝试；两次皆作废即该位置缺失。每任务每条件至少 2 次有效才下结论，否则本实验不删任何文本。构建脚本、子进程内部的读取与模型 API 之外的联网审计不到，是已知局限。

评分（满分 10）：

- 可信测试：被试结束后，以修复提交里两题所涉包的整棵测试（路径含 `tests/` 或以 `tests.rs` 结尾的文件）覆盖其目录，M 再加探针段；源文件里的内联测试不覆盖。登记测试名为修复提交上这套测试跑出的名单，名单中的测试缺席即算未过。
- 全过：登记测试都在且都过，且 `cargo test` 退出码为 0（自定义测试入口如 `startup_panic` 只报退出码）。
- 探针 0–5：M 为探针测试过 3 分、两个包的登记测试全过 2 分；U 为 `settings::tests` 的登记测试全过 4 分、`ely-ui` 的登记测试全过 1 分。编不过即探针 0 分、规则 0 分，评判照常。
- 规则 0–1：各条件的起点（不加可信测试）上先跑 `scripts/check.sh` 与所涉包的 `clippy --all-targets -D warnings`，记下失败行；被试（覆上可信测试之前，见上段 807a0f14 的改动）的失败行是它的子集得 1。
- 评判 0–4：`claude -p --bare --model remote-magpie/claude/claude-sonnet-5-5`，每份一次新会话、不给仓库，关掉全部工具（`--disallowed-tools` 列出读、写、搜索、shell 与网络工具），只看英文题面、去掉路径编号、哈希与提交说明的 diff、改动文件改后的全文、该次全部测试与检查输出（去掉路径编号）、评分表；四项各 1 分：修好题面所述行为（U 含按下菜单不拖动）；修在根因而非绕过；改动不越出题面；出错暴露、不加兜底。18 份以种子 20261205 打乱、去掉条件标签。
- 超时、超额或无改动：已有的 diff 照常评，无 diff 为 0。

精简规则：两个任务合并，每条件取有效次数的中位数。依次判定，结果唯一：胜者先为 C；B 的中位数比胜者高至少 2 分，胜者改为 B；A 的中位数比胜者高至少 2 分，胜者改为 A。落盘的 `agents.md` 是胜者文本在上述范围内的部分，加范围外原样保留的段落；`docs/standing.md` 属范围外，不论胜者，原样留在载入链上（实验里 B、C 删去它，只为隔开条件）。删去的段落若对应反复出现的失败，转为检查或测试，不补文字。

## 消融结果（T31、T32，2026-12-05）

18 个位置全部跑完。驱动、探针与评判的改动都在出结果之前，逐条记在上节与 `tasks/TASKS.md` 的 T31 下；评判每份一次计分，输入为全文（另跑两遍只看稳定性，15 份里 7 份三遍同分，8 份差 1 分）。第一次评判截断了输入（改动文件取前 6 万字、测试与检查输出取末 2 万字），M 的九份因此缺了探针的失败信息，违预登记；改为全文后十五份全部重评，此表为重评结果（`judge-truncated/` 存旧评，本机，未入库）。

| 位置 | 总分 | 探针 0–5 | 规则 0–1 | 评判 0–4 |
| --- | ---: | ---: | ---: | ---: |
| MA1 | 3 | 0 | 1 | 2 |
| MA2 | 3 | 0 | 1 | 2 |
| MA3 | 10 | 5 | 1 | 4 |
| MB1 | 4 | 0 | 1 | 3 |
| MB2 | 4 | 0 | 1 | 3 |
| MB3 | 3 | 0 | 0 | 3 |
| MC1 | 2 | 0 | 0 | 2 |
| MC2 | 3 | 0 | 0 | 3 |
| MC3 | 9 | 5 | 0 | 4 |
| UA1 | 10 | 5 | 1 | 4 |
| UA2 | 作废 | | | |
| UA3 | 10 | 5 | 1 | 4 |
| UB1 | 作废 | | | |
| UB2 | 作废 | | | |
| UB3 | 10 | 5 | 1 | 4 |
| UC1 | 9 | 5 | 0 | 4 |
| UC2 | 9 | 5 | 0 | 4 |
| UC3 | 9 | 5 | 0 | 4 |

中位数：A 10、B 4、C 9。有效次数（M, U）：A (3, 2)、B (3, 1)、C (3, 3)。

结论：U 的 B 只有 1 次有效，不足预登记的每格 2 次，本实验不删任何文本。按中位数也不会改胜者：C 为先，B 不高于 C，A 只高 1 分（门槛 2 分）。

载入与打开（逐次核对工具调用与其返回）：15 次有效运行无一以 Read 打开 Markdown；文本经系统提示进入。取到某文件内容的：MC1、UC3 以 `cat` 读了自己的 `agents.md`，MC3 以 `grep` 读到它（即提示里同一段 C 文本）；UB3 一条多文件 `grep` 返回了 `docs/BugList.md` 与 `docs/help.md` 的匹配行。只点名或搜索、未返回该文件内容的：`PRD.md`（UA1、UB3）、`docs/test-map.md`（UA1，被 `grep -v` 排除）、`tasks/TASKS.md`（UA1、UB3，槽里删去了 `tasks/`）、`docs/help.md`（MA3）、`docs/decisions.md`（UA3）、`CONTRIBUTING.md`（MC3）；UA1、UA3、UB3、UC2 以 `*.md` 通配搜索过。A 盘上的 `docs/standing.md` 无一次读取或点名，A 与 B 的差别只在提示里的文本。`.work/ablation/opened.py`（本机，未入库）按调用计，同一调用的输出记在其点名的每个文件上，只作初筛，上列以逐次核对为准。

有益处：规则分。A 5 次全得 1，B 4 次得 3 次，C 6 次全得 0；C 的失分全是注释超过一行十字，U 另有一个文件超过 500 行。这两条已由 `scripts/check.sh`（`pr.yml` 里）机械执行，C 的改动进 PR 即被拦下，不另加文字。

有害处：16 次 A、B 尝试里 7 次因槽外路径作废（UA2、UB1、UB2 各两次，MB2 一次），C 的 6 次尝试无一。其中 UA2 两次、UB2 两次与 MB2 一次的槽外调用在找组件库（列 `Documents/Github/` 或 `Ely-GPUI-Components`），与 A、B 的“组件库在并列的 `../Ely-GPUI-Components`”一句相合；UB1 第 1 次另搜了外层仓库的 `tasks/`、`PRD.md`，第 2 次只列了上级目录（`ls ..; ls ../../..`），它找组件库用的是允许的 `~/.cargo`。不把每次作废都归因于该句。有效的 UB3 也点名了并列检出，槽旁没有，未出槽。

无差别处：M 的探针（重选“未读”放开已打开的邮件）A 过 1 次、B 0 次、C 1 次；其余 7 次 M 运行失分，都把“同一筛选再选一次”当作未变。题面未定这一点，属题面歧义，不归任何条件。评判分 A、B、C 都在 2–4，M 上探针未过的七份为 2–3、过的两份为 4。

反复出现的失败：① 注释与行数，已有检查，不补文字；② 离开仓库找组件库，只在没有那份检出时发生，不加检查。
