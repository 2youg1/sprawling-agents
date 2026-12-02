# 两位成员的 Project 编码试跑

两台独立登记的设备加入同一个 Project，核对同一 Git 提交后，分别委派 SKU 规范化和订单金额计算修复。第一位成员以真实 Codex app-server 做 Coordinator，第二位使用 Sprawling。Designer 启动两个独立的无头 Mei Worker。每个 Worker 在自己的临时检出中复现失败、修改代码并通过 2 项测试，再经 Designer 和 Coordinator 的回执交回补丁。将人工审阅后取回的两份补丁应用到第三份干净检出，4 项测试全部通过。试跑使用合成仓库与确定性本地模型响应。[复跑命令与 Harness 配置](../Kasanagi/probes/mcp/README.md)

Linux Release 桌面独立验证了 Git 版本和读者审阅、启动与停止任务、实时进度、两次逐级回传，以及成员采纳草稿并发表。桌面验收使用确定性角色程序；真实 Codex 和 Mei 的组合通过隔离测试环境运行。直接从桌面启动原版 Harness 仍需适配其启动参数、模型连接和临时检出。Claude Code 与 Grok Build 目前有配置参考，尚无实跑结果。[桌面验收](../Kasanagi/probes/desktop/acceptance.py)
