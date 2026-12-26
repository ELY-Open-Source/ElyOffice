# R30.60 修复（编号 bo）第 2 轮：FAIL

审查者：Lody reviewer，2026-12-26T09:25Z，提交 ea7d9adc，只读，未编译、未跑测试。上轮两处均已改到。两处：

1. 产品错误：`apps/ely-show/src/preview/timeline.rs:204–213、239–240`，`apps/ely-show/src/slideshow/steps.rs:64–67、87–89`。ODP 可带负的 `smil:begin`（`animationimport.cxx:146–158、321–323、569–573`）。依次为：A 点击淡出 1 秒、重复 0.5 次；B 点击淡入 0.1 秒、延迟 −0.25 秒；A 在上一动画之后淡入 0.25 秒。预览里第二次点击从 1 秒起，“之后”却从 0.85 秒起，A 最终隐藏；放映逐组排期，A 最终可见。
2. 记录写宽：`tasks/TASKS.md:4286` 写错峰又重复时“内核的‘之后’只等一轮”。`CustomAnimationEffect.cxx:623–642` 用的是重算后的估计时长，没有乘次数；它可能比真正的一轮短，甚至早于首个单元的开始。
