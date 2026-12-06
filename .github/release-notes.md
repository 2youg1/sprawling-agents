sprawling <!-- xtask:begin workspace_version -->0.19.3<!-- xtask:end --> 修复了 Mei 因模型调用不支持的工具或传入无效 Python 参数而中断当前轮次的问题。Mei 会拒绝整批调用，向模型说明如何重试，并保留 Python 解释器的已有状态。Calyx 会把被拒绝响应的用量计入会话总量。

Wire 协议版本为 84，账本格式为 2。Kasanagi 0.19.3 候选制品留在 GitHub Actions，等待 A1–A9 验收和独立安全审阅。

---

sprawling 0.19.3 keeps the current Mei turn running when the model calls an unsupported tool or sends invalid Python arguments. Mei rejects the entire batch, tells the model how to retry, and preserves the existing Python interpreter state. Calyx includes usage from discarded responses in the session total.

The wire protocol is version 84 and the ledger format is 2. Kasanagi 0.19.3 candidates remain in GitHub Actions pending A1–A9 acceptance and an independent security review.
