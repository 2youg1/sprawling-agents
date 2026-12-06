# Archetype:Mei

[English](README.md) · [简体中文](README.zh-CN.md)

Mei is a headless agent with one tool, `python`. Give it a task directly, or stay in your usual agent and let that agent hand Mei a working directory, a question and a definition of done.

The Rust core sends the task to a model through Magpie. Each Python call runs in order in the same interpreter for that run. The model can read a file, keep the parsed rows in a variable, then use them in the next call. It can invoke an installed CLI with `subprocess` or inspect a picture with `show_image(path)`. At the start of a new session, Mei automatically reads the workspace's top-level `AGENTS.md`, if present, and puts its instructions before your task in the first message. Instructions in an unfamiliar checkout can redirect the task and cause Mei to run Python under your account. Start from a disposable copy, read the file first, and keep only the project instructions you trust.

## Why I want a small worker

If my team decides to ship both language editions of a guide together, I want my Coordinator to remember why when we plan the next release. To check the links, Mei only needs the directory and an example of what a useful report looks like. Once Kasanagi connects the team, I want each of us to be able to bring our own Mayor or another always-on agent into that discussion. Our Coordinators would hand the decision to an Orchestrator / Designer such as Sprawling. It would design the change in the project files and bring in a Worker / Implementer such as Mei when a task is ready. [The planned collaboration model](../README.md#how-a-team-would-work-together-through-kasanagi).

That division shapes what goes into Mei. A release rule belongs in the project, where the next person or agent can read and change it. For a link check, Python can read the Markdown itself or invoke the checker the project already uses. If the team adopts a new checker, it can change the instructions in the repository and use the same worker. That's the predictability I want from a small harness.

The built-in system prompt and tool definition together measure 446 tokens in the documented `o200k_base` fixture. Workspace instructions, conversation history and provider additions are separate. [Read the prompt, schema and measurement](TOOL-CONTRACT.md).

> **Safety first:** Mei has no sandbox, permission prompts, or undo. Generated Python can read and write files, use the network, and run commands with the current account's authority. Use only disposable project copies and a separate, revocable API key with a spending limit. Never supply private data, important credentials, or the only copy of a project.

## Quick start

Open [Magpie](https://usemagpie.ai), select a model route, then install:

```sh
bun install --global @sprawling/mei@latest
```

In an empty, disposable directory, create a `README.md` with this single line. It points to a translation you haven't added yet.

```markdown
[简体中文](README.zh-CN.md)
```

Open a new terminal in that directory and run the check. If the shell cannot find `mei`, see [PATH setup under Install](#install).

```sh
mei -p "Use Python to check the local file links in README.md. For each missing file, print only source:line -> target. Leave the files unchanged."
```

The expected answer on stdout is `README.md:1 -> README.zh-CN.md`. A script can read that answer while the message log goes to stderr. With the Bun package, running `mei` by itself in a terminal opens [Calyx](../Calyx/README.md) for interactive work.

### Delegate the same check

Your agent can send the check over the Agent Client Protocol (ACP). Sprawling imports committed files from a Git repository. In the disposable directory from the quick start, commit the example first (Git needs a configured author name and email).

```sh
git init
git add -- README.md
git commit -m "Add link-check example"
```

Start a [local city](../README.md#quick-start), choose **new / import workspace**, enter the example repository's absolute path and name the building `docs`. Use the default minimal template. From a room in that building, open the ACP page, paste `mei --acp`, review the launch command and choose **add and use here**. This authorizes the city to launch Mei. During the run, Mei executes model-selected Python calls with the operating-system account's permissions, without prompting for each call. Use an account with access limited to the files and credentials the task needs.

Mei starts at the root of the run's working tree. Give the room the same task with `docs/README.md` as the input, and ask it to resolve links relative to that file. The expected result is `docs/README.md:1 -> README.zh-CN.md`. Open line 1 to verify it. The city dispatches the task and Magpie supplies Mei's model route. [ACP setup and supported operations](../docs/integrate/integrations.md#run-any-acp-agent-as-a-resident).

## Install

| Route | Command | What arrives |
|---|---|---|
| Bun | `bun install --global @sprawling/mei@latest` | The npm package carries the headless `mei` core and the Calyx face as `mei` and `calyx` commands. On a TTY, `mei` opens Calyx; `mei -p`, `mei --acp`, and pipes stay headless. `bunx @sprawling/mei` runs once without a global install. |
| [GitHub Releases](https://github.com/2youg1/sprawling-agents/releases) | Unpack the Mei archive for your platform. | The `mei` core and `calyx` are in the same directory. Run `calyx` directly for interactive use. |
| crates.io | `cargo install sprawling-mei --locked` | The headless `mei` core only. A TTY `mei` without `-p` refuses with `E_MEI_USAGE` and points here: the Calyx face is not on this route. Use Bun or a source build for interactive use. |

After a Bun global install, open a **new** terminal and run `mei` or `calyx`. The package `bin` field is enough: Bun links both names into its global bin without needing a lifecycle script. If the new shell cannot see them, run `bun pm bin --global`, then (session only):

```sh
export PATH="$(bun pm bin --global):$PATH"
```

Add that directory to the file your login shell reads so later terminals keep it. When Bun does run the package postinstall, it may also place wrappers in the bin directory under `~/.local` and print the same **Fix your PATH** block; if lifecycle scripts were skipped, the global-bin PATH fix above is still the path. Reinstall with the same Bun command; it refreshes the shim and platform binaries together. Do not omit optional dependencies: the platform package holds both binaries.

The published packages trail this tree until the next release. Build from source for the version in this repository.

### Which command to type

| How you installed | Interactive | Headless / CI |
|---|---|---|
| Bun `@sprawling/mei` | `mei` on a TTY (npm shim opens Calyx); `calyx` also works | `mei -p …`, `mei --acp`, or a pipe |
| Source build / release zip | `calyx` only | `mei -p …`, `mei --acp`, or a pipe |
| crates.io `sprawling-mei` | Headless core only | `mei -p …`, `mei --acp`, or a pipe |

Bun users only need to remember `mei`. The headless `mei` binary from source, a release zip, or crates.io never opens Calyx; run `calyx` from a build that includes `sprawling-calyx`.

### Update and uninstall

Mei has no self-updater. Install the version you want again through the same channel:

```sh
bun install --global @sprawling/mei@latest
# or
cargo install sprawling-mei --locked
```

To remove a Bun global install, uninstall the package and drop any leftover platform optional dependency for your OS:

```sh
bun remove --global @sprawling/mei
```

A crates.io install is removed with `cargo uninstall sprawling-mei`. For a source build, delete only the `mei` and `calyx` programs under `target/debug` (or `target/release`); leave the shared target tree. For a release zip, delete the unpacked `mei`/`calyx` files. None of these paths rewrite shell profiles.

## Build from source

### 1. Start Magpie

Install and open [Magpie](https://usemagpie.ai), add a provider, and configure the model routing you want. Keep it open on `127.0.0.1:3425`. Mei discovers the preferred route, context window, reasoning levels, actual model, and actual effort through the gateway. You do not need to copy a provider key or set `HARNESS_MODEL`.

### 2. Clone and build

Install the Rust toolchain and the Zig version pinned in [`Calyx/ffi/zig-version`](../Calyx/ffi/zig-version).

```sh
git clone https://github.com/2youg1/sprawling-agents.git
cd sprawling-agents
cargo build --locked -p sprawling-mei -p sprawling-calyx
```

The two programs are `target/debug/mei` and `target/debug/calyx` (`.exe` on Windows). Calyx finds the sibling Mei core automatically.

### 3. Open a workspace

Bash:

```sh
export PATH="$PWD/target/debug:$PATH"
mkdir -p /tmp/mei-playground
cd /tmp/mei-playground
calyx
```

Windows PowerShell:

```powershell
$env:PATH = "$PWD\target\debug;$env:PATH"
New-Item -ItemType Directory -Force "$HOME/mei-playground" | Out-Null
Set-Location "$HOME/mei-playground"
calyx
```

No model, gateway, or extra argument is required. Run `calyx` for the interactive face; `mei -p` and pipes stay headless. Non-interactive CI must use `mei -p` or a pipe so the process never waits on a Calyx face.

## Use one step at a time

### 1. Put the first task in `AGENTS.md`

For example, place `first.png` in the workspace and write:

```markdown
# Picture task

When the user says "start", call `python` exactly once and run
`show_image('first.png')`. Then describe the picture's background, shapes,
colours, and exact text. Do not use OCR, pixel statistics, or another model.
```

Mei injects the workspace root's regular `AGENTS.md` into the first message of each new session. Type only:

```text
start
```

The single Python call returns both the image and any printed text. PNG, JPEG, GIF, and WebP are accepted, up to 5 MiB per image before base64 encoding, at most two pictures per call, attached on that call's own thread; a third picture, or one attached from another thread or after the call ends, is refused with the reason in the tool result. This is visual input to the model, not a path or an image encoded as ordinary text.

### 2. Continue or switch sessions

| Keys | Effect |
|---|---|
| Text, Enter | Run one task |
| Shift+Enter | Insert a newline |
| `/new`, `/n` | Start a new JSONL session; the old file stays |
| `/resume`, `/r` | Resume the non-empty session you just left |
| `/resume path.jsonl`, `/r path.jsonl` | Resume a named complete log |
| `/e`, `/effect` | Choose a Magpie reasoning level for the next run |
| Esc | Clear a draft or interrupt the current run. Calyx stays open. |
| `/quit`, `/q` | Close the current Calyx session. |

Model routing stays in Magpie; there is no separate `/model` command.

### 3. Read the status line

The activity line uses soft waves while the model thinks and two strokes while Python runs. A check marks success, and an exclamation mark signals failure. Direct Kitty and Ghostty sessions render the strokes with transparency. Other terminals use line glyphs. Set `CALYX_REDUCED_MOTION=1` for still indicators.

The composer shows:

```text
step 2 · in 487 · high · actual-model
```

Before Magpie confirms a route, the model and effort are marked `req.`. `step` counts model responses over the session. `in` totals the session's input, cache creation and cache read tokens. With incomplete historic usage, `—` means unknown and `≥` shows the lower bound.

Use `/usage` to read the full usage JSON delivered by the gateway for each recorded response. It includes nested cache breakdowns and any response ID, model or service tier supplied by the gateway. The cache total includes only records with a comparable input total and cache-read count. You can inspect it while a task runs or after resuming the log.

### 4. Steer mid-task and close safely

While a run is working, submitting ordinary text does not interrupt the current tool call: the words go to that run's `MEI_STEER_PATH`, and Mei appends them to the latest tool_result text after the wave finishes (prefixed `user: `). Esc still stops only that run and its descendants; `/q` closes that Calyx. Esc on an idle face does nothing.

## Workspace, runtime and captures

When a new session starts, Mei reads only the workspace root's regular `AGENTS.md`, without following symbolic links or opening non-regular entries, and places it before the actual prompt in the first user message. The log freezes that opening. Later tasks and `/resume` neither reread nor backfill AGENTS, even when the file appears, changes or disappears; `/new` starts a fresh reading. Skills, MCP configuration and environment tools are not automatically exposed.

On the first start of a Mei version, doctor probes Python and uv and caches the complete environment. A valid Python/uv record skips repeated probes and network checks for those two programs. Doctor reuses a supported Python and installs the latest stable Python in its private directory when Python is missing, broken or end of life. Doctor installs uv when it is missing or broken. Python repair refreshes Mei's private uv first.

Installs stay in the per-user doctor directory and never replace system Python, modify the global PATH, edit shell profiles, or write the Windows Python registry. One complete uv+Python repair has a 900-second deadline. Doctor never updates Mei itself. `MEI_DOCTOR_DIR` overrides the per-user directory for isolation and tests.

Doctor checks installed stable Bun and Cargo dispatched by the default stable Rustup proxy when the template lists them. It prepares a private replacement when the installed release trails the latest stable release by at least 365 days. Bun pins in `.bun-version` and `packageManager` retain their selected version. Cargo consults Rustup for each invocation so project directories and explicit toolchains keep their own selection. A missing tool or a failed check leaves the local environment usable. A successful check is reused for 30 days while the Mei release, executable and observed version match. Temporary failures are retried after 24 hours. Set `MEI_DOCTOR_TOOLCHAINS=off` to use the tools already on PATH.

The Python tool description reports the Python version. The default system prompt reports uv, Bun and Cargo in its final `<toolchain>` block. To change that list, copy [MEI.md](src/MEI.md) and set `MEI_SYSTEM_PROMPT` to your copy. Edit the block to add notes or change the commands. For example, keep uv, use pnpm and Lake, and remove the Cargo entry.

```text
<toolchain>
uv {{version:uv}}
pnpm {{version:pnpm}}
Lake {{version:lake}}
</toolchain>
```

Mei runs each named command once with `--version` when a new session starts. It uses doctor's uv and finds the first executable candidate for each other command on PATH. A missing or failed probe appears as `unavailable`. Later requests and resumed sessions reuse the recorded system prompt, so a tool upgrade takes effect in the next new session.

A resumed session also reuses the recorded private Bun installation when it is available. If you pin Bun after opening that session, start a new session to apply the pin, or set `MEI_DOCTOR_TOOLCHAINS=off` to use the executable on PATH while resuming.

When Calyx opens a new session or resumes an older log, it saves the system prompt and the Magpie session ID with the first successful turn. If that attempt fails or is cancelled, the next attempt renders a fresh snapshot. Headless callers should save `mei.obs system_prompt` and `mei.obs session` with the successful turn's messages. The stable ID lets Magpie reuse its upstream-account affinity across Mei processes while the model can reuse the unchanged prefix.

Magpie and the upstream provider select the cache policy and lifetime for each model. Mei reports the usage received from the gateway, including any cache lifetime breakdown.

Every run owns a new capture directory. Small UTF-8 captures are inlined and reclaimed; large and non-UTF-8 captures are spilled with a full-capture path or lossless native-path expression. Interactive spilled paths belong to the session under `<session>.captures/<run>` and survive resume. Failed or cancelled interactive runs delete only the directory Calyx exclusively created for that run. Forced host crashes can leave orphan directories; no crash janitor is claimed.

## Process Face

| Channel | Contract |
|---|---|
| cwd | Caller's working directory is the workspace |
| `-p` / stdin | Prompt; without `-p`, stdin must be a non-terminal complete prompt |
| `--replay` (Calyx) | Optional JSONL for the interactive face |
| `--resume <jsonl>` | Optional complete message log |
| stdout | Final answer, no added newline |
| stderr | Message JSONL, `mei.obs` observations including the system snapshot, session ID and full usage, and structured diagnostics |
| cancel | Kill the process group |
| tool_result | Text and optional image blocks; text over 16 KiB or non-UTF-8 becomes a notice and full-capture path |

Resume preserves legacy tool names and string/array content, including image blocks. Python state is not restored. The provider and model must accept the preserved media.

| Variable | Meaning |
|---|---|
| `HARNESS_MODEL` | Optional explicit Magpie route; unset selects the catalog's preferred route |
| `ANTHROPIC_BASE_URL` | Default `http://127.0.0.1:3425`; Mei never listens |
| `ANTHROPIC_API_KEY` | Default `magpie` |
| `HARNESS_EXTRA` | One JSON object merged last; defaults request adaptive thinking and `high` effort; refuses `stream` / `tools` |
| `MEI_BIN` | Optional path Calyx uses to spawn the core; sibling and PATH resolution need no setting |
| `MEI_GATEWAY_COMPRESSION` | With automatic model selection, `auto` (default) probes marked remote Magpie catalogs anonymously. Use `1` to probe the configured gateway with its key, including shared catalogs and loopback tunnels. Use `0` for identity encoding. |
| `MEI_DOCTOR_DIR` | Optional isolated doctor cache and private runtime directory |
| `MEI_DOCTOR_TOOLCHAINS` | `off` disables optional Bun and Cargo maintenance |
| `MEI_SYSTEM_PROMPT` | Optional path to a user-edited UTF-8 system prompt template |
| `MEI_CAPTURE_DIR` | Internal per-run directory supplied by a face |
| `MEI_CAPTURE_CREATED` | Internal `1` marker proving Calyx created the empty capture directory |
| `MEI_STEER_PATH` | Face-supplied steer JSONL (one `{"text":"…"}` per line); absent means no steers |
| `SPRAWLING_PROGRAM_STATUS` | `never` disables OSC 7501 in the Calyx interactive face |

Calyx reports Program Status Protocol (OSC 7501) states: `working`, `done`, `error`, or `idle` after cancellation. Unsupported terminals ignore it. Headless `-p` and piped runs do not emit OSC 7501.

<a name="memory"></a>

## Performance

Mei 0.19.1 from `main` (`ef04d6d96`) and Pi 1.8.0 ran on the same Linux x86-64 host with a 4-vCPU quota and a 16 GiB memory limit. Each task starts a fresh headless process against the same scripted local model. Both run the same Python code. Mei reuses its Python guest and Pi invokes Python through Bash.

The stress test ran 40 interleaved rounds at 1, 4, and 8 concurrent tasks. Each implementation passed 1,560 tasks, for 364,000 tool round trips combined. The table shows P95 at eight-way concurrency, with 320 tasks per implementation for each row.

<!-- mei-pi:begin -->
| Consecutive calls per task | Task P95, Mei / Pi (s) | Tool round-trip P95, Mei / Pi (ms) |
| ---: | ---: | ---: |
| 50 | 1.17 / 4.65 | 7.73 / 107.69 |
| 100 | 1.27 / 8.19 | 6.59 / 101.44 |
| 200 | 1.78 / 15.82 | 8.22 / 102.89 |
<!-- mei-pi:end -->

A separate same-host comparison of Mei builds put the 200-call task P95 at **1.49 s** for 0.18.3 and **1.50 s** for 0.19.1 at eight-way concurrency. In a single-concurrency startup test after warm-up, resolving the default template's tool versions raised first-request P95 from **2.23 ms** with literal versions to **8.29 ms** with runtime probes, while sending identical system prompt text. The trace captured `uv --version` before the first request. That startup cost is paid once when Mei first renders the default system prompt for a session and is amortized across its tool calls. [Startup diagnosis and build comparison](../docs/benchmarks/mei-pi-main-ef04d6d/build-comparison.md)

In the separate three-call workload at eight-way concurrency, median active process-tree PSS was 52.45 MiB for Mei and 522.24 MiB for Pi. [Startup, resume, and memory report](../docs/benchmarks/mei-pi-main-ef04d6d/README.md)

The full stress report includes the concurrency matrix, distributions, intervals, and raw observations. Download the HTML to view the charts offline. [Stress report and test data](../docs/benchmarks/mei-pi-main-ef04d6d-stress/README.md) · [Offline HTML](../docs/benchmarks/mei-pi-main-ef04d6d-stress/report.html)

## Prompt and tool contract

[Read the system prompt and Python tool schema](TOOL-CONTRACT.md).

## Boundaries

No in-process python timeout; connect 10s / IO 600s; empty output is empty text; output over 16 KiB or non-UTF-8 returns only a notice and path or lossless path expression, never a head/tail sample. No `MEI_TOOLS`, automatic Skills/MCP exposure, Mei self-update, in-core TUI, OCR fallback, or second image tool. Only a new session's regular top-level AGENTS is injected.

## Spec and checks

[`Spec.lean`](Spec.lean), [`spec/Agent.lean`](spec/Agent.lean), [`spec/Session.lean`](spec/Session.lean), [`spec/Environment.lean`](spec/Environment.lean), [`spec/Capture.lean`](spec/Capture.lean), [`spec/Gateway.lean`](spec/Gateway.lean); terminal [`Calyx/Spec.lean`](../Calyx/Spec.lean).

The offline checks drive real `mei` and Python against local gateways and call no model API:

```sh
cargo nextest run -p sprawling-mei
cd Calyx && zig build test
cd .. && lake build Mei.Spec Mei.spec.Agent Mei.spec.Session Mei.spec.Environment Mei.spec.Capture Mei.spec.Gateway
cargo clippy -p sprawling-mei -p sprawling-calyx --all-targets -- -D warnings
```

A live Magpie run is opt-in and spends model tokens. Run the `AGENTS.md` picture task, then `/new` and `/resume` with a second image, and check Esc and `/q` in two independent Calyx windows. If a step fails, keep the command, session JSONL and gateway response before changing the product.
