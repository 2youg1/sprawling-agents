sprawling <!-- xtask:begin workspace_version -->0.19.2<!-- xtask:end --> 让 Mei 在恢复会话时沿用网关会话标识和已记录的工具链版本。支持会话亲和性的网关可以继续使用同一个上游账号，终端中的 `/usage` 可以查看提供商返回的完整用量。Mei 可以为过旧的默认 Bun 和 Cargo 安装私有版本，同时保留项目锁定的版本和显式指定的 Rustup 工具链。

Wire 协议版本仍为 84，账本格式仍为 2。Kasanagi 0.19.2 候选制品留在 GitHub Actions，等待 A1–A9 验收和独立安全审阅。

---

sprawling 0.19.2 preserves Mei's gateway session identifier and recorded toolchain versions when a session resumes. Gateways that support session affinity can keep using the same upstream account, and `/usage` shows the provider's full usage report in the terminal. Mei can prepare private replacements for outdated default Bun and Cargo installations while honoring project pins and explicit Rustup selections.

The wire protocol stays at version 84 and the ledger stays at format 2. Kasanagi 0.19.2 candidates remain in GitHub Actions pending A1–A9 acceptance and an independent security review.
