# *Sprawling* 🏙️

Sprawling is a local workspace for a team of agents. Each project has a building, agents work in rooms, and their prompts and handoffs live in plain files you can edit.

<p><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a></p>

<p>
  <a href="https://crates.io/crates/sprawling"><img src="https://img.shields.io/crates/v/sprawling?color=9f5f37&amp;labelColor=3d444d&amp;style=flat-square" alt="crates.io"></a>
  <a href="https://www.npmjs.com/package/sprawling"><img src="https://img.shields.io/static/v1?label=npm&amp;message=sprawling&amp;color=a45953&amp;labelColor=3d444d&amp;style=flat-square" alt="npm"></a>
  <a href="https://docs.rs/sprawling"><img src="https://img.shields.io/docsrs/sprawling?label=docs.rs&amp;style=flat-square&amp;labelColor=3d444d" alt="docs.rs"></a> ·
  <a href="https://zread.ai/2youg1/sprawling-agents"><img src="https://img.shields.io/static/v1?label=Ask&amp;message=Zread&amp;color=00837e&amp;labelColor=3d444d&amp;style=flat-square" alt="Ask Zread"></a>
  <a href="https://deepwiki.com/2youg1/sprawling-agents"><img src="https://img.shields.io/static/v1?label=Ask&amp;message=DeepWiki&amp;color=3877a8&amp;labelColor=3d444d&amp;style=flat-square" alt="Ask DeepWiki"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/2youg1/sprawling-agents?color=6f6f6f&amp;labelColor=3d444d&amp;style=flat-square" alt="License"></a>
  <a href="https://github.com/2youg1/sprawling-agents/releases"><img src="https://img.shields.io/github/v/release/2youg1/sprawling-agents?include_prereleases&amp;style=flat-square&amp;labelColor=3d444d&amp;color=6f6f6f" alt="Release"></a>
</p>

<a name="what-it-does"></a>

## What you can do

For a release, ask the Mayor to plan a check of the links in your guides. Set the project building's goal and write boundaries, then give a room the task of reporting each broken link with its file, line and missing target. A native resident can do the work, or you can seat Mei in the room through ACP. [Try the same check with Mei](Mei/README.md#quick-start).

When you return to the project, `Roadmap.md` holds the plan and `Handoff.md` tells the next session where to start. For a fix that landed, you can trace its Git commit back to the run and its review evidence. The city's hash-chained Ledger can be verified and replayed offline.

This source tree is at <!-- xtask:begin workspace_version -->0.18.3<!-- xtask:end -->.

<p align="center">
  <a href="docs/images/city-overview.webp"><img alt="A demo city overview with City Hall, two project buildings and completed runs" src="docs/images/city-overview.webp" width="100%"></a>
  <br><sub>The city overview follows work across two demo projects.</sub>
</p>

## Quick start

1. Install Sprawling with Bun.

   ```sh
   bun install --global sprawling@latest
   ```

2. Open a new terminal and start your first city. If `sprawling` is not found, run `bun pm bin --global` and add the reported directory to `PATH`.

   ```sh
   sprawling up ./cities/first
   ```

3. Choose what to open in RefRain. To read or write, skip model setup, choose **Add workspace**, and open a Markdown or PDF file from that folder. To work with agents, connect a model provider, select a model for `main`, and give the Mayor a task.

The terminal starts as the quiet host. Press Esc to enter the CLI, then type `/web` to reopen the page and return to the quiet host, or `/quit` to stop the city. For standalone installers and prebuilt archives, see the [installation and release verification guide](docs/start/getting-started.md#1-install).

## How a team would work together through Kasanagi

The goal for Kasanagi is to let you and your teammates bring your personal Coordinators into the same discussion. Yours might be your own Mayor or another always-on agent. It remembers your earlier decisions and why you made them. The Coordinators can compare notes with each other and pass the work the team agrees on to a project.

```mermaid
flowchart TD
    subgraph conversation["Team discussion in Kasanagi (planned)"]
        people["You and your teammates"] <--> coordinators["Your personal Coordinators"]
    end
    coordinators -->|Agreed goal| project["Orchestrator / Designer · e.g. Sprawling"]
    project -->|Tasks as needed| workers["Workers / Implementers · e.g. Mei or other subagents"]
```

Suppose the team agrees to ship the English and Chinese guides together. The Coordinators carry that decision out of the discussion. An Orchestrator such as Sprawling works directly in the project files to record what must ship and how to check it. When a link check is needed, it calls a Worker such as Mei for that task. This repository already ships the local city and the Mei worker. The [Kasanagi desktop](Kasanagi/README.md) supports versioned passages, restricted margin notes and locally authorized Agent tasks.

<a name="projects"></a>

## Project map

| Project | What you can do |
|---|---|
| [Sprawling](Sprawling/README.md) | Give rooms work in parallel, inspect how residents coordinate, and replay the city's history. |
| [RefRain](RefRain/README.md) | Write Markdown, read PDFs, and take over an agent session or inspect Git changes in the same browser workspace. |
| [Calyx](Calyx/README.md) | Give a room a task from the terminal, interrupt its run, or open the same city in RefRain. |
| [Mei](Mei/README.md) | Use one persistent Python tool, bring your own tooling, or run Mei as an ACP worker. |
| [Kasanagi](Kasanagi/README.md) | Discuss a project, share encrypted notes with selected readers, and review tasks returned by an authorized agent. |
| [Tools](Tools/README.md) | Check, replay, measure and package the projects without shipping the development tools. |

## Documentation

[Documentation index](docs/README.md) · [Documentation for models](LLM.md)

### Use and extend Sprawling

- [Getting started](docs/start/getting-started.md) · [简体中文](docs/start/getting-started.zh-CN.md)
- [Operating a city](docs/operate/operating.md)
- [Integrating tools and agents](docs/integrate/integrations.md) · [CLI and wire reference](docs/wire.md)

### Contribute

- [Architecture](docs/ARCHITECTURE.md) · [Contribution guide](docs/CONTRIBUTING.md) · [Repository agent instructions](AGENTS.md)

<a name="sources-and-credits"></a>

## Releases and project information

- [Release history](docs/CHANGELOG.md)
- <a name="code-signing-policy"></a> [Release verification and code signing](docs/start/getting-started.md#select-and-verify-a-version)
- [Security reporting](docs/SECURITY.md) · [Credits and licences](docs/third-party.md)
- <a name="why-i-built-this"></a> [Project background](Sprawling/background.md)
