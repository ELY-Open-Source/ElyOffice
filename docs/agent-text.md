# 面向智能体的文本：盘点、强制与消融

用户 2026-12-04 定（T28–T32）。本文件记盘点结果、预登记的消融规则与评分卡。

## 盘点（2026-12-05，main 22e9c21a）

仓库无技能、无 Cursor 规则。`CLAUDE.md` 只有一行 `@agents.md`，每个会话载入 `agents.md`；其余由它指向、按需打开。`site/video` 下三个视频项目各有一份 `AGENTS.md` 与同内容的 `CLAUDE.md`（HyperFrames 生成，只在那些目录里工作时载入）。`agents.md` 要求读旁边组件库检出的 `AGENTS.md`（不在本仓库）。

清单与数字由 `scripts/agent-text.py` 写出：文件取 `agents.md`、`docs/standing.md` 与 TASKS 工作清单一节引用的 Markdown，加根指令、PRD、TASKS、视频项目指南、组件库的 `AGENTS.md`（旁边的检出与 `reference/` 的副本分列）；Read 只计 Claude Code 会话记录里 `Read` 工具的调用，`Edit`、`Write` 不计，按真实路径归档。Amp、Lody、Codex 的会话不在其中。重跑：`python3 scripts/agent-text.py '<会话记录目录>/**/*.jsonl'`。

<!-- agent-text:inventory -->
Read 计自 726 份会话记录（jsonl，递归）。

| 文件 | 字节 | Read |
| --- | ---: | ---: |
| `../Ely-GPUI-Components/AGENTS.md` | 5837 | 0 |
| `CLAUDE.md` | 11 | 0 |
| `PRD.md` | 79140 | 57 |
| `agents.md` | 19201 | 10 |
| `docs/acceptance.md` | 110646 | 10 |
| `docs/accessibility.md` | 17964 | 2 |
| `docs/compatibility.md` | 18821 | 2 |
| `docs/decisions.md` | 1012601 | 25 |
| `docs/gaps.md` | 4846 | 0 |
| `docs/help.md` | 43542 | 14 |
| `docs/r-macros.md` | 7129 | 0 |
| `docs/standing.md` | 37264 | 17 |
| `docs/test-map.md` | 36399 | 0 |
| `reference/Ely-GPUI-Components/AGENTS.md` | 5371 | 4 |
| `scripts/README.md` | 12225 | 0 |
| `site/video/bilibili-15s/AGENTS.md` | 6985 | 0 |
| `site/video/bilibili-15s/CLAUDE.md` | 6985 | 0 |
| `site/video/update-0.1.10/AGENTS.md` | 8626 | 0 |
| `site/video/update-0.1.10/CLAUDE.md` | 8626 | 0 |
| `site/video/update-0.1.12/AGENTS.md` | 8626 | 0 |
| `site/video/update-0.1.12/CLAUDE.md` | 8626 | 0 |
| `tasks/TASKS.md` | 1759339 | 163 |
| `tests/fixtures/README.md` | 9833 | 0 |
| `tests/scripts/README.md` | 38113 | 0 |

Read 为 0：`../Ely-GPUI-Components/AGENTS.md`、`CLAUDE.md`、`docs/gaps.md`、`docs/r-macros.md`、`docs/test-map.md`、`scripts/README.md`、`site/video/bilibili-15s/AGENTS.md`、`site/video/bilibili-15s/CLAUDE.md`、`site/video/update-0.1.10/AGENTS.md`、`site/video/update-0.1.10/CLAUDE.md`、`site/video/update-0.1.12/AGENTS.md`、`site/video/update-0.1.12/CLAUDE.md`、`tests/fixtures/README.md`、`tests/scripts/README.md`。
<!-- /agent-text:inventory -->


## `agents.md` 逐行归类

以 `agents.md`（22e9c21a）行号为单位，1–172 行无遗漏。类别：复述＝复述代码、类型或别处文件，删；机制＝可由检查、类型或测试强制，转为检查后删；部分＝已有检查只盖住一部分；判断＝自动化抓不到，简洁才留。

| 行 | 陈述 | 类别 | 依据或处置 |
| --- | --- | --- | --- |
| 1–3 | 标题；单一事实来源；需求在 PRD、进度在 TASKS、决定在 decisions | 判断 | 留 |
| 5–7 | 八个应用 | 复述 | `packaging/apps.tsv`；删 |
| 7 | 离线优先，文件在用户目录 | 判断 | 消融定 |
| 9–20 | 各层选型 | 判断，部分复述 `Cargo.toml` | 消融定 |
| 22–40 | 各目录用途 | 复述 | `ls` 与各 README；只留 `reference/`、`engines/` 不审查 |
| 42–62 | 组件库 pin 与“需要什么用哪个名字” | 判断；pin 复述 `Cargo.toml` | 名字由 `tests/scripts/agents_md.py` 核对（要旁边的检出，CI 不跑）；消融定 |
| 64–89 | 组件库缺什么、在哪建 | 复述 | `docs/gaps.md`；删 |
| 91–93 | gpui 规则的出处 | 复述 | 组件库 `AGENTS.md`；删 |
| 95 | 启动接 `Assets`、先 `init` | 机制 | `clippy.toml` 禁七个自起 gpui 的入口，只许 `ely-ui` 的 run.rs、pick.rs（文件选择器）与启动测试各起一处；`guides.py` 守 allow 旁路；已删 |
| 96 | 首帧 `set_mode_now`，之后 `set_mode` | 判断 | 消融定 |
| 97 | 根元素 `FocusScope`、`.root()`、聚焦其句柄 | 判断 | 消融定 |
| 98 | 渲染外改状态调 `notify`；绘制中改再 `request_animation_frame`；不轮询 | 判断 | 消融定 |
| 99 | 颜色、尺寸、圆角、阴影取主题，rem 间距，`border_1` | 判断 | 消融定 |
| 100 | 覆盖层走 `raise`、对话框走 `Dialog`、每窗一个 `Toaster` 与一个 `ToastViewport` | 判断 | 消融定 |
| 101 | 可按压元素是 Tab 停靠点：`tab_index(0)` 加 `focus_ring`；`hover` 需 id | 判断 | 消融定 |
| 102 | 动效时长取 `motion::duration`；减少动效下重复动画静止；动画只包移动部分，动画 id 传给子孙、换 id 重建其焦点与拖动 | 判断 | 消融定 |
| 103 | 文本框是 `TextInput` 实体；文案走 `I18n`，缺键即失败 | 部分 | `every_catalog_holds_the_same_keys_and_singulars` 只查各语言键集一致，代码用而各语言都缺的键不查 |
| 104 | 关窗询问经 `guard_close`，不用 `on_window_should_close` | 机制 | 禁该名；转检查 |
| 105 | 可复用组件的 id 带属主 id；`uniform_list` 行 `w_full`；`block_mouse_except_scroll` | 判断 | 消融定 |
| 107–109 | 界面优先用组件库，通用交互回组件库 | 判断 | 消融定 |
| 110–112 | 出错暴露、修根因、关键路径日志且不含正文、附件、密钥、提示词 | 判断 | 消融定 |
| 113 | 文件 500 行、注释一行十字以内 | 部分 | `check.sh` 只查所列扩展名；行尾注释可绕过注释检查 |
| 114 | 无 dead code、无 v1/v2、无过期代码 | 部分 | clippy `-D warnings` 抓未用代码，抓不到仍在调用的旧接口 |
| 115–116、118 | 无大框套小框、无无用说明文字与小标题、不过度设计、未验证不写成已完成 | 判断 | 消融定 |
| 117 | 动效 220 毫秒、减少动效、CPU 渲染时同样减少、空闲不重绘 | 判断 | 消融定 |
| 120–141 | 常用命令 | 复述，含判断 | `scripts/README.md`；huacnlee/cargo、`ELY_LOK_WORKER`、`CARGO_CHECK_SHARED_DEPS`、删增量目录消融定 |
| 143–145 | 常设决定的出处与同步要求 | 判断 | 全文在 `docs/standing.md`；改常规时两处同改（无检查） |
| 147 | 上游版本 | 部分 | `scripts/fetch-references.sh` 是钉住值 |
| 148 | 仓库与发布 | 部分 | `scripts/ci.sh` 的门与 `release.yml` |
| 149 | 一律 huacnlee/cargo | 部分 | 发布的 `ci.sh` 核 `cargo --version`；本机与 PR 不核 |
| 150 | main 不改写、提交签名、无署名行 | 机制（署名行） | 推送与 PR 的提交信息；转检查 |
| 151 | 许可 | 部分 | `scripts/deny.sh` |
| 152 | macOS 签名与公证 | 机制 | `ci.sh` 缺即失败；删 |
| 153–155 | 首批应用、安装包、常驻引擎 | 判断 | 消融定 |
| 156 | 横幅只留字体缺失 | 部分 | `tests/scripts/banners.py` 只认路径、id 与 `Banner::new`，验不了内容 |
| 157 | 数据只在 `data_dir`，不碰用户文档，卸载先问 | 判断 | 消融定 |
| 158 | 文件类型只进“打开方式”，不出现 LibreOffice | 机制（LibreOffice） | `packaging/types.tsv` 不含它；转检查 |
| 159 | 八种语言、预览标记、公式 en-US | 部分 | 键集一致由测试保证 |
| 160–161 | 外观、性能 | 判断 | 消融定 |
| 162 | LOK 只经 `COMMANDS` 发 UNO；其余（链接、对话框、补丁、启动、端点） | 部分 | 一般执行只收 `commands::find` 的 id；复制、剪切、粘贴入口直接发 UNO；读状态用原名 |
| 163 | 更新清单签名 | 部分 | 验签代码与测试 |
| 164–169 | 单实例、命令行、R 宏、ElyMark、ElyMail、ElyAgent | 判断 | 消融定 |
| 170 | 合并前 `pr.yml` 跑什么 | 复述 | `.github/workflows/pr.yml`；删 |
| 171–172 | 审查、定时扫描与每周发布 | 判断（流程） | 全文在 `docs/standing.md`；消融定 |

## 其他文件里的指令

| 位置 | 陈述 | 类别 | 处置 |
| --- | --- | --- | --- |
| `tasks/TASKS.md` 工作清单一节开头 | 续跑以本节为准、一批至多 5 条、新功能排在修复后、定时任务的执行者限制 | 判断（流程） | 留在 TASKS；“一批至多 5 条”与 `agents.md` 171 行的 6 条相抵，以后者为准 |
| `docs/standing.md` 开头 | 改变常规时同时改 `agents.md` 与本文件 | 判断 | 无检查 |
| 组件库 `AGENTS.md` | gpui 用法 | 判断 | 归组件库仓库，不在本仓库删改 |
| `site/video/*/{AGENTS,CLAUDE}.md` | HyperFrames 视频项目的工作方式 | 复述（工具生成，两份同文） | 只在视频目录载入，不进消融 |
