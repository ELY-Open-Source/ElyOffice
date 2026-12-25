FAIL

R30.47 的公式命令行，第 3 轮（末轮），范围 12db31a8（整项 486e44b8、3d860d8a、12db31a8），2026-12-25。只读，未编译、未跑测试。

1. `patches/libreoffice/0256-sw-formulas-by-their-place.patch`：解析抛异常时跳过 `SmDocShell::SetText` 里对 `EnableSetModified` 的恢复，换回原文时读到的开关已关，此后该公式对象不再报告修改；Writer 淘汰对象缓存时按此标记决定是否保存，后续改写有丢失的路径。淘汰后的结果未实测。
2. 同上：`starmath/source/parse5.cxx` 在循环里手动累加 `m_nParseDepth`，异常绕过末尾的恢复，`DepthProtect` 构造时抛出也不析构，下一次解析不清零；很长的连加式触发上限后，后续正常公式可能继续被拒，原文恢复也可能失败而命令行报没有改动。花括号的用例没有覆盖。未实测。

复核无误：分节定位；上外间距以与内核自己对齐的结果相同为口径，撤回上轮该项；`StartAllAction` 的位置；命令行区分明确拒绝与通信错误。
