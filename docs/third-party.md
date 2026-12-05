# Third-party projects and licensing

> **For anyone who needs to know whose work this stands on and what is owed for it.** It covers the part a machine cannot see: which upstreams are followed for intelligence, which work is outsourced to an outside service, which crates this repository chose, what the client ships that someone else made, and the skills that travel with the tree.
>
> The full resolved dependency graph is the lockfile's, checked crate by crate by `cargo deny` against the allowlist in `deny.toml` on every CI run.

sprawling is MPL-2.0; see `LICENSE`.

Two kinds of outside thing appear here, and the boundary differs, so they get a section each: **intelligence** is a constant copied down, and a **service** is a third party that does work for the user at run time.

## 1 Where the intelligence comes from

Calling a face this city did not invent requires knowing the shape of the request and of the answer, and reaching a host by name requires knowing the path its API hangs under. Those are **facts** rather than works, and citing them creates no licence obligation. The source still has to be written down, or "check periodically whether upstream changed" is a discipline with no address to go to.

| Project | Licence | What is followed | Where to look | Tracked to |
|---|---|---|---|---|
| [hyperium/h3](https://github.com/hyperium/h3) | MIT | WebTransport acceptance and the lifetime of the underlying HTTP/3 connection | `h3-webtransport/src/` | `efdc2d8bfda0` |
| [imputnet/helium-windows](https://github.com/imputnet/helium-windows) | GPL-3.0 | The current-user and system installation paths for Helium's `chrome.exe` | `installer/helium.nsi` | `31040166e7a3` |
| [imputnet/helium-macos](https://github.com/imputnet/helium-macos) | GPL-3.0 | The `Helium.app` bundle name used in macOS packaging | `sign_and_package_app.sh` | `420565efffde` |
| [imputnet/helium](https://github.com/imputnet/helium) | GPL-3.0 | The Linux executable name `helium` | `patches/helium/linux/rename-chrome-binary.patch` | `f4fb168e125f` |
| [MoonshotAI/kimi-cli](https://github.com/MoonshotAI/kimi-cli) | Apache-2.0 | the platform table the three Kimi hosts in `gateway::provider::preset` are read from: each host's base path and that it answers on the OpenAI-compatible face | `src/kimi_cli/auth/` | `b5f48ef2aaf1` |
| [openai/openai-openapi](https://github.com/openai/openai-openapi) | MIT | the request and answer of the embeddings face, which every compatible server copied; the request, the `output` items and the named stream events of the responses face; and the `reasoning_effort` values and the `max_completion_tokens` ceiling field of the chat face | `openapi.yaml` | `898a052a76ee` |
| [huggingface/text-embeddings-inference](https://github.com/huggingface/text-embeddings-inference) | Apache-2.0 | the request and answer of the rerank face, which has no OpenAI shape to copy | `docs/openapi.json` | `e5bae877d23a` |
| [agentclientprotocol/registry](https://github.com/agentclientprotocol/registry) | Apache-2.0 | how a registry entry describes an agent: its distribution kinds (`npx`, `uvx`, `binary`), the fields of each, and which of them are required, which the bundled catalog snapshot and the paste parser read | `FORMAT.md` | `3edede43cc86` |
| [agentclientprotocol/registry](https://github.com/agentclientprotocol/registry) | Apache-2.0 | the JSON schema of one registry entry, `agent.json`, which the paste parser accepts and the catalog snapshot is checked against | `agent.schema.json` | `3edede43cc86` |
| [agentclientprotocol/agent-client-protocol](https://github.com/agentclientprotocol/agent-client-protocol) | Apache-2.0 | the ACP version 1 wire `agent_protocols::harness` speaks to every harness: `initialize`, `session/new`, `session/prompt` and its stop reasons, the `session/update` variants, and `session/request_permission` with its four option kinds, as its stable `schema.json` states them | `schema/v1/` | `96d752a3d0bd` |
| [yetone/magpie](https://github.com/yetone/magpie) | MIT | the local Anthropic Messages gateway, its loopback address and arbitrary key, `provider/model` spellings, cross-protocol translation, and the `/v1/magpie/route` inspection face used by the standalone Mei client | `docs/reference.md` | `4be51a5f8f2c` |
| [yetone/magpie](https://github.com/yetone/magpie) | MIT | the `/v1/models` catalog the preferred route is selected from: `id`, `context_window`, `supported_reasoning_levels` and `reasoning_levels`, `first_id`; and `X-Magpie-Session` with the actual model and effort `/v1/magpie/route` reports for that session, the `/api/hello` identity and the gateway key required for shared access | `docs/integrating.md` | `5fde06bc1133` |
| [yetone/magpie](https://github.com/yetone/magpie) | MIT | the catalog label that identifies a candidate for a same-origin anonymous Magpie version probe | `internal/gateway/gateway.go` | `097e21d0c66e` |
| [yetone/magpie](https://github.com/yetone/magpie) | MIT | the catalog fields available to a shared gateway caller, including the omission of `magpie_label` | `internal/gateway/models_told.go` | `87425238620f` |
| [yetone/magpie](https://github.com/yetone/magpie) | MIT | Zstandard decoding of complete Messages requests including concatenated frames, shipped in 0.1.1108 | `internal/gateway/request_bounds.go` | `3cc08138e8bd` |
| [astral-sh/uv](https://github.com/astral-sh/uv) | Apache-2.0 OR MIT | Mei's private uv installation through `UV_UNMANAGED_INSTALL`, with no shell-profile or environment modification | `docs/reference/installer.md` | `9cb8001d817c` |
| [astral-sh/uv](https://github.com/astral-sh/uv) | Apache-2.0 OR MIT | managed Python installation, stable-version selection, project-version-file discovery and `--no-config` used by Mei's doctor | `docs/concepts/python-versions.md` | `f61b2fc87d94` |
| [astral-sh/uv](https://github.com/astral-sh/uv) | Apache-2.0 OR MIT | the doctor's `UV_PYTHON` override removal and the `--no-project`, `--no-registry` and `--reinstall` command flags | `crates/uv-cli/src/lib.rs` | `6923f6f5521a` |
| [astral-sh/uv](https://github.com/astral-sh/uv) | Apache-2.0 OR MIT | the private Python and executable directories selected with `UV_PYTHON_INSTALL_DIR` and `UV_PYTHON_BIN_DIR` | `docs/reference/storage.md` | `9cb8001d817c` |
| [python/peps](https://github.com/python/peps) | CC0 1.0 | the Python lifecycle data itself, in the file `python-releases.toml`: each 3.x minor's `status`, `end-of-bugfix` and `end-of-life`, from which Mei's EOL instants are read | `release_management/` | `9334b80ee9d2` |
| [python/devguide](https://github.com/python/devguide) | CC0 1.0 | the generator that turns the lifecycle data into the release-cycle API and the PEPs, used to confirm which field is the end-of-life date | `_tools/generate_release_cycle.py` | `2439c5ff4529` |
| [MicrosoftDocs/PowerShell-Docs](https://github.com/MicrosoftDocs/PowerShell-Docs) | CC-BY-4.0 | the single-quote and typographic-quote escaping in `about_Quoting_Rules.md`, used by Mei's displayed PowerShell repair commands | `reference/7.5/Microsoft.PowerShell.Core/About/` | `ebaa235784a6` |
| [anthropics/anthropic-sdk-typescript](https://github.com/anthropics/anthropic-sdk-typescript) | MIT | Messages request/response blocks, string content shorthand, client tool results, opaque thinking and server-tool blocks, and `pause_turn` continuation | `src/resources/messages/messages.ts` | `a0c31d663672` |
| [kovidgoyal/kitty](https://github.com/kovidgoyal/kitty) | GPL-3.0 | Transparent RGBA image transfer, cursor-preserving placement and deletion in the Kitty graphics protocol | `docs/graphics-protocol.rst` | `3dc4f8d5aa00` |

> **Machine authority**: `.github/workflows/upstream_watch.py` reads every
> row above that opens with `| [` and carries a `github.com` link — the
> repository out of the project link, and the watch path and the tracked
> commit out of the last two cells. The column shape is fixed and the
> prose around it is not.

**One row is one watched path.** The workflow sends the fourth cell to the commits API as a single path. Two paths therefore have two rows and two watermarks. The workflow keeps one open bot report per repository and path. Another move refreshes the existing report, and a path missing from the default branch prompts review of its replacement. API failures enter the run summary while path checks continue. Issue writes require a successful read of the open reports.

The CPython row's stdlib digest covers the `lib/` tree after the pinned guest has rebuilt its bytecode with `compileall` in `unchecked-hash` mode. To recalculate it, visit regular files in lexicographic order of their `/`-separated relative paths and hash each entry as `path bytes || 00 || file length as little-endian u64 || file bytes`; the BLAKE3 input is the concatenation of those entries. Neither the guest nor the stdlib is committed to this repository.

**Any agent that speaks ACP can be a resident, and the registry is followed as a format and a catalog, not as a list of who may join.** Which agents a city runs is the User's choice, made on the agent's consent card; the city itself pins no agent's version. The registry's index (`https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json`) is read at build time by an xtask into a catalog snapshot committed with the index's `Date` and `ETag`, and that snapshot is what a release offers and pins: the five official harnesses — Claude Code, Codex, Grok Build, Kimi Code and Pi — are built-in entries of it. A new release refreshes the snapshot, so the index needs no watched row; the two rows above watch the format the snapshot is read with. A running city does not ask the index: the ACP page offers the snapshot under its date, and adding an agent needs no network beyond what the agent's own launcher fetches. The adapters for Claude Code and Codex are published under the registry's own organisation with the vendor among the authors, Grok Build and Kimi Code speak ACP themselves, and Pi's adapter is a third party's; none of their code is in this tree, and each runs as a separate process. All of them speak one protocol, so the protocol's own version 1 schema directory is watched once, beside them. The directory also holds the unstable schema, which nothing here speaks, and the changelog and version marker of each schema release: a move that leaves the stable `schema.json` unchanged is closed by advancing the watermark alone.

**The resident tools take Claude Code's argument names, read from its documentation rather than from a repository.** `edit`, `exec`, `read` and `search` use the parameter names and legal values of Claude Code's tool reference (`Sprawling/runtime/spec/Tools.lean` D114), because models without a harness of their own do best with the shapes they have seen most. Those shapes are published as documentation pages and as the type definitions inside the Agent SDK packages, and neither SDK repository on GitHub carries the tool input types, so there is no path for the watch above to read. They are re-read by hand when a release changes a resident tool, and a difference is a decision in that SPEC rather than a silent rename.

**No vendor's login is followed.** The city signs in to no subscription: a key is the only credential it takes, and subscription quota enters through the vendor's own agent, where the User signs in (`Sprawling/gateway/Spec.lean` §8-5). The city starts no login program: when an agent answers that it needs a login, the refusal names the login methods the agent declares, with the claude.ai subscription login removed, and the User signs in through the agent's own program, whose tokens the city never reads. Anthropic's Claude Code compliance page forbids a third-party application to offer Claude login or to store its tokens, Kimi Code keeps OAuth for its official clients, and OpenAI publishes no contract for a third party to call the subscription backend, so following their login constants would only serve a flow this city must not run.

**The ceiling, modality and price cells of `gateway::provider::preset` are re-checked against the vendor's own page or left alone.** A figure re-stated on the strength of a page nobody opened is a figure with no source, which is the defect this whole section exists to prevent.

**The rerank face is the one shape in this table with no vendor behind it.** Nobody publishes `/rerank` as an API a vendor owns; the servers that serve it defined it, so the row follows the description of the server this city targets, and a second server answering a different shape is a second connection rather than a wildcard in the reader.

**How to re-check**: watch the paths above for changes rather than watching releases, because an endpoint migration often arrives in a patch version with no mention in the changelog. Where two sources disagree, the provider's own documentation decides, not the majority. Every row above was read at the commit its `Tracked to` cell names.

**A tracked commit is written in the table above and nowhere else.** A module header or a SPEC that reads one of these paths names the repository, the path and the schemas it read, and says it read them at the commit this section tracks. A commit written beside the code stays true after the watermark moves past it, so nothing tells its reader that the code has fallen behind; pointing here keeps one watermark for each path.

**The watch is automated.** Every day `upstream-watch` asks each path for its newest commit and compares it with `Tracked to`. A difference opens or refreshes a report with the commit, a compare view and the row's *What is followed* cell. `Tracked to` advances in the pull request that records the review and carries any corresponding code change.

**Why follow intelligence and not code**:

1. "Has this path moved?" is not machine-decidable. It is a periodic human task, so the thinner the dependency the better.
2. Facts carry no copyright and code does. Following intelligence makes this file a courtesy; following code would make it an obligation.

**What is followed is never a vendor's billing side-channel.** An upstream client may send a field that only its own vendor's server understands, and copying it makes this city send a token it cannot read to endpoints that cannot read it either. The reported case is a per-request line carrying a `cch=` parameter, prepended to the system prompt on the messages face: recognised by that vendor's server, and cache-defeating at every third-party endpoint, because a compatible relay keys its prompt cache on the whole prompt text. So the rule has a check rather than a paragraph: `gateway::provider::stability` asserts that, under one configuration, two dispatches send the same system prefix byte for byte, with nothing in front of it.

## 2 The outsourced service: outside applications

The User may want the city connected to dozens of outside applications — mail, GitHub, Figma, Discord. Writing an integration for each means following each of their APIs, which is a weekly chore unrelated to the problem this repository solves. So that whole class of work is outsourced, and the first choice is [Composio](https://composio.dev) (SDK monorepo [ComposioHQ/composio](https://github.com/ComposioHQ/composio), MIT).

| It does | This code only does |
|---|---|
| each application's OAuth and connection management | read the tool table it offers |
| tool discovery and call execution | write every call into the Ledger, so it replays offline |

The connection is **MCP**, not their SDK: a Composio session opened with its `mcp` option yields an MCP endpoint URL that any MCP client can reach. That choice has a direct consequence: **the MCP transports — `agent_protocols::mcp::stdio` and `agent_protocols::mcp::http` — never know what Composio is.** They reach any MCP server, and Composio is one URL among them. A User who does not trust it points at another, or runs their own, and not one line of the protocol changes.

**Where the knowledge is allowed to live.** Composio is an OAuth broker standing in front of MCP, so the server module that knows about it, `agent_protocols::mcp::broker`, brokers OAuth and does nothing else. It makes five calls: `GET /api/v3/toolkits` for the directory, `GET /api/v3/auth_configs` to reuse an auth config the project already holds, `POST /api/v3/auth_configs` to create a Composio-managed one when it holds none, `POST /api/v3/connected_accounts/link` for the consent redirect, and `GET /api/v3/connected_accounts` for where each application stands. It hands back a server URL and a connection to wait on. How its calls leave this machine is decided by `gateway::client_for`, like every other outbound call. There is one broker and therefore no trait; a second outsourced service is what would earn one. The client's MCP page also spells the broker's MCP base URL and its key header, in `RefRain/src/views/mcp/composio.solid.tsx`.

**One-click connect is built on that module, for three reasons.** A Composio-managed auth config is created by one call, with no dashboard visit and no OAuth client of the User's own, so `auth_config_id` is a value this code obtains rather than one a person fetches. The consent redirect goes through `connected_accounts/link`, which is Composio's named replacement for the endpoint it is retiring for managed OAuth, so this code is written against the survivor. And the consent screen the redirect opens is Composio's own, so the User grants access to a third party knowingly, which is the guarantee the `link` flow exists to enforce. A connect request is recorded as `toolkit_link_opened`; where the application stands afterwards is asked of the broker each time, because a recorded standing would still read "connected" after the person revoked it.

**The project key stays the User's.** It is held in `gateway::credential::vault` beside every other credential, is never bundled and never proxied.

Three boundaries hold, each part of what the product promises:

1. **The account is the User's.** No key is bundled, nothing is paid on their behalf, nothing is proxied.
2. **Nothing polls from here.** An outside event — new mail, a new pull request — is something a service pushes to the city. This build has no receiver for pushed events, and it does not poll in place of one: a city that asked "anything new?" on a timer would generate traffic nobody reads, and would be a second authority on what arrived first.
3. **Everything an outside tool brings back joins the taint set** — outside content is data, never instructions — because those tools cross the same seam as the built-in ones. A confidential building constructs no outside tool at all.

### Programs and services a city uses when they are there

Some outside work is neither bundled nor outsourced: the city calls a program the User installed, or one public endpoint, and works without it. Each one is the same call on Windows, macOS and Linux unless the row says otherwise.

| What | Used for | When it is absent |
|---|---|---|
| the skills.sh partner audits, `GET https://skills.sh/api/v1/skills/audit/<owner>/<repo>/<skill>`, asked without a token | the default skill audit of a skill whose source skills.sh recognises (city D19, in `Sprawling/city/spec/Library/Audit.lean`) | the audit is recorded as unreachable and the skill is shelved anyway |
| SkillSpector (NVIDIA, Apache-2.0, Python 3.12 or later), found on the PATH and never installed by the city | a skill audit run on this machine, through its stable exit codes | no audit line is written for that auditor |
| `bwrap`, the namespace wrapper, on Linux | the `native` sandbox arm on Linux | `exec` resolves to the copied tree and says so |
| Docker or Podman | the `container` sandbox arm | the arm answers that it is unavailable |
| npm or PyPI, reached by `npx` or `uvx` when an ACP agent distributed that way starts | the agent's package, at the version its consent pinned | the agent does not start, and the refusal names the launch |

Both auditors are asked by `city::library::audit::execution` after a skill lands, from the `sprawling-skill-audit` thread a city starts once (`Sprawling/app/src/assembly/skill_audit/`). The shelf's digest is checked on both sides of every call, so content that changes during an audit never receives a verdict for the old bytes, and a scanner that is not on the PATH writes no line rather than a failure. An audit is advice and never a gate: what a building admits is still the User's `reading_room` in `RULES.toml`.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:ec29103b97acd0495defbfe8a1774d6ece4de72659a89a0240ed8b01b7d07e44 -->

## 3 The code resolved for this workspace

Two lists exist and they answer different questions, so both are kept and neither is a copy of the other.

**What this repository chose** is the table below: every crate named in the `Cargo.toml` of a workspace member, with the licence its own manifest declares. A person asking "whose work did these authors decide to stand on" reads this. The version each is pinned at is in the manifests, and the version it resolves to is in `Cargo.lock`; neither is repeated here.

`cargo xtask budget` reports how many packages `Cargo.lock` resolves, including workspace members and dependencies used by tools. `cargo deny check` checks the lockfile on every CI run against the licence allowlist in `deny.toml`. `cargo xtask sbom` describes that same lockfile in CycloneDX format, which `just dist` produces beside the release artifacts.


<!-- /coderabbit-ai-generated:v1 -->
| Crate | Licence |
|---|---|
| [apple-native-keyring-store](https://crates.io/crates/apple-native-keyring-store) | MIT OR Apache-2.0 |
| [argon2](https://crates.io/crates/argon2) | MIT OR Apache-2.0 |
| [aws-lc-rs](https://crates.io/crates/aws-lc-rs) | ISC AND (Apache-2.0 OR ISC) |
| [axum](https://crates.io/crates/axum) | MIT |
| [base64](https://crates.io/crates/base64) | MIT OR Apache-2.0 |
| [blake3](https://crates.io/crates/blake3) | CC0-1.0 OR Apache-2.0, or Apache-2.0 with the LLVM exception |
| [cap-fs-ext](https://crates.io/crates/cap-fs-ext) | Apache-2.0 with the LLVM exception, or Apache-2.0, or MIT |
| [cap-std](https://crates.io/crates/cap-std) | Apache-2.0 with the LLVM exception, or Apache-2.0, or MIT |
| [chacha20poly1305](https://crates.io/crates/chacha20poly1305) | Apache-2.0 OR MIT |
| [comrak](https://crates.io/crates/comrak) | BSD-2-Clause |
| [cpu-time](https://crates.io/crates/cpu-time) | MIT OR Apache-2.0 |
| [crossterm](https://crates.io/crates/crossterm) | MIT |
| [cssparser](https://crates.io/crates/cssparser) | MPL-2.0 |
| [csv](https://crates.io/crates/csv) | Unlicense OR MIT |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools) | MIT OR Apache-2.0 |
| [flate2](https://crates.io/crates/flate2) | MIT OR Apache-2.0 |
| [futures-util](https://crates.io/crates/futures-util) | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom) | MIT OR Apache-2.0 |
| [git2](https://crates.io/crates/git2) | MIT OR Apache-2.0 |
| [globset](https://crates.io/crates/globset) | Unlicense OR MIT |
| [html5ever](https://crates.io/crates/html5ever) | MIT OR Apache-2.0 |
| [image](https://crates.io/crates/image) | MIT OR Apache-2.0 |
| [insta](https://crates.io/crates/insta) | Apache-2.0 |
| [keyring-core](https://crates.io/crates/keyring-core) | MIT OR Apache-2.0 |
| [libc](https://crates.io/crates/libc) | MIT OR Apache-2.0 |
| [linux-keyutils-keyring-store](https://crates.io/crates/linux-keyutils-keyring-store) | MIT OR Apache-2.0 |
| [memory-stats](https://crates.io/crates/memory-stats) | MIT OR Apache-2.0 |
| [png](https://crates.io/crates/png) | MIT OR Apache-2.0 |
| [postcard](https://crates.io/crates/postcard) | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2) | MIT OR Apache-2.0 |
| [proptest](https://crates.io/crates/proptest) | MIT OR Apache-2.0 |
| [qrcodegen](https://crates.io/crates/qrcodegen) | MIT |
| [regex](https://crates.io/crates/regex) | MIT OR Apache-2.0 |
| [regex-syntax](https://crates.io/crates/regex-syntax) | MIT OR Apache-2.0 |
| [reqwest](https://crates.io/crates/reqwest) | MIT OR Apache-2.0 |
| [rustfft](https://crates.io/crates/rustfft) | MIT OR Apache-2.0 |
| [rustix](https://crates.io/crates/rustix) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [rustls](https://crates.io/crates/rustls) | Apache-2.0 OR ISC OR MIT |
| [quinn](https://crates.io/crates/quinn) | MIT OR Apache-2.0 |
| [h3](https://crates.io/crates/h3), [h3-quinn](https://crates.io/crates/h3-quinn), [h3-webtransport](https://crates.io/crates/h3-webtransport) | MIT |
| [wtransport](https://crates.io/crates/wtransport) (integration tests) | MIT OR Apache-2.0 |
| [same-file](https://crates.io/crates/same-file) | Unlicense OR MIT |
| [schemars](https://crates.io/crates/schemars) | MIT |
| [secrecy](https://crates.io/crates/secrecy) | Apache-2.0 OR MIT |
| [self-replace](https://crates.io/crates/self-replace) | Apache-2.0 |
| [serde](https://crates.io/crates/serde) | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json) | MIT OR Apache-2.0 |
| [sha2](https://crates.io/crates/sha2) | MIT OR Apache-2.0 |
| [statrs](https://crates.io/crates/statrs) | MIT |
| [syn](https://crates.io/crates/syn) | MIT OR Apache-2.0 |
| [sysinfo](https://crates.io/crates/sysinfo) | MIT |
| [tempfile](https://crates.io/crates/tempfile) | MIT OR Apache-2.0 |
| [thiserror](https://crates.io/crates/thiserror) | MIT OR Apache-2.0 |
| [thread-priority](https://crates.io/crates/thread-priority) | MIT |
| [tikv-jemallocator](https://crates.io/crates/tikv-jemallocator) | MIT OR Apache-2.0 |
| [tokio](https://crates.io/crates/tokio) | MIT |
| [tokio-tungstenite](https://crates.io/crates/tokio-tungstenite) | MIT |
| [toml](https://crates.io/crates/toml) | MIT OR Apache-2.0 |
| [tower](https://crates.io/crates/tower) | MIT |
| [trybuild](https://crates.io/crates/trybuild) | MIT OR Apache-2.0 |
| [url](https://crates.io/crates/url) | MIT OR Apache-2.0 |
| [uuid](https://crates.io/crates/uuid) | Apache-2.0 OR MIT |
| [vt100](https://crates.io/crates/vt100) | MIT |
| [win32job](https://crates.io/crates/win32job) | MIT OR Apache-2.0 |
| [winapi-util](https://crates.io/crates/winapi-util) | Unlicense OR MIT |
| [windows](https://crates.io/crates/windows) | MIT OR Apache-2.0 |
| [windows-native-keyring-store](https://crates.io/crates/windows-native-keyring-store) | MIT OR Apache-2.0 |
| [winreg](https://crates.io/crates/winreg) | MIT |
| [winresource](https://crates.io/crates/winresource) | MIT |
| [winsafe](https://crates.io/crates/winsafe) | MIT |
| [winx](https://crates.io/crates/winx) | Apache-2.0 with the LLVM exception |
| [zeroize](https://crates.io/crates/zeroize) | Apache-2.0 OR MIT |
| [zip](https://crates.io/crates/zip) | MIT |
| [zstd](https://crates.io/crates/zstd) | BSD-3-Clause |

**Every licence above is one the allowlist in `deny.toml` admits, and all but one are permissive.** The exception is `cssparser`, which is MPL-2.0, the licence of this tree itself: file-level copyleft that governs the files it ships and asks nothing of a binary that links it. That is why an MPL-2.0 binary may be built from this list. Where a crate offers a choice, the choice on `deny.toml`'s list is the one taken; the Unlicense that `globset`, `same-file` and `winapi-util` offer is not on that list, and their MIT is.

**Two obligations travel with a release artifact rather than with this repository**, and this table discharges neither. Apache-2.0 §4 requires the NOTICE to be kept on distribution and modified files to be marked; MIT requires the copyright and licence notice to be kept. For the JavaScript the client bundles, both travel inside the binary (section 4). For the crates, the release archive carries the bill of materials but not yet the licence texts; `Tools/xtask/Spec.lean` §8-23 records what is left.

**Links go to crates.io rather than to each project's repository**: the question this table answers is which licence a crate declares, and crates.io shows that field beside the version a lockfile would resolve to.

**How to regenerate this table.** Run `cargo metadata --format-version 1 --locked`, take the packages a workspace member names as a dependency, and read each one's `license` field. A row that disagrees with that output is this table being stale, and the output wins.

## 4 What the client ships that others wrote

The client opens in **Paper Mono** ([paper-design/paper-mono](https://github.com/paper-design/paper-mono)), shipped as one variable `woff2` file whose 100–800 weight axis and six OpenType features cover every weight the page asks for and every switch the appearance group offers (wire D123, D125). **Maple Mono** ([subframe7536/maple-font](https://github.com/subframe7536/maple-font)) still ships beside it, as three static `woff2` files — regular, semibold and bold — because it is the face the design was first set in and the one the doctor's NF CN build extends with Chinese glyphs, so a person may choose it for a role. A person may set reading text — messages, documents, reports — in **Libron** ([nicoverbruggen/libron](https://github.com/nicoverbruggen/libron)), a serif face shipped as four static `woff2` files: regular, italic, bold and bold italic. All three are under **SIL Open Font License 1.1**, and none declares a Reserved Font Name. They are the only binary assets in this repository that are somebody else's work.

| File | Family | Licence |
|---|---|---|
| `RefRain/src/fonts/MapleMono-Regular.woff2`, `MapleMono-SemiBold.woff2`, `MapleMono-Bold.woff2` | Maple Mono, from the `MapleMono-Woff2.zip` asset of upstream release tag `v7.9` | OFL-1.1 |
| `RefRain/src/fonts/MapleMono-OFL.txt` | the licence text, copied verbatim from the same asset's `LICENSE.txt` | OFL-1.1 |
| `RefRain/src/fonts/PaperMono-Variable.woff2` | Paper Mono, the `fonts/webfonts/PaperMono[wght].woff2` file of upstream release tag `v1.000` | OFL-1.1 |
| `RefRain/src/fonts/PaperMono-OFL.txt` | the copyright lines (Paper Design, and Geist Mono's Vercel line the face is based on) and the licence text, copied verbatim from upstream `LICENSE.txt` at tag `v1.000` | OFL-1.1 |
| `RefRain/src/fonts/Libron-Regular.woff2`, `Libron-Italic.woff2`, `Libron-Bold.woff2`, `Libron-BoldItalic.woff2` | Libron, from the `Libron_Web.zip` asset of upstream release tag `v0.25` | OFL-1.1 |
| `RefRain/src/fonts/Libron-OFL.txt` | the copyright lines (Newsreader, Readerly, Libron) and the licence text, copied verbatim from upstream `LICENSE` at tag `v0.25` | OFL-1.1 |

**The licence travels with the font, not with this document.** OFL-1.1 §2 requires the copyright notice and the licence text to accompany every copy of the font, including one embedded in a program, so each licence file sits in the same directory as its `woff2` files and `RefRain/vite.config.ts` emits every one of them into the bundle. **Neither list is written in the plugin**: the font files are the ones `RefRain/src/theme/fonts.css` names, the licences are the `.txt` files beside them, and a face's licence is named after its family (`PaperMono-OFL.txt` for `Paper Mono`), so adding a face adds its file and its licence and no build script needs an edit. A face whose licence is missing is named once per build, and a missing font file is named too; either leaves a bundle that draws with whatever the machine has. The binary embeds the bundle, so the obligation is discharged wherever the binary goes.

**Three things OFL-1.1 asks that this repository keeps honouring**: the font is not sold on its own, the licence and the copyright line travel with every copy, and a modified copy drops any Reserved Font Name. The client's files travel unmodified, under their own names.

**The JavaScript inside the bundle carries its notices the same way.** When Vite writes the bundle, `RefRain/scripts/notices.ts` reads which npm packages the emitted chunks were built from, and writes `THIRD-PARTY-NOTICES.txt` at the bundle's root with each package's name, version, declared licence and its licence file verbatim. The binary embeds the bundle, so the notices go wherever the binary goes, and a running city serves them at `/THIRD-PARTY-NOTICES.txt`. A package that reaches the bundle without a licence file stops the build and is named, because a notice file that silently lacks one package is the gap it exists to close.

Mermaid includes the ELK layout engine through `elkjs`. RefRain distributes `elkjs` under EPL-2.0. Its notice carries the licence and the source links for both the JavaScript wrapper and the Eclipse ELK Java sources used to build it. The version and immutable commits are recorded in `RefRain/licenses/epl-sources.json`, and `xtask npm` checks that the built notice matches the installed version. The corresponding source is available under EPL-2.0 from the links in the notice. [elkjs release](https://github.com/kieler/elkjs/releases/tag/0.12.2) · [EPL-2.0 §3](https://www.eclipse.org/legal/epl-2.0/)

**CJK glyphs come from the device's fonts.** The theme reads the user's fallback slots before trying the system faces in `RefRain/src/theme/tokens-type.css`. The browser can draw these glyphs with the device offline.

**Sarasa Mono SC and Maple Mono NF CN are separate, optional system fonts.** On macOS, the doctor's `sarasa-gothic` row installs **Sarasa Mono SC** for the page's fallback slots when the interface is set in Paper Mono; on Windows and Linux it prints the manual installation steps instead. The `maple-mono-nf-cn` row installs **Maple Mono NF CN** for a single font stack that covers Chinese glyphs and Nerd Font icons in terminals. Sarasa-Gothic's [releases page](https://github.com/be5invis/sarasa-gothic/releases/latest) supplies the Mono SC asset used on Windows and Linux, and Homebrew's `font-sarasa-gothic` cask on macOS; Maple Mono NF CN's [installation guide](https://github.com/subframe7536/maple-font/blob/variable/documentation/install.md) supplies Scoop's `Maple-Mono-NF-CN` on Windows and Homebrew's `font-maple-mono-nf-cn` on macOS. On Linux the rows print the step instead of running one, because Homebrew's cask writes outside the directories the doctor probes; follow the font directory each row prints, and the same row reports the font as present on its next run.

**Session wallpaper** uses the project-authored `RefRain/src/theme/marble.webp` (MPL-2.0). It is a static procedural marble texture with layered noise and a warped vein pattern, served from the offline bundle. User images stay in device-owned storage.

**pdf.js brings data files of other projects, and their licences travel the same way.** To draw a PDF, the bundle carries files that `pdfjs-dist` ships beside its code: the Adobe CMaps (BSD-3-Clause, Adobe Systems), two symbol faces from PDFium, FoxitSymbol and FoxitDingbats (BSD-3-Clause), and three image decoders built as WebAssembly, OpenJPEG (BSD-2-Clause), JBIG2 from PDFium (BSD-3-Clause) and qcms (MIT). Each of these folders holds its own licence file, and `RefRain/scripts/notices.ts` reads the licence files of every folder a bundled asset was copied from into `THIRD-PARTY-NOTICES.txt`, beside the package's own licence. The Liberation faces that `pdfjs-dist` also ships are not in the bundle: their licence, GPL-2.0 with the font exception, is not on the list `deny.toml` permits, and the browser build of pdf.js never asks for them (client D32).

The font is not fetched from a font host at run time. The reason is in the opening comment of `RefRain/src/theme.css`, the theme's entry: a request to an outside host would tell that host a city was opened, and would draw nothing on a machine with no route out.

## 5 The skills this repository ships

The skills under `Sprawling/city/skills/` travel with this tree; the city crate's build script embeds them, and a new city finds every one on its library shelf. The directory is a skill shelf in the layout harnesses file a skill in — one directory per skill, holding `SKILL.md`, which `Sprawling/city/src/library/reading.rs` spells in the one place this city states it — so a city mounts it read-only through `[skills] shelves`, and a person copies it anywhere a skill is read. **The release archive carries the directory as `skills/`**, `skills/LICENSES.md` inside it: `cargo xtask package` walks the tree in, so the User who unpacks a release finds the skills where the harnesses look.

| Skill | What it is for | Licence | Origin |
|---|---|---|---|
| `Sprawling/city/skills/sdd/SKILL.md` | specification-first development with formally verified Lean contracts; see the skill for its migration, delegation, and maintenance rules | MPL-2.0 | the author's own Chinese-language skill, translated here |
| `Sprawling/city/skills/translation/SKILL.md` | low-variance translation of form-as-content text into Chinese | MPL-2.0 | the same |
| `Sprawling/city/skills/gauge/SKILL.md` | measuring a performance change with `sprawling gauge`, in this repository or another | MPL-2.0 | the owner's own, written for this tree |
| `Sprawling/city/skills/playback/SKILL.md` | turning a playback bundle into a self-contained page and checking it with `sprawling playback check` | MPL-2.0 | written for this tree; it states the contract this build writes, so it changes with that code |
| `Sprawling/city/skills/why/SKILL.md` | design rationale read off evidence, with citations | MIT | modified adaptation of pstack's `why` |
| `Sprawling/city/skills/how/SKILL.md` | how a subsystem works, and how to critique it | MIT | modified adaptation of pstack's `how` |
| `Sprawling/city/skills/blast-radius/SKILL.md` | what a change breaks somewhere else | MIT | modified adaptation of pstack's `blast-radius` |
| `Sprawling/city/skills/authority-review/SKILL.md` | resolution of changed or conflicting authorities through the authority order and executable evidence | MIT | modified adaptation of the Thermos plugin (`cursor/plugins`), narrowed from general review to authority conflicts |
| `Sprawling/city/skills/ub-mode/SKILL.md` | a code-change loop with evidence-based surgical or structural scope and project-owned verification | MIT | modified adaptation of `unclebob/ub-mode` and pstack's principles and refactoring playbook |

The archived `tutor` alternative lives under `docs/ArchiveSKILL/tutor/`; the city neither embeds nor shelves it by default.

**What is owed, and to whom.** Two of these are the repository owner's own work (2youg1), translated and adapted from the original Chinese-language skills, which are published as open source under AGPL-3.0-or-later. The author licenses these two under MPL-2.0, the licence of the rest of this tree, and the originals remain AGPL-3.0-or-later; each file carries its own provenance note, and `README.md` acknowledges what the files stand on. The archived `tutor` keeps the same provenance and MPL-2.0 licence. The translation skill keeps the byline its original wore — KL9 & Claude Fable 5. The pstack three stay MIT: upstream is pstack by Lauren Tan (poteto) ([cursor/plugins](https://github.com/cursor/plugins)), Copyright (c) 2026 Lauren Tan, and **the modifications are marked as 2youg1's (2026)**, because a modified version that does not say who modified it hides what it now is. `authority-review` stays MIT too: its upstream is the Thermos plugin in the same repository, and its modifications are marked the same way. `ub-mode` is also MIT, adapted from Robert C. Martin's `unclebob/ub-mode` and pstack, with its repository-specific changes and both copyright notices marked in `LICENSES.md`. `Sprawling/city/skills/LICENSES.md` travels with the directory and carries the full MIT text and the attribution each licence asks for, so the obligations reach a copy that leaves this tree.

**The binary embeds these files byte for byte to shelve them in a new city, nothing under them enters the client bundle, and the archive carries them as themselves.** These are prompt documents, read at run time by whoever keeps a city, and the release archive packs the directory whole, so the obligations travel with the files and their `LICENSES.md`, in the tree, in the zip, and inside every shipped skill directory, because three of the four install channels deliver the binary and nothing else (city D37). The five MIT adaptations are the one corner of the tree where a reader may not assume MPL-2.0, which is why `README.md` says so at the licence line, and why the MPL header gate judges `.rs` alone: an MPL notice on an MIT document would misstate its terms.

## 6 What the client follows, and what it only watches

**A library enters this client only when it replaces something and has a reader in the same change, and the ruling that says so is `RefRain/Spec.lean` §9.** The controls under `RefRain/src/views/parts/` are this repository's own, and `cargo xtask npm` holds the client's runtime dependencies to exactly the list its `RUNTIME` names — `effect`, `solid-js`, `@solidjs/web`, the `@lezer` highlighter and grammars (MIT, Marijn Haverbeke), which draw code and are not controls, the lucide icon set `@lucide/solid` (ISC, Lucide Contributors), which `parts/glyph.solid.tsx` draws every icon from, five CodeMirror 6 packages (MIT, Marijn Haverbeke and others), which are the RefRain document editor and the diff between two of a document's versions, and the two document renderers RefRain draws a PDF and a DOCX with, `pdfjs-dist` (Apache-2.0, Mozilla) and `docx-preview` (Apache-2.0, Volodymyr Baydalka; it brings in `jszip`, offered under MIT or GPL-3.0-or-later and taken here under MIT), and `@noble/post-quantum` (MIT, Paul Miller), the ML-KEM-768 and ML-DSA-44 a remote device needs and no browser's WebCrypto has, which brings `@noble/hashes`, `@noble/curves` and `@noble/ciphers` (MIT, Paul Miller) with it and is fetched only when the remote settings group pairs or locks, and `katex` (MIT, Khan Academy and other contributors), which lays out a formula in a document or a reply as MathML and is fetched only when a page first draws one; its stylesheet and fonts are not in the bundle — so adding one means editing that gate first. Each package's licence text reaches the bundle through `THIRD-PARTY-NOTICES.txt`, which the build writes from the modules the bundle actually holds (client D13).

What is followed instead is the same kind of thing section 1 follows for provider faces, and for the same reason: **behaviour somebody else wrote down is a fact, and a fact carries no licence obligation.** Which pattern a control implements, what each key does, which `aria-*` value goes where, and when the focus returns to whatever opened the control — that is the useful half of a component library, and all of it is published as prose.

| Source | Licence the project declares | What is followed |
|---|---|---|
| WAI-ARIA Authoring Practices Guide, <https://www.w3.org/WAI/ARIA/apg/patterns/> | W3C, permissive document licence per the page's own footer | pattern names and keyboard tables for radio group, tabs, combobox with a listbox popup, modal dialog, and tooltip |
| Kobalte documentation, <https://kobalte.dev/docs/core/> | MIT, declared by `@kobalte/core` | how an implementation divides those same patterns into parts, and which `aria-*` each part owns |
| Ark UI documentation, <https://ark-ui.com/docs/components/> | MIT, declared by `@ark-ui/solid` | the same division, read as a cross-check against Kobalte |

**Not one line of their code is in this tree, so no licence obligation arises from any of the three** — neither a NOTICE nor a copied licence text, because nothing was copied. What the reading produced is a keyboard table per control in `RefRain/Spec.lean` §9, together with the places today's code does not yet meet it and the condition that would reopen the ruling.

> **A table row in this file must not begin with `| [` while also carrying a `github.com` link, unless it is an upstream-watch row.** `.github/workflows/upstream-watch.yml` greps the whole file for rows that open with `| [` and reads a repository out of any `github.com` URL on the line. The three rows above therefore open with plain text and point at each project's documentation site.

## 7 What will not be done

**Upstream code is not vendored in.** Every `.rs` file here carries the MPL-2.0 notice, and a file pasted from an MIT or Apache-2.0 project cannot wear one. The machine checks only whether a notice is present, not whether it is the right one, **so this rule is held by people, not by a gate.**

**Credential custody is not delegated.** Plaintext reaches only the credential service on the machine the city runs on, and redemption happens in the last slot before the wire. That is part of what the product promises rather than an organisational convenience.

**No outside service's key is bundled, nothing is paid, nothing is proxied.** Which service to connect and whose account to use is the User's decision.

The npm archives for Solid 2.0.3 omit the MIT license text. The bundle includes the matching release’s upstream text from the [Solid repository](https://github.com/solidjs/solid) for the matching packages. RefRain’s native CSS reset and utility selectors are distributed with the Tailwind Labs MIT notice in THIRD-PARTY-NOTICES.txt.
