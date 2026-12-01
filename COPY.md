# Ely Office 文案规范 / Copy Guide

## 1. 语气 / Voice

短句为主，多用动词与名词，少用副词与修饰语，只陈述事实。界面文案、提示、报错、更新日志与对外说明同此标准。
Use short sentences built from plain verbs and nouns. Cut adverbs and filler. State facts only across UI copy, hints, errors, release notes, and marketing text.

- **界面与提示 / UI and hints**: 直接说清动作或状态，不只用颜色表达状态、标签或错误。Example: `This tab is still loading. Move it once it opens.`
- **错误提示 / Errors**: 按顺序说明三件事——发生了什么、保留了什么、用户下一步能做什么（重试或另存）。保留用户输入，不指责用户，不用未解释的内部错误码代替正文。
  State what happened, what is kept, and what the user can do next. Keep user input; never blame the user; never replace plain text with unexplained internal error codes.
- **危险操作 / Destructive prompts**: 禁止只问“确定吗”，须写明具体对象与影响。
  Never ask “Are you sure?” alone—name the specific object and the concrete effect.
- **禁用操作 / Disabled actions**: 说明不可用的原因。State why an action is unavailable.
- **长任务 / Long tasks**: 显示范围、当前状态、错误与可用的取消操作。Show scope, state, errors, and an available cancel action.
- **混合选择 / Mixed selections**: 显示“混合” / `Mixed`，不冒用首个对象的属性。Never show the first selected item’s value for a mixed selection.
- **恢复说明 / Recovery**: 区分内容恢复、光标恢复与撤销历史恢复。Example: `{name}: unsaved content from {at} is back; the cursor and undo history are not.`
- **更新日志与对外文案 / Release notes and marketing**: 只写已验证的新功能与修复，不把未测试的能力写成已支持。Facts only; never claim unverified capabilities.

### 格式细则 / Mechanics

- **英文大小写 / Case (EN)**: 菜单、按钮与对话框标题用 Title Case（`Print Preview`、`Save a Copy…`、`Keep Mine`）；消息、提示、报错与设置项说明用 Sentence case（`Check for updates at launch`、`Hide right panel`）。
- **省略号 / Ellipsis**: 会打开对话框或在执行前需要用户输入的命令加 `…`（U+2026，不用三个句点），如 `Settings…` / `设置…`、`Save a Copy…` / `保存副本…`。
- **英文撇号 / Apostrophes**: 英文文案用弯撇号 `’`（U+2019），不用直撇号 `'`，如 `system’s choice`。
- **占位符 / Placeholders**: `{name}`、`{at}`、`{error}`、`{title}`、`{why}` 等占位符在所有语言中保持原样，不翻译、不删改。

## 2. 人设 / Persona

- **叙述视角 / Speaker**: 产品在界面中以第三人称 `Ely` 自称，不用第一人称。
  The product speaks as `Ely` in the third person: `Ely opens only web and mail links.` / `The engine opened a dialog Ely closed: {title}`.
- **立场 / Stance**: 平实、克制、诚实。尊重用户的文件与选择——文件留在用户指定的本地目录，离线照常启动不弹登录，不宣称未经验证的能力；清晰交代 Ely 与系统的职责边界。
  Plain and calm. Respect the user’s files and choices, never block offline launch or prompt for sign-in, and never claim unverified capabilities. Example: `A notification names the sender, never the message; what the lock screen shows is the system’s choice.` / `通知只写发件人，不含邮件内容；锁屏上显示什么由系统决定。`
- **禁忌 / Never**:
  - 不用感叹号（`!`、`！`）。No exclamation marks.
  - 不用表情符号。No emoji.
  - 不夸大、不吹捧、不强行亲昵。No hype or filler praise.
  - 界面文案不用第一人称（`I`、`we`、“我”、“我们”）。No first person in UI.

## 3. 术语表 / Glossary

英文与简体中文为已校对源语言。其余六种语言（`es`、`fr`、`de`、`ja`、`ko`、`vi`）随英文源文案翻译，未经母语者校对，在界面中标“预览”。
The other six languages (`es`, `fr`, `de`, `ja`, `ko`, `vi`) follow the English source and are marked “Preview”.

| English | 简体中文 | Notes |
| --- | --- | --- |
| Ely Office | Ely Office | Never translated. Suite name. |
| ElyDoc, ElyTable, ElyShow, ElyPDF, ElyMail, ElyTree, ElyMark, ElyAgent | ElyDoc、ElyTable、ElyShow、ElyPDF、ElyMail、ElyTree、ElyMark、ElyAgent | Never translated. Keep exact casing with no internal space. |
| document engine | 文档引擎 | Use `文档引擎` in all UI copy; do not use `内核` in UI (`内核` is internal/docs only). E.g. `The document engine stopped ({why}).` |
| recovery copy | 恢复副本 | Crash-recovery file written on disk. E.g. `A recovery copy was not written: {error}` |
| recovery point | 恢复点 | Timestamped recovery snapshot. E.g. `Last recovery point: {at}.` |
| Save / Save As… / Save a Copy… | 保存 / 另存为… / 保存副本… | Unified File menu naming across apps (alongside `New` / `新建`, `Open…` / `打开…`). |
| Export… | 导出… | Opens export dialog; always include `…`. |
| Print… / Print Preview | 打印… / 打印预览 | Unified File menu naming across apps. |
| Read-Only | 只读 | Document or file state. |
| changed on disk | 在磁盘上已更改 | External edit notice: `{name} changed on disk`; actions: `Keep Mine` / `保留我的版本`, `Reload from Disk` / `从磁盘重新加载`. |
| Settings… | 设置… | Menu/command uses `…`; omit `…` for the Settings window title. |
| Appearance | 外观 | Settings group for color mode and theme. |
| Theme | 主题 | Palette selection (default: `Ely`). |
| Light / Dark / System | 浅色 / 深色 / 跟随系统 | Shipped appearance mode labels. |
| Left Panel / Right Panel | 左侧栏 / 右侧栏 | Shipped side-panel labels. |
| Pin / Hide / Peek | 固定 / 隐藏 / 临时显示 | Panel controls: `Pin right panel` / `固定右侧栏`, `Hide right panel` / `隐藏右侧栏`, `Peek right panel` / `临时显示右侧栏`. |
| Tab | 标签页 | Document or view tab. |
| Window | 窗口 | Application window. |
| New Window | 新建窗口 | Multi-window command; also `Open in New Window` / `在新窗口中打开`. |
| Mixed | 混合 | Multi-selection with differing attribute values. |
| Slide | 幻灯片 | ElyShow presentation page. |
| Sheet | 工作表 | ElyTable worksheet. |
| Cell | 单元格 | ElyTable grid cell. |
| Formula Bar | 公式栏 | ElyTable formula input bar. |
| Name Box | 名称框 | ElyTable cell or range reference box. |
| Comment | 批注 | Document, sheet, or slide annotation. |
| Hyperlink | 超链接 | Link inside a document. |
| Pivot Table | 数据透视表 | ElyTable summary table. |
| Freeze Panes | 冻结窗格 | ElyTable frozen rows or columns. |
| Paste Special… | 选择性粘贴… | Opens paste-options dialog. |
| Update / Check for Updates | 更新 / 检查更新 | E.g. `Check for updates at launch` / `启动时检查更新`. |
| Preview | 预览 | Label for the six machine-translated languages (`es`, `fr`, `de`, `ja`, `ko`, `vi`). |
| Mailbox | 邮箱 | ElyMail account or mailbox container. |
| Draft | 草稿 | ElyMail unsent message. |
| Outbox | 发件箱 | ElyMail messages queued to send. |
| Repository | 仓库 | ElyTree Git repository. |
| Commit | 提交 | ElyTree Git commit (noun and verb). |
| Branch | 分支 | ElyTree Git branch. |
| Stage | 暂存 | ElyTree Git staging action (`Unstage` / `取消暂存`). |
