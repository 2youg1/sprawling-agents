> **sprawling <!-- xtask:begin workspace_version -->0.19.0<!-- xtask:end -->** 将 Wire 从 83 升到 84。升级前请停止城市并验证备份可以恢复，更新主机后请重载打开的 RefRain 标签页。
>
> Wire moves from 83 to 84. Stop the city and verify a restorable backup before upgrading, then reload open RefRain tabs after updating the host.

---

欢迎来到 sprawling v0.19.0 CORRESPONDENCE（往来）！

上一版我把 RefRain 当成阅读器来打磨。这一版想把从一份文件开始的工作继续做下去。你可以先登记本地文件夹，直接读 PDF 或改 Markdown，等到需要模型时再打开会话。文件和会话都可以切换，所以读写结果也得跟着各自的文件版本和会话走。切回一个房间，Calyx 能找回正在运行的任务。历史记录补拉时，RefRain 可以继续收实时输出。这些变化让读到一半、跑到一半的工作还有地方接着做。

Kasanagi 是这次变化最大的一块。我希望几个人能围绕同一份计划讨论，也能把其中一段交给各自的 Agent。Project 里的边注有来源段落和版本。读者是谁，Agent 能拿到什么，结果要给谁，分别在各自的步骤里核对。第一次用，可以在本地对一个段落下任务，再把审过的报告发给另一台设备。多人工作可以从一个共同的 Git 提交出发，两位成员各跑一条任务链，最后把回执、补丁和合并后的测试交到同一个审查流程里。

[README 里的团队协作图](https://github.com/2youg1/sprawling-agents)画了我想要的三种 Agent 角色。每个人都可以带上自己的 Coordinator。它最熟悉你，记得你过去做过哪些决定、为什么这么选。它用这些背景问清楚你真正要解决的问题、哪些约束要守住、看到什么结果才算满意。它再带着团队商定的目标去找熟悉项目的 Orchestrator / Designer，例如 Sprawling，请对方提出方案和验收标准。如果设计碰到需要用户决定的取舍，Coordinator 就把这个具体问题带回讨论。

Designer 要读项目的结构、历史决定和备选方案，掌握的信息自然比完成单项任务所需的多。它派活时要做一次筛选，让 Worker / Implementer（例如 Mei）从一开始就知道任务边界、要交出的东西、怎样验收，并拿到完成这项工作必需的材料和约束。团队讨论的来龙去脉和已经排除的方案留在需要它们的地方。这样 Worker 可以把上下文用在会影响这次交付的细节上，尽可能提高一次做对的概率。

沿用图里的例子，团队商定中英文指南一起发版。Designer 可以把其中一项写成「核对两份指南中的相对链接，交回检查过的文件清单，并按文件和行号列出失效项」。Worker 带着结果回来，Designer 按派发时定下的标准验收，Coordinator 再确认整个交付有没有满足团队谈妥的要求。如果只漏查了一份指南，就可以补查这一项。如果团队对「一起发」的理解有分歧，问题就回到讨论里。图里的团队流程仍在规划中。现在已经可以在本地运行 Sprawling，再把任务交给 Mei。

因此这次重新整理了 Getting Started 和 Operating。城市指南从安装接到首次读写、派发、审查和恢复。Kasanagi 单独写了从安装、部署到使用的全流程，依次讨论 Agent 控制、群组讨论、项目管理与软件工厂，以及团队怎样一起运营。Mei 继续做一个可单独启动的 Python Worker，Calyx 继续给它和城市提供终端入口。

---

**In English / 英文版**

Welcome to sprawling v0.19.0 CORRESPONDENCE!

In the last release I started working on RefRain as a reader. This time I wanted to carry work that starts in a file a little further. Register a local folder and start reading a PDF or editing Markdown. Open a session when you need a model. Files and sessions can both change while work is underway, so a save or a reply has to reach the version or conversation it belongs to. Calyx can find a running task again when you return to its room. RefRain can receive live output while it catches up on older records. In either place you can come back to work already in progress.

Kasanagi is the biggest change this time. I want a few people to be able to discuss the same plan and hand a particular passage to their own Agents. A Project note has a source paragraph and version. There are separate reviews for who can read it, what an Agent can receive and who can see the result. For a first run, give a local Agent one passage and send the reviewed report to a second device. A team can start at one Git commit, run two task chains independently, then bring the receipts, patches and combined test results into one review.

[The team workflow in the README](https://github.com/2youg1/sprawling-agents) shows the three Agent roles I have in mind. Each person can bring their own Coordinator. It knows the most about you, including decisions you made before and why. It uses that context to clarify the problem you want solved, the constraints that matter, and what you would consider a satisfactory result. It brings the goal the team agreed on to an Orchestrator / Designer that knows the project, such as Sprawling, and asks it to propose a design and acceptance criteria. When the design turns up a trade-off that calls for a user decision, the Coordinator brings that specific question back to the discussion.

The Designer needs to read the project's structure, earlier decisions, and alternatives. That gives it more context than any one task needs. When it delegates, it gives a Worker / Implementer such as Mei the task boundaries, deliverable, and acceptance criteria up front, along with the material and constraints the task requires. The history of the team discussion and the alternatives already ruled out stay with the roles that need them. This lets the Worker spend its context on details that can change the result, giving it a better chance of getting the task right on the first attempt.

Take the README's example of shipping the English and Chinese guides together. The Designer can assign one task to check the relative links in both guides, return the list of files checked, and report any broken links by file and line. The Worker returns that evidence, the Designer checks it against the original criteria, and the Coordinator confirms that the complete delivery meets what the team agreed to. If a guide was missed, only that check needs to be repeated. If the team meant different things by shipping together, the question goes back to the discussion. The full team workflow is planned. You can already run Sprawling locally and delegate work to Mei.

Getting Started and Operating now follow that work from the beginning. The city guides go from installation through the first edit, dispatch, review and recovery. Kasanagi has a separate install and deployment walkthrough for Agent control, group discussion, a software factory and team operation. Mei remains a Python worker that can start on its own. Calyx supplies the terminal entry points for Mei and the city.

---

**下载和使用边界 / Downloads and limitations**

Sprawling 和 Mei 各构建 Windows x64、macOS arm64 和 Linux x64 musl 归档。Mei 生成的 Python 在宿主机以当前账户权限运行，请用可丢弃的项目副本。Kasanagi 的桌面、npm 和 crates.io 制品未经过 A1–A9 正式验收或独立安全审阅；使用前请评估风险。

Sprawling and Mei each build archives for Windows x64, macOS arm64 and Linux x64 musl. Mei runs generated Python with the current account's permissions. Use a disposable project copy. Kasanagi's desktop, npm and crates.io artifacts have not passed A1–A9 formal acceptance or an independent security review; assess the risks before use.
