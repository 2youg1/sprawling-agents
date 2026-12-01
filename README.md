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

Suppose you're preparing a release and want to find broken links in the guides. Ask for a report that gives the file, line and missing target for each link. Three parts of the city handle that request.

| Role | Who does it | What happens to the task |
|---|---|---|
| Coordinate the project | The Mayor (`hall/mayor`) | Reads the project roadmap and handoff, splits the goal into work for each building and records the plan in `Roadmap.md`. |
| Dispatch the work | The city host | Once you set a building's standing goal, the host dispatches work to its rooms. You set write boundaries and review rules in the building's `RULES.toml`. |
| Carry out a task | A resident in a room | A resident checks the links and reports what it found. You can use a native resident or seat Mei in the room as an ACP agent. |

When you come back, open `Handoff.md` to see where the next session should start. If a fix landed, trace its Git commit back to the run and its review evidence. The city's hash-chained Ledger can be verified and replayed offline.

For a single task, you can also give the same brief directly to Mei from a terminal or your existing agent. [Try the link check with Mei](Mei/README.md#quick-start).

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

3. In the browser, connect a model provider, select a model for `main`, and give the Mayor a first task.

The terminal starts as the quiet host. Press Esc to enter the CLI, then type `/web` to reopen the page and return to the quiet host, or `/quit` to stop the city. For standalone installers and prebuilt archives, see the [installation and release verification guide](docs/start/getting-started.md#1-install).

<a name="projects"></a>

## Project map

| Project | What you can do |
|---|---|
| [Sprawling](Sprawling/README.md) | Run a team of agents, then trace a Git commit back to the run and its review. |
| [RefRain](RefRain/README.md) | Write Markdown, read PDFs, and take over an agent session or inspect Git changes in the same browser workspace. |
| [Calyx](Calyx/README.md) | Stay in the terminal: read long output with the input still in reach. |
| [Mei](Mei/README.md) | Use one persistent Python tool, bring your own tooling, or run Mei as an ACP worker. |
| [Kasanagi](Kasanagi/README.md) | Planned cross-machine collaboration, not yet shipped in this repository. |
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
