FAIL

R30.90 待办“R30.47 审 r3 的两处与同类一处”，第 1 轮，范围 7b45d5c0，2026-12-25。只读，未编译、未跑测试。

1. `patches/libreoffice/0256-sw-formulas-by-their-place.patch`、`0257-math-a-too-deep-formula-leaves-the-object-usable.patch`：已保存、没有改动的文档里，对公式执行超深的 `formula set`，被拒后写回原文会经 `SmDocShell::SetText` 的 `SetModified()` 把公式对象标为已修改；`SfxObjectShell::IsModified` 把运行中的嵌入对象计入整个文档。命令行说没有改动，内核却可能判文档已修改。现有测试先插入公式，没有查干净的文档。是否触发保存提示未实测。

复核无误：深度计数清零；提前 `Prepare`（`DoTable()` 正常返回必建公式树，重复调用会重置字体标志）；异常时恢复修改开关；未查出其他可稳定触发、越过现有异常处理的路径。
