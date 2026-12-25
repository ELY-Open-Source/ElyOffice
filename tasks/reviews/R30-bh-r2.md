FAIL

R30.47 的公式命令行，第 2 轮，范围 3d860d8a（整项 486e44b8 加 3d860d8a），2026-12-25。只读，未编译、未跑测试。

1. `patches/libreoffice/0256-sw-formulas-by-their-place.patch`：公式嵌套超过 StarMath 的解析深度时抛 `std::range_error`，`formula set` 绕过原文恢复与 `EndAllAction()`，也没有撤销记录；异常是否使 worker 退出未实测。
2. 同上：随文公式带上外间距时，改写后的基线比文字低一个上外间距；本轮去掉了上一版的 `GetUpper()`，样本都没有上外间距。
3. 同上与 `docs/help.md`：命中段在正文分节内时，`--after` 上溯到正文直属节点，插到整个节之后，与帮助写的“首匹配段后”不符；图片与表格共用此定位。

复核无误：普通删除再撤销时框仍有效；`GetBodyTexts` 搬动前后一致；`UndoGuard` 次序、同锚点次序、选区与不留修订的说明都与实现相符。
