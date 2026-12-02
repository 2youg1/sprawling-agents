# Kasanagi

[English](README.md) · [安装、部署与操作](../docs/operate/kasanagi.zh-CN.md) · [仓库首页](../README.zh-CN.md)

Kasanagi 是讨论计划段落的原生桌面工作区。成员可以在原文旁写边注，核对段落版本、作者和读者后发表，也可以把选中的材料交给本地 Agent，审阅返还结果。

## 选择使用入口

| 要做什么 | 入口 |
|---|---|
| 打开 Project、参与讨论、发表边注 | 使用桌面。如果 Release 提供适用于本地的 ZIP，解压后把 `kasanagi-desktop` 与 `kusanagi` 保存在同一目录。也可以按下文从源码构建。 |
| 在 Linux 使用桌面启动的 MCP 会话 | 使用 `kusanagi` stdio 进程。Project 版本发布至注册表后，可通过 npm 包 `@kasanagi/cli` 或 Cargo crate `kasanagi` 安装这个无头命令。 |

安装前确认 Release 制品和注册表上的具体版本。独立 npm pre-alpha 用于读取该版本保留的数据。[发版与迁移说明](../docs/maintain/kasanagi-release.md)

## 打开 Project

在仓库根目录构建 stdio 进程和桌面。两个命令共用构建目录，桌面启动获准的 Agent 时可以找到同目录下的 MCP 程序。

```sh
cargo build --locked -p kasanagi --bin kusanagi
cargo run --locked --manifest-path Kasanagi/desktop/Cargo.toml --target-dir target
```

选择新的 Project 文件路径并设置口令。创建 Plan，打开议题页，选中段落即可写草稿。预览列出版本和读者；取消可返回编辑，确认发表后边注记入本地 Project。两台设备协作时，通过邀请流程加入，并用已有的可信渠道核对指纹。配置读者群组与中继后，即可向另一台设备投递。桌面运行需要图形环境。[桌面构建和使用说明](desktop/README.md)

运行 `kusanagi --help` 可查看桌面和 MCP 的上手说明。在 Linux 用 **Start local MCP session** 核对客户端和选中的段落。桌面向获准的子进程交付短时 broker 票据，该进程以空参数启动 `kusanagi`。独立启动时，工具列表为空。在 Linux 上，从桌面选中段落，核对正文、参与角色和可执行文件，再批准本地 Agent 任务。隔离环境内的 Worker 通过短时票据访问 broker。结果完成后，在页边打开审阅界面，将结果采纳为草稿，再核对读者和发表。[桌面操作](desktop/README.md) · [Sprawling 与 Mei 集成检验](probes/mcp/README.md)

团队可以为每个代码库建一个 Project，在已核对的 Git 段落上委派 Designer 和 Worker，再从逐级回执采纳结果。[团队编码工作流与实测](../docs/kasanagi-team-workflow.md)

## 运维与验证

每个 Project 的每台设备独立生成 Ed25519 密钥。SQLCipher 加密 Project 文件。持有口令可以打开本地缓存，共享操作还需要设备单独保管的当前检查点。OpenMLS 根据实际读者建立群组。成员可以配置 Sprawling 邮箱暂存密文，运维者为邮箱设置空间和保留期限。[部署和数据流](../docs/kasanagi-data-flow.md)

```sh
cargo test --locked -p kasanagi
lake build Kasanagi.Spec Kasanagi.desktop.Spec
cargo deny --locked check
```

正式 Release 为桌面、Cargo 和 npm 生成候选制品。实际发包依赖对应标签的验收记录及发布身份。独立 pre-alpha 的数据由受检迁移入口读入。[发版与迁移说明](../docs/maintain/kasanagi-release.md) · [威胁模型](../threat-model.md) · [旧版项目](https://github.com/2youg1/kusanagi)
