> **sprawling <!-- xtask:begin workspace_version -->0.19.0<!-- xtask:end -->** 将 Wire 从 83 升到 84。升级前请停止城市并验证备份可以恢复，更新主机后请重载打开的 RefRain 标签页。
>
> Wire moves from 83 to 84. Stop the city and verify a restorable backup before upgrading, then reload open RefRain tabs after updating the host.

---

欢迎来到 sprawling v0.19.0！

上一版我把 RefRain 当成阅读器来打磨。这一版想把从一份文件开始的工作继续做下去。你可以先登记本地文件夹，直接读 PDF 或改 Markdown，等到需要模型时再打开会话。文件和会话都可以切换，所以读写结果也得跟着各自的文件版本和会话走。切回一个房间，Calyx 能找回正在运行的任务。历史记录补拉时，RefRain 可以继续收实时输出。这些变化让读到一半、跑到一半的工作还有地方接着做。

Kasanagi 是这次变化最大的一块。我希望几个人能围绕同一份计划讨论，也能把其中一段交给各自的 Agent。Project 里的边注有来源段落和版本。读者是谁，Agent 能拿到什么，结果要给谁，分别在各自的步骤里核对。第一次用，可以在本地对一个段落下任务，再把审过的报告发给另一台设备。多人工作可以从一个共同的 Git 提交出发，两位成员各跑一条任务链，最后把回执、补丁和合并后的测试交到同一个审查流程里。

因此这次重新整理了 Getting Started 和 Operating。城市指南从安装接到首次读写、派发、审查和恢复。Kasanagi 单独写了从安装、部署到使用的全流程，依次讨论 Agent 控制、群组讨论、项目管理与软件工厂，以及团队怎样一起运营。Mei 继续做一个可单独启动的 Python Worker，Calyx 继续给它和城市提供终端入口。

---

**In English / 英文版**

Welcome to sprawling v0.19.0!

In the last release I started working on RefRain as a reader. This time I wanted to carry work that starts in a file a little further. Register a local folder and start reading a PDF or editing Markdown. Open a session when you need a model. Files and sessions can both change while work is underway, so a save or a reply has to reach the version or conversation it belongs to. Calyx can find a running task again when you return to its room. RefRain can receive live output while it catches up on older records. In either place you can come back to work already in progress.

Kasanagi is the biggest change this time. I want a few people to be able to discuss the same plan and hand a particular passage to their own Agents. A Project note has a source paragraph and version. There are separate reviews for who can read it, what an Agent can receive and who can see the result. For a first run, give a local Agent one passage and send the reviewed report to a second device. A team can start at one Git commit, run two task chains independently, then bring the receipts, patches and combined test results into one review.

Getting Started and Operating now follow that work from the beginning. The city guides go from installation through the first edit, dispatch, review and recovery. Kasanagi has a separate install and deployment walkthrough for Agent control, group discussion, a software factory and team operation. Mei remains a Python worker that can start on its own. Calyx supplies the terminal entry points for Mei and the city.

---

**下载和使用边界 / Downloads and limitations**

Sprawling 和 Mei 各构建 Windows x64、macOS arm64 和 Linux x64 musl 归档。Mei 生成的 Python 在宿主机以当前账户权限运行，请用可丢弃的项目副本。Kasanagi 的桌面、npm 和 crates.io 制品经过独立验收后分发。

Sprawling and Mei each build archives for Windows x64, macOS arm64 and Linux x64 musl. Mei runs generated Python with the current account's permissions. Use a disposable project copy. Kasanagi's desktop, npm and crates.io artifacts follow its separate release acceptance.
