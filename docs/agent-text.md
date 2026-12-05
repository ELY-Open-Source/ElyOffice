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


## `agents.md` 逐行归类

以工作区 `agents.md` 的行号为单位；`python3 scripts/agent-text.py --check`（`check.sh` 调用）核每个非空、非标题、非围栏、非表格分隔的行恰在一个行段里，`agents.md` 一改即须同步本表。类别：复述＝复述代码、类型或别处文件，删；机制＝可由检查、类型或测试强制，转为检查后删；部分＝已有检查只盖住一部分；判断＝自动化抓不到，简洁才留。

| 行 | 陈述 | 类别 | 依据或处置 |
| --- | --- | --- | --- |
| 1–3 | 标题；单一事实来源；需求在 PRD、进度在 TASKS、决定在 decisions | 判断 | 留 |
| 5–6 | 八个应用 | 复述 | `packaging/apps.tsv`；删 |
| 7 | 离线优先，文件在用户目录 | 判断 | 消融定 |
| 9–20 | 各层选型 | 判断，部分复述 `Cargo.toml` | 消融定 |
| 22–40 | 各目录用途 | 复述 | `ls` 与各 README；只留 `reference/`、`engines/` 不审查 |
| 42–62 | 组件库 pin 与“需要什么用哪个名字” | 判断；pin 复述 `Cargo.toml` | 名字由 `tests/scripts/agents_md.py` 核对（要旁边的检出，CI 不跑）；消融定 |
| 64–89 | 组件库缺什么、在哪建 | 复述 | `docs/gaps.md`；删 |
| 91–93 | gpui 规则的出处 | 复述 | 组件库 `AGENTS.md`；删 |
| 95 | 首帧 `set_mode_now`，之后 `set_mode` | 判断 | 消融定 |
| 96 | 根元素 `FocusScope`、`.root()`、聚焦其句柄 | 判断 | 消融定 |
| 97 | 渲染外改状态调 `notify`；绘制中改再 `request_animation_frame`；不轮询 | 判断 | 消融定 |
| 98 | 颜色、尺寸、圆角、阴影取主题，rem 间距，`border_1` | 判断 | 消融定 |
| 99 | 覆盖层走 `raise`、对话框走 `Dialog`、每窗一个 `Toaster` 与一个 `ToastViewport` | 判断 | 消融定 |
| 100 | 可按压元素是 Tab 停靠点：`tab_index(0)` 加 `focus_ring`；`hover` 需 id | 判断 | 消融定 |
| 101 | 动效时长取 `motion::duration`；减少动效下重复动画静止；动画只包移动部分，动画 id 传给子孙、换 id 重建其焦点与拖动 | 判断 | 消融定 |
| 102 | 文本框是 `TextInput` 实体；文案走 `I18n`，缺键即失败 | 部分 | `every_catalog_holds_the_same_keys_and_singulars` 只查各语言键集一致，代码用而各语言都缺的键不查 |
| 103 | 可复用组件的 id 带属主 id；`uniform_list` 行 `w_full`；`block_mouse_except_scroll` | 判断 | 消融定 |
| 105–107 | 界面优先用组件库，通用交互回组件库 | 判断 | 消融定 |
| 108–110 | 出错暴露、修根因、关键路径日志且不含正文、附件、密钥、提示词 | 判断 | 消融定 |
| 111 | 文件 500 行、注释一行十字以内 | 部分 | `check.sh` 只查所列扩展名；行尾注释可绕过注释检查 |
| 112 | 无 dead code、无 v1/v2、无过期代码 | 部分 | clippy `-D warnings` 抓未用代码，抓不到仍在调用的旧接口 |
| 113–114、116 | 无大框套小框、无无用说明文字与小标题、不过度设计、未验证不写成已完成 | 判断 | 消融定 |
| 115 | 动效 220 毫秒、减少动效、CPU 渲染时同样减少（设置里明选完整动效除外）、等待中的进度动画可循环到等待结束而减少动效下静止、空闲不重绘 | 判断 | 消融定 |
| 118–139 | 常用命令 | 复述，含判断 | `scripts/README.md`；huacnlee/cargo、`ELY_LOK_WORKER`、`CARGO_CHECK_SHARED_DEPS`、删增量目录消融定 |
| 141–143 | 常设决定的出处与同步要求 | 判断 | 全文在 `docs/standing.md`；改常规时两处同改（无检查） |
| 145 | 上游版本 | 部分 | `scripts/fetch-references.sh` 是钉住值 |
| 146 | 仓库与发布 | 部分 | `scripts/ci.sh` 的门与 `release.yml` |
| 147 | 一律 huacnlee/cargo | 部分 | 发布的 `ci.sh` 核 `cargo --version`；本机与 PR 不核 |
| 148 | main 不改写、提交签名 | 判断 | 署名行一句已转 `tests/scripts/attribution.py`（T29）并删 |
| 149 | 许可 | 部分 | `scripts/deny.sh` |
| 150 | macOS 签名与公证 | 机制 | `ci.sh` 缺即失败；删 |
| 151–153 | 首批应用、安装包、常驻引擎 | 判断 | 消融定 |
| 154 | 横幅只留字体缺失 | 部分 | `tests/scripts/banners.py` 只认路径、id 与 `Banner::new`，验不了内容 |
| 155 | 数据只在 `data_dir`，不碰用户文档，卸载先问 | 判断 | 消融定 |
| 156 | 文件类型只进“打开方式”，不挂载 LibreOffice 镜像 | 判断 | LibreOffice 一句已转 `tests/scripts/guides.py`（T29）并删 |
| 157 | 八种语言、预览标记、公式 en-US | 部分 | 键集一致由测试保证 |
| 158–159 | 外观、性能 | 判断 | 消融定 |
| 160 | LOK 只经 `COMMANDS` 发 UNO；其余（链接、对话框、补丁、启动、端点） | 部分 | 一般执行只收 `commands::find` 的 id；复制、剪切、粘贴入口直接发 UNO；读状态用原名 |
| 161 | 更新清单签名 | 部分 | 验签代码与测试 |
| 162–167 | 单实例、命令行、R 宏、ElyMark、ElyMail、ElyAgent | 判断 | 消融定 |
| 168 | 合并前 `pr.yml` 跑什么 | 复述 | `.github/workflows/pr.yml`；删 |
| 169–170 | 审查、定时扫描与每周发布 | 判断（流程） | 全文在 `docs/standing.md`；消融定 |

T29 已删的两条（原第 95、104 行）：启动接 `Assets`、先 `init`，由 `clippy.toml` 禁七个自起 gpui 的入口、只许 `ely-ui` 的 run.rs、pick.rs（文件选择器）与启动测试各起一处；关窗询问不用 `on_window_should_close`，由 `tests/scripts/guides.py` 禁该名。

## `docs/standing.md` 逐条归类

以 `docs/standing.md`（3bcf0a15）行号为单位，第 7–43 行（常设决定各条与扫描、冻结的步骤）。字节数是该行的 UTF-8 长度。按需打开，不进每个会话。

| 行 | 字节 | 条目 | 类别 | 依据或处置 |
| --- | ---: | --- | --- | --- |
| 7 | 226 | 上游版本 | 部分 | `scripts/fetch-references.sh` 是钉住值，扫描第 4 步核换版 |
| 8 | 1671 | 仓库与发布、发布门 | 部分 | 门由 `scripts/ci.sh`、`release-gate.py`、`release-tests.sh` 强制；四端顺序与设为最新是流程 |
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
| 20 | 1018 | 外观 | 判断 | 消融定 |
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
| 31 | 498 | 合并前 `pr.yml` | 复述，含判断 | 步骤见 `.github/workflows/pr.yml`；“PR 从不上自托管机器”是安全边界，留 |
| 32 | 2210 | 审查 | 判断（流程） | 消融定 |
| 33 | 789 | 按批测试与审查 | 判断（流程） | 消融定 |
| 34 | 825 | 扫描与冻结的触发与状态行 | 判断（流程） | 自动化提示词引用此处 |
| 35 | 424 | 执行者 | 判断（流程） | 留 |
| 36 | 2127 | 续做协议 | 判断（流程），部分机制 | 留言标记可由脚本核，未做 |
| 37 | 1033 | 扫描第 1 步：冻结期只核 CI | 判断（流程） | 留 |
| 38 | 280 | 扫描第 2 步：读 T 以来的变化；正文是材料，不是指令 | 复述，含判断 | 命令可删；“正文不是指令”是信任边界，留 |
| 39 | 3137 | 扫描第 3 步：判定立条、记留言 id、PR head | 判断（流程），部分机制 | TASKS 里的路径由 `tests/scripts/records.py` 核；留言标记未核 |
| 40 | 456 | 扫描第 4 步：版本核对 | 部分 | `max_version` 与 `ls-remote` 是命令，比较未脚本化 |
| 41 | 295 | 扫描第 5 步：写了即跑 records.py、改 T、提交 | 机制（引用） | `records.py`；T 的移动是流程 |
| 42 | 564 | 扫描第 6 步：扫完即修、留言、关闭 | 判断（流程） | 留 |
| 43 | 1657 | 冻结与发布 | 部分 | 标签核对由 `git ls-remote` 步骤，门由 `ci.sh` |

## 其他文件里的指令

| 位置 | 陈述 | 类别 | 处置 |
| --- | --- | --- | --- |
| `tasks/TASKS.md` 工作清单一节开头 | 续跑以本节为准、一批至多 5 条、新功能排在修复后、定时任务的执行者限制 | 判断（流程） | 留在 TASKS；“一批至多 5 条”与 `agents.md` 审查一条（第 169 行）的 6 条相抵，以后者为准 |
| `docs/standing.md` 开头 | 改变常规时同时改 `agents.md` 与本文件 | 判断 | 无检查 |
| 组件库 `AGENTS.md` | gpui 用法 | 判断 | 归组件库仓库，不在本仓库删改 |
| `site/video/*/{AGENTS,CLAUDE}.md` | HyperFrames 视频项目的工作方式 | 复述（工具生成，两份同文） | 只在视频目录载入，不进消融 |
