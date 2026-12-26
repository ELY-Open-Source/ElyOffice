# R30.60 修复（编号 bo）第 1 轮：FAIL

审查者：Lody reviewer，2026-12-26T09:12Z，提交 01d2d6b2，只读，未编译、未跑测试。bn 第 3 轮的三处均已修正，没有发现新增的溢出或除零。两处：

1. 产品错误，本轮分出两个时刻后引入：`apps/ely-show/src/preview/timeline.rs:203–219、236–248、464–466、500–501`，`apps/ely-show/src/slideshow/steps.rs:64–67、87–89`。同一对象两次点击：第一次淡出 1 秒、重复 0.5 次，第二次淡入 0.25 秒。预览把点击当作“上一动画之后”，淡入从 0.5 秒起，最终隐藏；放映的 `click_at` 用 `length`，等整轮播完，最终可见。
2. 记录写宽：`tasks/TASKS.md` 写“其后的效果由 sd 按次数乘时长排”，只对普通容器成立。错峰的容器由 `calculateIterateDuration`（`CustomAnimationEffect.cxx:623–642`）重算总时长，没有再乘次数。应用自行计算错峰的总时长可以保留。
