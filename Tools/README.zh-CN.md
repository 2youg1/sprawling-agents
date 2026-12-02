# Tools

[English](README.md) · [仓库首页](../README.zh-CN.md)

Tools 是维护者的工具台。它能列出 CI 门禁、重放确定性场景、分析性能样本和制作发布包，但不是用户运行城市的依赖。

## 快速上手

按[贡献指南](../docs/CONTRIBUTING.md#0-development-tools)配好工具链后，在仓库根目录运行：

```sh
cargo xtask gates --list
cargo test --locked -p xtask
just --list
```

只想知道一处改动该做哪些检查，从[验证指南](../docs/maintain/verification.md)开始。

## 检查、重放与打包

| 任务 | 命令或指南 |
|---|---|
| 检查一次改动 | 在仓库根目录用 `just verify-sources --base <base>` 选择受影响的源码检查。完整源码检查用 `just verify-sources --full --scope-base <base>`。[验证分级](../docs/maintain/verification.md) |
| 重放场景 | 使用测试指定的 `citysim` 场景或夹具。测吞吐时显式选择 `TP1` 的负载，检查记录的输出。[场景和负载命令](citysim/README.md) |
| 验证基准报告 | 构建 `sprawling-benchstat`，运行 `benchstat verify docs/benchmarks/<round>`。[数据目录与命令](benchstat/README.md) |
| 制作候选发布包 | `just package` 构建并打包 Sprawling。`just dist-mei` 构建 Mei 和 Calyx 的二进制。[发布工作流](../.github/workflows/release.yml)从带日期的发布标签构建并发布通过验证的制品。[Kasanagi 候选包与注册表检查](../docs/maintain/kasanagi-release.md) |

## 技术栈和目录

| 入口 | 用途 |
|---|---|
| [xtask](xtask/Spec.lean) | Rust 实现的门禁、构建与发布命令，通过 Cargo 启动。 |
| [citysim](citysim/Spec.lean) | 确定性城市场景与基准。 |
| [benchstat](benchstat/README.md) | Rust 基准数据分析器，校验并导出报告使用的数据。 |
| [fuzz](fuzz/README.md) | 地址、locator、Ledger 尾部、wire 帧、配置与 MCP 输出解析器的 cargo-fuzz 目标。源码验证图检查目标文件，nightly 工作流构建并运行这个独立工作区。 |
| [fixtures](fixtures/) | 测试使用的固定输入与预期结果。 |

`just` 汇总常用命令；Rust 和 Lean 的检查分工见[测试方法](../docs/maintain/testing.md)。发布边界、夹具归属与更细的源码入口见[英文说明](README.md)。

## 文档

[门禁参考](../docs/gates.md) · [验证指南](../docs/maintain/verification.md) · [性能基准方法](../docs/benchmarks/methodology.md) · [贡献指南](../docs/CONTRIBUTING.md)
