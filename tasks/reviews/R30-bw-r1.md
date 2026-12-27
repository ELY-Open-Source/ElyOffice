# R30.82 Linux arm64 发布端（编号 bw）第 1 轮：FAIL

范围 `883a9121..b143daba`，2026-12-27T00:48Z。只读，未编译、未跑测试。

1. Linux x86_64 发布阻塞：`.github/workflows/publish.yml:47–49`、`scripts/upload.sh:62`、`packaging/source.sh:9–14`。换入新版 `upload.sh` 使标签检出有已暂存的改动，源码打包要求工作树干净，x86_64 Linux 必在签名前退出。`tests/scripts/ci-upload.sh:83–94` 用替身生成源码包，`workflows.py:181、201–202` 只核命令文本，均漏掉。
2. 发布续做仍按四端判断：`docs/standing.md:36`、`tasks/TASKS.md:4784、4892`，可能在 arm64 未上传时提前设为最新。
3. 发布前检查仍少一端：`docs/standing.md:43`、`scripts/README.md:34`，漏掉雷电芽衣的内核检查。
4. Windows 测试机器记录过时：`docs/standing.md:33`、`tasks/TASKS.md:4807` 仍指定已删除的 ExoRig 机器。

其余核对通过：两种 Linux 清单会相互拒绝，arm64 不上传源码包，官网缺资产时回退至 GitHub Releases。
