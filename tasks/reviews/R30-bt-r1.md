# R30.90 下公式测试判据与 0.1.23 更新短片，第 1 轮（编号 bt）：判据 PASS，短片 FAIL

审查者：Lody reviewer（fb1b6d17），2026-12-26T20:03Z，提交 b9c070ee 与 1e5e9f30，只读，未编译、未跑测试。

b9c070ee PASS：新阈值能排除所述两个误报像素，坏公式的阳性校验仍逐次保留；`tasks/TASKS.md` 的记录与改法相符。

1e5e9f30 FAIL，路径相对于 `site/video/update-0.1.23/`：

1. `scenes/c04.js`：22 秒时滚动条底端 y 约 866，穿出窗口底边 840
2. `scenes/c06.js`、`STORYBOARD.md`：多选两个形状画了两套手柄，实际 `crates/ely-lok/src/view/handles.rs`、`render.rs` 只画一个选框与八个手柄
3. `scenes/c06.js`：右击点在两个形状之外却弹出对象菜单；剪切、复制、粘贴画成三行字，实际是一行三个图标
4. `scenes/c07.js`：下拉列表展开时，对话框底边穿过 Georgia
5. `STORYBOARD.md`：c04 的 22.25 秒不在 `HITS`，应为 22.0 秒
6. `STORYBOARD.md`：片尾写字从约 54.17 秒起，不是 55 秒
7. `STORYBOARD.md`：#272、#275 有可见变化（“打开方式”菜单的图标），不入画的理由不成立

其余核对通过：界面英文与词条一致，功能在更新日志范围内，`lib/`、`tools/` 与 0.1.22 相同，62 条音效线索，成片 60.000 秒、1080p60、-14.0 LUFS。
