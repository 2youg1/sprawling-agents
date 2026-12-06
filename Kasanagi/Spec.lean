-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.
-- Copyright (c) 2026 2youg1 and the sprawling contributors

import Kasanagi.spec.Capability
import Kasanagi.spec.Group
import Kasanagi.spec.Relay
import Kasanagi.spec.ProjectStore
import Kasanagi.spec.Memory
import Kasanagi.spec.Legacy
import Kasanagi.spec.Identity
import Kasanagi.spec.Publication
import Kasanagi.spec.Stdio

/-! # Kasanagi · 本地 Project 授权

## 1 需求分解

成员在一个 Project 的段落边预览并确认发表。离线等待期间，页的读者可能改变。
可信服务在记账时核对当前授权，已确认的同一请求最多产生一条发表记录。
面向人的入口是 GPUI，面向 Agent 的入口是 stdio MCP。

## 2 验收标准

两个 Project 的设备公钥独立；持有另一个设备、正文或受众的请求无法代签。
第三位成员可读公共页，仅两人可读的页有独立受众。
MCP 客户端用真实子进程协商并得到当前可用的工具集合。

## 3 假设

本地拥有可变授权状态的调用方及它核对过的设备可信。系统随机源和 AWS-LC
实现密码学原语。调用方提供可信时间。恢复写权限需要在 Project 归档之外取得当前检查点。

## 4 现状

SQLCipher 分 Project 保存设备密钥、内容、授权与投递记录。GPUI 与本地 MCP 会话经过同一持久服务。
OpenMLS 读者群组处理成员时期，配置的 HTTP/3 服务接收密文。平台保管和外部模型的实际出口仍需逐部署验证。

## 5 权威信源

仓库根的 `threat-model.md` 维护资产与 B23–B33 的放行范围。
MCP 的协议版本及握手约定位于 `Kasanagi/spec/Stdio.lean`。

## 6 命名

Project 是授权边界。签名键属于该 Project 中的一台设备。
产品目录与 crate 拼作 Kasanagi / kasanagi，进程入口沿用 kusanagi。

## 7 模块边界

`Identity` 管理密钥与签名域，`Publication` 拥有当前策略和幂等记录，
`ProjectStore` 管事务与恢复，`Group` 管读者密钥，`Capability` 管 Agent 授权。
`Stdio` 约束 MCP 协议和本地连接，`Legacy` 约束旧资料导入。

## 8 接口先行

各导入部分给出各自可见的输入、状态变化与拒绝条件。
外部 MCP 消息不可构造本地服务的设备或发表授权。

## 9 工作流

本地可信调用方建立 Project，核对设备，指定页和读者，预览并确认一版正文。
消费时检查当前状态，再记录结果。恢复旧资料后必须验证当前授权才能产生新的披露。

## 10 实现逻辑

身份部分约定签名输入的域，发表部分约定读者变化与消费，stdio 部分约定会话状态。
进程内的认证与记账受单个可变授权服务的所有权约束。

## 11 边界枚举

跨 Project、换设备、正文和锚点变更、读者变更、到期及重复消费通过本地服务检查。
未初始化、未知工具和 EOF 通过 stdio 入口检查。

## 12 错误处理

签名或策略不符时保留已有授权状态。stdio 协议拒绝和工具拒绝分别以协商的
JSON-RPC 形式表示。未持有可验证 grant 的 MCP 客户端看到空工具集合。

## 13 依赖选择

系统熵与 Ed25519 使用工作区锁定的 AWS-LC。内部正文绑定使用 BLAKE3。
serde 与 serde_json 负责 stdio 线格式。产品依赖由 `Kasanagi/Cargo.toml` 管理。

## 14 固定值

签名域、stdio 协议修订与输入上界的依据分别由 Identity 与 Stdio 定义。
具备代表性的外部流量测量和复核是网络隐私声明的前提。

## 15 影响面

Project 的成员变化影响该服务核对的待发请求。信任边界位于进程内部。
GPUI 与获准的 Agent 通过本地授权服务访问 Project。

## 16 测试与约束

`cargo test --locked -p kasanagi` 检查本地授权与 stdio 读写器。发行包的真实进程由
`Kasanagi/release/package.py` 安装后检验握手、工具发现与 EOF。
正式分发仍核对原始通过报告。本轮版本号、对应本地锁定版本、发行文档和 RefRain 样式变更可沿用该结论；
现有 registry 依赖版本或桌面视图外观变更由维护者在发行 PR 核对适用性，结论钉到审核过的源码。
改到授权、擦除、迁移或打包逻辑时需要新的证据。具体复用范围见 `docs/maintain/kasanagi-release.md`，
本轮依赖公告检查、构建、测试与安装检查仍须通过。
`lake build Kasanagi.Spec` 检查核心规格。GPUI 交互模型位于 `Kasanagi/desktop/Spec.lean`；
各运行环境与观测条件的证据见 Project 数据流文档。

## 17 文档关系

`docs/ARCHITECTURE.md` 注册 crate 的依赖边，`architecture.toml` 登记模块。
`docs/kasanagi-data-flow.md` 将 Project 的实际数据流和候选组件对应到根威胁模型。
-/
