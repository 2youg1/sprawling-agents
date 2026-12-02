# sprawling <!-- xtask:begin workspace_version -->0.19.0<!-- xtask:end -->

这一版把第一次使用拆成两条路。想读写文件，可以先在 RefRain 登记本机目录，打开 Markdown 或 PDF。想让 Agent 做项目，可以接入模型或 ACP Agent，从指定 Git 提交开始，在运行、审查和发布分支之间追溯同一份结果。

- **Sprawling** 并行恢复多个房间的历史，实时记录与历史补拉可以同时到达。切回房间时，Calyx 能找回仍在运行的任务。
- **RefRain** 切换工作区时按选中的文件版本处理延迟读写。新增的 Markdown 控件、PDF 夜间模式与书本视图改进和 11 套配色，都可以在日常读写中使用。
- **Mei 与 Calyx** 的指南分别给出独立的无头 Worker、ACP 委派与交互终端入口。
- **Kasanagi** 的 Project 版带来版本化段落、固定读者的加密边注与本地授权的 Agent 交接。新指南从源码或发布包安装写到中继部署，覆盖 Agent 控制、小组讨论、软件工厂和团队运营。桌面制品、npm 与 crates.io 的实际发布以 Kasanagi 独立验收为准。

**升级。** Wire 从 83 升到 84。先停止城市、导出并验证一份可恢复的备份。更新主机后刷新已打开的 RefRain 标签页，再确认当前工作区和会话。

---

# sprawling 0.19.0

Start in RefRain with a local Markdown or PDF file, or connect a model or ACP agent and give a project its first task. The beginner guide now follows both paths. To work with an existing repository, register a specific commit and trace the resulting changes through the run, review and contribution branch.

- **Sprawling** shares recovery reads across rooms and delivers live records during history catch-up. Calyx finds running work when you switch back to its room.
- **RefRain** applies delayed file operations to the selected workspace and version. The release improves Markdown controls, PDF night mode and book view, and adds eleven colour themes.
- **Mei and Calyx** now document the headless worker, ACP delegation and interactive terminal entry points.
- **Kasanagi** introduces versioned Project passages, encrypted notes for fixed audiences and locally authorized Agent handoffs. Its guide covers installation and relay deployment through four workflows. The desktop artifacts and registry packages follow Kasanagi's separate release acceptance.

**Upgrading.** Wire moves from 83 to 84. Stop the city and verify a restorable backup before upgrading, then reload open RefRain tabs and confirm the workspace and session.
