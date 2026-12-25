FAIL

R30.47 的公式命令行，第 1 轮，范围 6420ff01（未推送时重排，内容不变，现为 486e44b8），2026-12-25。只读，未编译、未跑测试。

1. `patches/libreoffice/0256-sw-formulas-by-their-place.patch`：改写当前选中的公式，删旧框时选区丢失。
2. 同上：同一段落锚点上的多个公式改写后换序，撤销也不恢复原序。
3. `apps/ely-doc/src/remote/formula.rs` 与补丁：`--after` 的预查用 `.uno:ElyBody` 的正文，内核按物理段落找，段落标记被修订删去时两者不同，会插不进或插错处。
4. 补丁：改写或插入失败后仍留下撤销记录，`Check::Undoable` 会报成功。
5. 补丁：带边框或内边距的旧公式，改写后尺寸与基线不对。
6. `apps/ely-doc/src/remote/formula.rs`：worker 断开等真实错误被改写成“没有插入”。
7. `docs/help.md`、`tasks/TASKS.md`：没写明修订开启时改写浮动公式的后果。
