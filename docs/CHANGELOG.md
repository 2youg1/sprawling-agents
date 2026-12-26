# Changelog

Every curated release is a tag of the form `v<version>-<YYMMDD>`. The three
version components name maturity, the whole-repository release and an
individual package release, in that order. A whole-repository release gives
every public package the same version; an individual package update uses the
third component. The date is part of the tag because a version number alone
does not say how old the tree is. A section written before its release is cut
is headed by the version the workspace manifest carries and takes its tag when
the release is cut.

Each entry records what changed. A wall-clock figure names the class of
machine that produced it, because the same figure from a busier or slower
machine is a different reading, not a regression. Wall-clock figures and byte
counts are both readings and never gates, because a faster binary that is
larger is the better binary.

The three releases before this file existed are reconstructed here from their
release notes and their commits.

---

## v0.20.0-261226

The wire protocol moves from 84 to 87 and the ledger format stays at 2. Stop the city and verify a restorable backup before upgrading, then reload any open RefRain tabs.

### RefRain

- The city results page can page through older runs and show recorded commits, checks and evidence links. Pending approvals open the matching mailbox card. Results and checkpoint comparisons retain their recorded times and endpoints across reconnects (#520, #522, #533, #534, #542, #543).
- Inspect recent replies and calls with unknown outcomes after an interruption, then draft a handoff to the original room on request. Project assignments carry explicit completion criteria, and each dispatch links to its own run (#521, #528, #536).
- Open local files directly from the first visit. City names and building paths wrap on narrow screens (#526, #538).

### Project review and delegated work

- Project admission ties declared checks and their exit status to the reviewed commit. The review queue follows project permissions (#523).
- Workshop handbacks identify the child run, include links to its recorded evidence, explain which work is waiting and report individual dispatch refusals. Room addresses with spaces survive the handback, and private checkouts restore empty room directories (#524, #531, #532, #535, #539).
- Releasing a run also stops the remaining processes owned by its commands on Linux, macOS and Windows (#527).

Kasanagi artifacts remain candidates pending [release acceptance](maintain/kasanagi-release.md#acceptance-evidence).

## v0.19.3-261207

- Mei recovers within the same turn when a model calls an unsupported tool or supplies invalid Python arguments. It rejects the entire batch, prompts the model to retry and preserves the Python interpreter state. Calyx includes usage from discarded responses in the session total (#469).
- Kasanagi release acceptance can reuse verified evidence for scoped workspace version, release documentation and stylesheet changes (#468).

The wire protocol is version 84 and the ledger format is 2. Kasanagi artifacts remain candidates pending [release acceptance](maintain/kasanagi-release.md#acceptance-evidence).

## v0.19.2-261206

- Mei resumes sessions with their saved toolchain versions and gateway session identifier. Compatible gateways can keep routing the session to the same upstream account, and `/usage` shows the provider's complete usage report (#456, #458).
- Mei can install private replacements for outdated default Bun and Cargo. It honors project pins, prerelease selections and explicit Rustup toolchains, including when Cargo starts nested commands (#458, #460).
- Kasanagi's desktop legacy import exposes excerpts to screen readers. On Windows, duress erase verifies the enrolled file's identity. Release candidates record migration evidence and include dependency notices for the desktop app and its bundled MCP companion (#459).

The wire protocol stays at version 84 and the ledger stays at format 2. Kasanagi artifacts remain candidates pending [release acceptance](maintain/kasanagi-release.md#acceptance-evidence).

## v0.19.1-261204

- Mei reduces idle waits in gateway and Python tool round trips. It reuses compressed conversation history for compatible remote gateways and caches repeated image previews (#444).
- Calyx shows model and Python activity directly in the terminal, with image rendering on supported terminals and a text fallback. It also fixes multiline paste, transcript scrolling in short windows and session resume (#448).

The wire protocol stays at version 84 and the ledger stays at format 2. Kasanagi artifacts remain candidates pending [release acceptance](maintain/kasanagi-release.md#acceptance-evidence).

## v0.19.0-261203

Wire moves from 83 to 84. Stop the city and verify a restorable backup before upgrading, then reload open RefRain tabs.

- City residents coordinate concurrent work from committed records. Session recovery shares its ledger reads, and historical catch-up and live events can arrive together without repeating the effect of a record (#438).
- The Calyx city terminal finds running work after a room switch. On an empty CLI line, Esc invokes `/stop`. Hold Ctrl+G in the quiet host to reveal the local browser pairing code (#438).
- RefRain keeps the selected workspace, file version and draft across delayed reads and saves. It adds writing-pane controls, PDF night mode and book view improvements, and eleven colour themes (#420, #429, #430, #438).
- Kasanagi introduces versioned Project passages, reviewed margin notes, reader groups and locally authorized Agent handoffs. The desktop and registry candidates have a separate [acceptance and publication process](maintain/kasanagi-release.md) (#435).
- The bilingual product guides cover setup and common operations for the city, RefRain, Calyx, Mei, Kasanagi and Tools.

## v0.18.3-261127

The wire moves from 82 to 83. Reload RefRain tabs after upgrading. The ledger format stays at 2 and the configuration format stays at 1. Stop the city and verify a restorable backup before updating.

- The city serves RefRain over HTTP/3 and carries remote pairing and sessions over WebTransport. Pair from a compatible browser with the city's one-use invitation. Existing `route = "h3"` configurations remove the `command` field (#409, #410).
- RefRain improves Markdown editing, tests continuing and branching historical sessions in the browser, and previews built-in and custom colour palettes (#402).
- Plans retain task dependencies and show progress by stage (#400).
- Mei reduces latency when opening long sessions and starting Python tools (#411).
- Cargo builds Calyx from the Zig renderer shipped by `sprawling-console-ffi`, including when the two crates are unpacked separately.

## v0.18.2-261126

- RefRain autosaves Markdown after four seconds of inactivity while preserving undo history. PDF position survives reopening, and layout changes and zoom use the same page coordinate (#392).
- RefRain shows previews while scrolling through large PDFs. Magnification and region attachments retain original pixels (#396).
- Mei reduces waits in tool execution and event delivery (#395).

Wire stays at 82, ledger format stays at 2, and configuration formats stay at 1.


## v0.18.1-261125

- **RefRain uses device fonts for CJK.** Paper Mono, Maple Mono and Libron still ship with the client. The full bundled CJK font made the compressed `sprawling` package too large for crates.io.
- **Validation weighs the generated Cargo archives.** Publication waits for every publishable `.crate` to fit the registry's 10 MiB upload limit.

## v0.18.0-261125

Wire moves from 80 to 82, including workspace operations and request-correlated conversation receipts. Reload browser tabs from the previous release after upgrading. `EVENT_LOG_V` stays at 2 and the configuration formats stay at 1. Stop the city and verify a restorable backup before updating.

### RefRain

- **Files and conversations share a Solid 2 workspace.** Register a local folder, browse it on demand, and reopen a file at its reading position. A rename on the same volume keeps the file record, and a copy gets its own. The PDF reader attaches versioned selections, and Markdown edits write back after acceptance when the saved baseline still matches (#387).
- **Continue a selected historical session or explicitly branch it.** Send and Steer track their own receipts and retain drafts and image crops when a request is refused. The embedded client serves its reading typeface offline (#387).

### Mei and Calyx

- **The terminal reflows while preserving reading and selection positions.** The transcript supports copy, foldable reasoning and Python output, image previews, Markdown tables, math and Mermaid diagrams. `/e` opens the effort menu for the next task (#376, #378).
- **Mei keeps reading a delayed Windows response on its original connection.** A pending socket read stays within its original deadline (#389).

### Project repositories

- **Each project has a private city repository, and each run has its own checkout.** A lock on the original repository's index does not stop a run. The landing receipt names the reviewed merge, interrupted writes can recover, and a candidate whose target branch advanced goes back for review (#380).

### Distribution and verification

- **The build toolchain pins Rust 1.100.0.** The published minimum stays at 1.97. The nightly workflow runs both the desktop buffer and Calyx frame-renderer fuzz campaigns (#379).
- The release archives cover sprawling and Mei on Windows x86-64, macOS arm64 and Linux x86-64 musl. Windows builds are unsigned. Mei executes Python on the host. Use a disposable project copy and a separate, revocable and spending-limited API key.

---

## 0.17.2

**sprawling 0.17.2**

The workspace manifest carries 0.17.2. Cutting it on 2026-11-24 (UTC+8) makes `v0.17.2-261124`. This release corrects Windows console input handling in Mei and the cursor state used when the command menu replaces its draft. The wire stays at 80, `EVENT_LOG_V` stays 2, and the configuration formats stay at format 1.

### Mei and Calyx

- **Windows input follows the console-record backend.** Raw mode disables Quick Edit and virtual-terminal input, enables extended, mouse and window flags, and uses native input records for keys, clicks and resize events. The backend no longer requests Kitty keyboard, bracketed paste or SGR mouse protocols.
- **Replacing an editor draft resets its cursor.** Opening a command-menu choice no longer reuses a stale cursor and can complete `/quit` without panicking.

---

## 0.17.1

**sprawling 0.17.1**

The workspace manifest carries 0.17.1. Cutting it on 2026-11-23 (UTC+8) makes `v0.17.1-261123`, and this heading takes that tag when the release is cut. It corrects 0.17.0's distribution and the baseline a re-cut release tag verifies against, and publishes every channel from this tree. The wire stays at 80, `EVENT_LOG_V` stays 2, and the configuration formats stay at format 1.

### Distribution and verification

- **npm and crates.io publish from one tree.** 0.17.0's npm lacked the trusted publisher registration for `@sprawling/mei-windows-x64`, and crates.io received fourteen of twenty crates, so both channels carried a partial release of a tree that no longer matched its tag. All eight npm packages and every public crate now share 0.17.1.
- **A re-cut `v*` release tag verifies against the tagged commit's first parent.** The source graph took the event's `before` as its baseline, and a re-cut tag's `before` names the tag object it retired, which no ref reaches, so a fresh clone could not resolve it and every gate stopped on `E_CI_SOURCE` before running. The tag path now reads `HEAD^` whether the tag is new or re-cut, so the baseline cannot depend on an object the checkout does not have.

### Mei and Calyx

- **Mei redraws its terminal as an anchored viewport.** Each user turn survives, the composer stays at the bottom, and a resize repaints what was already written; the city console keeps its incremental main-screen frame. A Python call keeps its source and output and shows the elapsed-time line the city tool row uses, and Up and Down recall history only at the ends of the draft (#367).

### Design rules

- **The event-driven default is stated where the change workflow is read.** Tasks start from the one spawn point, and polling appears only where it is necessary to keep latency and overhead down (#372).

---

## 0.17.0

**sprawling 0.17.0**

The workspace manifest carries 0.17.0. Cutting it on 2026-11-23 (UTC+8) makes `v0.17.0-261123`, and this heading takes that tag when the release is cut. It records what landed after 0.0.17 and migrates the version protocol: the first component expresses maturity, the second the whole-repository release, and the third an individual package release. A whole-repository release synchronizes every public package; an individual package update uses the third component. Existing tags and releases remain available. The wire moves from 79 to 80, so reload a browser tab left open by the previous release. EVENT_LOG_V stays 2 and the configuration formats stay at format 1; a city written by 0.0.17 opens without a new migration. Stop the city and verify a restorable backup before updating.

### Version and distribution

- **The version protocol moves to `0.17.0`.** Current tags drop the separate stage infix, the status line carries only the version and build identity, and current documents no longer carry a stage ladder. Historical tags remain readable by update checks.
- **All public crates move to 0.17.0 together.** The corresponding npm packages carry the same three components and the release date. GitHub, npm and crates.io are updated by the curated release chain; existing releases are not deleted.
- **A curated tag now carries six archives.** Three sprawling archives are joined by Mei for Windows x64, macOS arm64 and Linux x64 musl; publication refuses an incomplete set (#312, #320, #322).

### Mei and Calyx

- **Mei's persistent Python3 tool restores observation on the host interpreter.** wasip1 is retired. Complete UTF-8 stdout and stderr up to 16 KiB return inline; larger or non-UTF-8 output stays complete on disk and returns only a notice and path. Expressions do not auto-echo, variables, imports and cwd survive calls, and an exception does not end the interpreter (#322, #327, #362).
- **Complete-log resume is broader.** Legacy tool names and string or content-block arrays, including media blocks, pass through unchanged; Python state itself is not restored (#322).
- **Mei's npm entry works through Bun on all three platforms.** One `mei` bin serves `bunx` and `npm exec`; a TTY opens Calyx, while `-p`, `--resume` and pipes stay headless (#312, #322, #361).
- **Calyx owns the interactive shell in Zig.** Rust retains the narrow city host; the same face serves the city console and Mei. OSC 7501 can report working, done, error and idle states without carrying prompt text (#312, #320, #327).
- **Mei speaks ACP over stdio**, and mid-task steers append to the latest tool result (#357, #358).
- **Mei's prompt and tool description now match executable behavior.** The description is generated from the same output budget as observation, and bilingual guides disclose the exact static request and interactive status boundary (#327).
- **Mei freezes workspace guidance and manages runtime and output lifetimes.** A new session reads only its top-level AGENTS once; resume never refreshes or backfills it. The lowercase python tool carries doctor-selected Python and uv versions. A current-version cache skips environment probes only while both recorded programs still exist as regular files; the first start of a version is serialised by an operating-system file lock that the system releases when its holder exits, private installation repairs missing or unsupported tools without changing global shell configuration, and probing runs isolated from the workspace. Inline captures are reclaimed, spilled paths remain valid across interpreter restarts and resume, and a failed append keeps the run's captures whenever the log may already name them.
- **The Python end-of-life table follows the official data.** Doctor's end-of-life instants are read from the `python-releases.toml` lifecycle file under `release_management/` in `python/peps`, and `Mei/spec/Environment.lean` prints the boundary vectors the Rust tests replay, so a change to either copy turns the other red.

### Repository and verification

- **Product roots are named explicitly.** `Sprawling/`, `Calyx/`, `Mei/` and `RefRain/` hold product sources, `Tools/` holds development tools, and residue checks reject retired paths (#313, #314, #320, #321).
- **Source cleanliness is executable.** Changed-file length and comment gates replace review-only limits, with no legacy waiver registry (#311).
- **Dependencies and actions move through their regular groups** (#317, #324).

### Known and unfixed

- Mei has no sandbox, permission prompts or undo. Use only disposable project copies and a separate, revocable, spending-limited API key.
- The Windows sprawling binary remains unsigned.
- Some refusals remain too broad and logs too sparse. Some workspace git conflicts can still stop a reply from being recorded.

## v0.0.17-Alpha-261115

**sprawling 0.0.17 mei**

Alpha, cut on 2026-11-15 (UTC+8) as `v0.0.17-Alpha-261115`. The workspace manifest carries 0.0.17; `kernel::release::MATURITY` owns maturity, and the release workflow supplies the tag to a released binary. It records what landed after `v0.0.16-Alpha-261110`. The wire and stored-data contracts do not change: WIRE_V stays 79, EVENT_LOG_V stays 2, and the configuration formats stay at format 1. A city written by 0.0.16 opens without a new migration. Stop the city and verify a restorable backup before updating.

### Behaviour changes

- **Archetype:Mei joins the workspace as an experimental, minimal Harness.** One mutable Anthropic Messages request, one serial feedback loop and one persistent Python interpreter per task make up the core. It has structured `E_MEI_*` diagnostics, bounded transport and interpreter cleanup, complete JSONL session recovery and no sandbox, permission UI, retries, compaction or native Windows support (#308, #309, #310).
- **`sprawling mei` reuses the console for live tasks and read-only replay.** `/new` creates an independent JSONL conversation without touching the old one; `/resume <path>` explicitly imports a complete log; only successful segments append (#308, #310).
- **The doctor recommends Sarasa Mono SC for Chinese and links every tool row to its release page** (#301).

### Distribution

- **Mei has independent release archives for macOS arm64 and Linux x64 musl.** Each carries the `mei` binary, its beginner guide and the licence; a native Windows archive is refused rather than claiming an unsupported runtime.
- **npm gains `@sprawling/mei` and two platform packages**, while crates.io gains `sprawling-mei`. All are projected from the same tag and archives as the existing `sprawling` channel. Platform npm packages publish before the two roots, and crates.io remains last because its versions cannot be replaced. New names are bootstrapped once by a person and then trusted to `release.yml`.
- **A curated tag carries five archives and attests all of them.** The release refuses to publish when either product is incomplete, and the sprawling loopback installer selects only its own archive.

### Fixes and repository work

- Mei's test gateway drains request bodies before answering, removing the non-200 race; output snapshots and TOML diagnostics are deterministic, and diagnostic-only history serialization leaves the success path (#309).
- The release notes generator compares with the newest curated tag rather than a nightly, and the repository gains its code-change workflow and the shipped-skill licence notice (#305, #306).
- Dependencies and actions move through the patch-and-minor group (#299, #303).

### Known and unfixed

- Mei is an academic POSIX prototype with no internal isolation. Use only disposable project copies and a separate, revocable, spending-limited API key; Windows use belongs in WSL or another POSIX environment.
- Some refusals remain too broad and logs too sparse. Some workspace git conflicts can still stop a reply from being recorded.

## v0.0.16-Alpha-261110

**sprawling 0.0.16 wonderer**

Alpha, cut on 2026-11-10 (UTC+8) as `v0.0.16-Alpha-261110`. The workspace manifest carries 0.0.16; `kernel::release::MATURITY` owns maturity, and the release workflow supplies the tag to a released binary. It records what landed after `v0.0.15-Alpha-261102`. The wire moves from WIRE_V 74 to 79, once for each push in which its shape changed (`Sprawling/wire/Spec.lean` D1): 75 when model generation settings began to freeze with the session (#251), 76 when Paper Mono opened the page with a fallback chain and six switches (#255), 77 when a workspace could be imported from this computer and a skill library mounted whole (#271), 78 when the talk box was pinned across tiers and a building kept a context lock in `RULES.toml` (#290), and 79 when a stopped run began to name its error (#295). `EVENT_LOG_V` stays 2 and the configuration formats stay at format 1, so a city written by 0.0.15 opens without a new migration. Keep the backup the [update guide](getting-started.md#updating) asks for before updating.

### Behaviour changes

- **Paper Mono replaces Maple Mono, with a fallback chain and six switches.** The settings page picks any installed face in its own shape, with one live preview (#255, #289).
- **The settings tree is reorganised around a home.** Provider setup is stepped, the catalog has its own panes, and the cost meter reads as a coin (#272, #278, #288).
- **A sub-agent is a chosen provider, model and effort.** The workspace names the models a run may use, and the parent names only the difficulty (#253, #287).
- **A building's tools can be set before its first run**, and a building keeps a context lock in `RULES.toml` (#286, #290).
- **A `read` answer carries a picture inside one size ceiling**, and a picture bound for a provider is fitted to that model's limits (#269, #285).
- **The sent conversation joins the frozen prefix**, and generation settings freeze with the session (#251, #266). A tool's picture rides the host's tool message (#277).
- **A stopped run names the error that stopped it**, and a nested repository's work enters the checkpoint (#295).
- **A workspace is imported from this computer, a skill library mounts whole, and a room name is explained** (#271). A session switch lands in the box rather than the title (#274), and the composition ring opens a report from the Ledger's bytes (#273).
- **A curated release takes the nightlies it contains** (#281).

### Fixes

- Keyboard setup, quiet thinking and visibly fresh sessions (#239); press feedback, a wear bar, the mic icon and uncrowded menus (#276); a growing reasoning paints once per frame (#280).
- Entropy findings no longer block runs (#268), and settings picks keep their branch while import skips `.git` (#292).

### Known and unfixed

- Some refusals are too broad: a tool call needs a structured refusal that explains the cause and names the recovery. The logs carry too little, where input and state changes should be recorded, and several translated names read poorly. The author resolves them one at a time in the next versions.
- In some workspaces a git conflict stops replies from being recorded; the cause is still to be found.

### Toolchain, CI and repository gates

- **CI runs narrower.** Path filters and parallel gates decide what a change runs, macOS `core` leaves the pull request, the release cache is warmed on main, and the Miri gate is retired (#275, #279).
- **The standing documents move under `docs/`**, while `AGENTS.md` keeps the judgment (#238); every crate README states what its crate does (#250).
- **The Python guest carries its standard library** (#259), and one engine family serves every sandbox with no advisory exemptions.
- **Dependencies.** `zip` moves to 9.2.1 (#237), `wat` to 1.263.0 (#233), `toml` (#249) and `taiki-e/install-action` (#231, #283) move with them.
## v0.0.15-Alpha-261102

**sprawling 0.0.15 henceforth**

Alpha, cut on 2026-11-02 (UTC+8) as `v0.0.15-Alpha-261102`. The workspace manifest carries 0.0.15; `kernel::release::MATURITY` owns maturity, and the release workflow supplies the tag to a released binary. It records what landed after `v0.0.14-Alpha-261027`. The wire contract moves: WIRE_V goes from 70 to 74, so a browser tab left open by 0.0.14 is refused rather than misread — reload it against the new city. The stored-data contracts do not change: EVENT_LOG_V stays 2 and the configuration formats stay at format 1, so a city written by 0.0.14 opens without a new migration. The default port moves from 8787 to 2501. Keep the backup the [update guide](getting-started.md#updating) asks for before updating; the compatibility limits already documented for 0.0.14 itself are unchanged.

### Behaviour changes

- **Maple Mono replaces Geist Mono for reading text, and the doctor offers the wider NF CN build instead of bundling it.** The official CJK build reads Chinese, Japanese and Korean with the same letterforms and warms the whole visual style; the NF CN character set is several times larger than this project, so every archive would carry several times itself in font. The preference answer and the frame set move with the offer, and the wire moves with them (#219).
- **Connectors and skills are pinned references, and one catalog edits them.** The catalog saves connector and skill pins as versioned references with digests, refuses an external pin no read can answer, and records the pin, drift, save-order and digest decisions in its SPEC. The sessions answer owns parentage, branch origins and a valid tail, so a reload or a truncated hot view cannot change the tree; an attached endpoint manages its provider's models in its own rows; a corrupt CAS object gains a recovery-only repair write that verifies before it replaces; and a skill package gains one canonical manifest, validated by the kernel, with a package digest taken over the manifest itself (#228).
- **The default port is 2501, with every reader and quote moved off 8787.** A bookmark, script or client that names the port names the new one; the wire and the saved-data formats are untouched by the move (#226).

### Toolchain, CI and repository gates

- **The typecheck lane drops ts-go for `bun check` beside svelte-check classic.** (#227)
- **Commit subjects read CS<stage>.<index>.** The commits judge, its SPEC and the dependabot prefix follow the CS spelling, and the contributor workflow reviews a design before the final check (#222).
- **Dependencies and actions.** `zip` moves to 9.1.0 (#210); `self-replace` and `taiki-e/install-action` move (#214, #211, #223); the patch-and-minor group lands three updates (#224).

## v0.0.14-Alpha-261027

**sprawling 0.0.14 still walking**

Alpha, cut on 2026-10-27 (UTC+8) as `v0.0.14-Alpha-261027`. The workspace manifest carries 0.0.14; `kernel::release::MATURITY` owns maturity, and the release workflow supplies the tag to a released binary. It records what landed after `v0.0.13-Alpha-261026`. The wire and stored-data contracts do not change: WIRE_V stays 70, EVENT_LOG_V stays 2, and the configuration formats stay at format 1. A city written by 0.0.13 opens without conversion or a new migration, and there is no protocol-driven requirement to reload a 0.0.13 browser tab. Most of the diff is mechanical client formatting rather than behaviour change. Keep the backup the [update guide](getting-started.md#updating) asks for before updating; the compatibility limits already documented for 0.0.13 itself are unchanged.

### Behaviour changes

- **One layer table puts composer popovers above the content they open over.** The theme owns the order of the client's positioned surfaces, so the permissions panel and model picker no longer share an arbitrary z-index with the address line. At the former intersection, the address no longer paints through the permissions control or intercepts its press. The change is client-only and adds no Main button (#201, #205).
- **Workspace creation, adoption and switching are discoverable on city and hall, with `/cd` for building-level navigation.** Both pages link to the existing raise page; the hall switcher opens an established building or pre-fills an adoptable folder. Bare `/cd` opens the city, an established top-level name opens its building, and an adoptable or unknown top-level name opens its prefilled raise page. `/cd` only navigates and pre-fills: creation and adoption still happen only after confirmation on the raise page, and room addresses, malformed input and extra arguments do nothing. The wire, saved data, overwrite protection and the meanings of `/room` and `/raise` are unchanged (#202, #205).

### Toolchain, CI and repository gates

- **Bun 1.4.4 has one version authority.** `RefRain/package.json` supplies `packageManager` to every CI `setup-bun` call and to the Nix build, which fetches that release instead of using nixpkgs' Bun 1.4.2. The Bun types move to 1.4.4 (#206, #207).
- **`bun fmt` and `bun check` join the required checks.** The root `bunfig.toml` formats code at rustfmt's 100-column width; Markdown and TOML stay outside its scope, and generated files and recorded fixtures keep their bytes. `bun check` supplements TypeScript checking and does not replace `svelte-check`, which still reads Svelte components. ESLint caches across runs. The `wording` waiver and `artifact` shim readers now read structure rather than depending on line layout, and the generated `RefRain/src/wire.ts` is excluded from the formatter (#203, #207).
- **The release guide states the trusted-publisher prerequisite.** Every new publishable package must be registered on crates.io as trusted to this repository's `release.yml` before CI can publish it; a missing registration fails with 403 after the other channels stand, and registering it then rerunning the failed job finishes the pending packages without a new tag (#204).
- **Dependencies and actions.** `uuid` moves to 1.29.0 (#200); `taiki-e/install-action` moves to 2.87.31 and `cachix/install-nix-action` to 31.11.3 (#199).

### Known and unfixed

- The Windows binary is still unsigned. The SignPath Foundation has not issued the project's certificate; `release.yml` signs through SignPath once the certificate and policy are available.
- Forking a session that contains tool calls still fails on an endpoint of the Anthropic dialect: the Ledger stores the provider's tool call id redacted as `secret:redacted/<hash>`, the rebuilt history sends that id, and Anthropic refuses an id outside `^[a-zA-Z0-9_-]+$` with a 400, so the run ends cancelled. 0.0.13 behaves the same way, and the proposed fix in #189 is not included in this release. An endpoint of the OpenAI dialect accepts the redacted id, and a new session is not affected (#185).

---

## v0.0.13-Alpha-261026

**sprawling 0.0.13 odyssey**

Alpha, cut on 2026-10-26 (UTC+8) as `v0.0.13-Alpha-261026`. The workspace manifest carries 0.0.13; `kernel::release::MATURITY` owns maturity, and the release workflow supplies the tag to a released binary. It records what landed after `v0.0.12-Alpha-261017`. The wire moves three times, from WIRE_V 67 to 70, because frames changed shape in this release (`Sprawling/wire/Spec.lean` D1): 68 when `CreateBuilding` gained `rules`, `BuildingProgress` gained `adoptable` and `Query::Template` was added (`wire` D59, #169), 69 when `Query::Layers` and the `PutPrompt` command were added (`wire` D60, #172), and 70 when `Query::Catalog` was added, `ConfigureBuilding` came to carry one `BuildingSettings` and `PrefixAnswer` gained `tools` (`wire` D61, #174). `EVENT_LOG_V` stays 2: a line written by 0.0.12 reads unchanged, and the keys this release adds to the Ledger are optional and absent from older lines — `rendered` and `shown_bytes` on `tool_result` (`kernel` D64), `hash` on each `prompt_assembled` source row (`runtime` D105), `tools` on `prompt_assembled` (#174), and `at` and `removed` on `governed_document_written` (#172). No numbered snapshot version moved, but a views snapshot is accepted only under the binary's version and the encoding of the views, and both move in this release, so the first open under 0.0.13 folds the views once from the start of the Ledger. A city written by 0.0.12 opens without conversion, but its first open under 0.0.13 can change three things on disk: an unnamed city kept beside the binary moves under the home directory, `~/.sprawling/config.toml` gains a `city` line, and an unedited `City.md`, `MAYOR.md` or `CLERK.md` is rewritten to this release's default text. Keep the backup the [update guide](getting-started.md#updating) asks for before updating.

To bring a city that 0.0.12 kept in `city/` beside its binary, start the new binary from that same folder with no path, as `sprawling` or `sprawling up`: when the person's configuration names no city, it renames the folder to `~/sprawling/city`, re-points the city's worktrees and writes the new path into the `city` line, so the move happens once. A new binary unpacked into another folder does not look for the old city, and its first screen offers to start an empty one at `~/sprawling/city`; type the old city's folder there instead, which writes it into the `city` line, or open it for one launch with `sprawling up <folder>`, which writes nothing. A city on another volume than the home directory is not moved: it opens where it is, and that folder is written into the `city` line (#167). The rewrite of `~/.sprawling/config.toml` keeps every section and key and drops its comments and layout (`Sprawling/accounting/spec/Person.lean`). An `[[mcp]]` server labelled `computer`, `media`, `record`, `skill`, `sprawling` or `web` is now refused with `E_CONFIG_INVALID`, because those names are the city's own tool namespaces; rename the label.

Going back to 0.0.12 is not promised, and four differences are known. A 0.0.12 binary looks for an unnamed city beside itself, so a moved city has to be named with `sprawling up <folder>`. It ignores `rendered` and draws every tool result as payload JSON, so a session resumed or forked under 0.0.12 shows the model its V2 or V3 results as JSON rather than the text it read when it acted, and the history the model sees after the downgrade differs from the one it worked from. A `CONFIG.toml` that carries `[catalog]`, which the building page's capabilities section writes, is refused by 0.0.12, which reads every key it does not know as an error. And the `MAYOR.md` and `CLERK.md` copies 0.0.13 brought forward no longer hold the `<plan>` and `<seen>` sections, which 0.0.12 reads from those files rather than from its binary, so a 0.0.12 Mayor and clerk would run without them; these last two points are inferred from the 0.0.12 source and were not run.

### Behaviour changes

- **A city lives under the home directory, and its configuration files carry a format.** Without a folder on the command line, the city opened is the one the top-level `city` line of `~/.sprawling/config.toml` names, which must be an absolute path, and otherwise `~/sprawling/city`; the first screen writes the city it starts or takes over into that line (`Sprawling/app/spec/Firstrun.lean` §8-8, `Sprawling/accounting/spec/Person.lean`). The city no longer lives beside the binary, because an update unpacks the new binary into another folder and the old city was left behind. The move of a city kept beside a 0.0.12 binary takes the Ledger's writer lock to learn that no city runs from the old folder, re-points the worktrees libgit2 recorded by absolute path, and writes `gitdir` last, so a relink cut short is picked up again (#158). Every `CONFIG.toml`, every `RULES.toml` and the person's configuration may carry a top-level `format` number: a file without one is format 1, a file newer than the binary is refused before any other key with a request to upgrade instead of an unknown-field error, and an older file is brought forward by a ladder of rungs when the city opens, its original bytes first copied into `~/.sprawling/backups/` rather than beside the file, because a building's root is often the person's own git repository (`city` D28). The ladder is empty in this release, every file kind is at format 1, and a file already at the current format is never written, because 0.0.12 refuses `format` as an unknown key.
- **Default prompt text belongs to the binary, and City.md, model notes and AGENTS.md come in layers.** The default text of `City.md`, `MAYOR.md` and `CLERK.md` is held by the binary: when the city opens, a copy byte for byte equal to any default this repository ever shipped is rewritten to the current one, a copy the person edited is kept and named in diagnostics, and a missing copy is laid down (`city` D29). The Mayor's procedure and both seats' prohibitions are binary text placed before and after the persona, and `MAYOR.md` and `CLERK.md` keep only the persona's sections, because a tool parameter that changes could never reach the copy in an old city (`city` D30). A building may keep its own `<building>/.sprawling/City.md` and its own model note at `<building>/.sprawling/models/<provider>/<model>.md`; each replaces the city's file rather than joining it, and sits in the reserved subtree because the building root belongs to the project (`city` D31). The `AGENTS.md` of every level from below the building root down to the run's room joins the resident slot, nearest the building first, so the city and building slots stay byte-shared. The building slot now opens with the building's address rather than the room's, as `runtime` D97 already required, so the prefix bytes of a building's rooms differ from 0.0.12's and the first request after the update writes a new cache entry. Every `prompt_assembled` source row carries the BLAKE3 of the bytes it kept, and a rebuild names the row that drifted (`runtime` D105). A building `City.md`, model note or `AGENTS.md` that exists and does not read refuses the run with `E_STORAGE_FATAL` naming the path, instead of being left out without a word (#157).
- **One versioned renderer draws every tool answer the model sees.** The live turn and the rebuild a branch or a resumed session opens with both call `runtime::rendering::shown`, and each `tool_result` records the version that drew it; a line without one reads as V1, the payload JSON every earlier release showed, so a session written by 0.0.12 reopens with the history its model read (`runtime` D107, `kernel` D64). V2 draws `read`, `search`, `tool` and every refusal as text, and V3 keeps those shapes while counting every displayed line number from 1 (`runtime` D119, #194); every other tool, `exec` and connector answers included, still arrives as JSON. A `read` answer is a header, `<path> lines <a>-<b> of <total>, next <k>`, then the text with a `<n>|` mark on its first line and on every line whose displayed number is a multiple of ten. A refusal is one line, `E_CODE action: subject; recovery`, followed on the same line by nearby names, the retry advice and, for a door's refusal, the rule, the violation and the alternative. Search groups content hits by file and marks each hit block as a `read` from its first line would, so a passage copied from a hit still edits: `edit` first matches `old_string` as written, and only when that matches nothing does it remove the marks whose position the file confirms (`runtime` D108). The Ledger's numeric offsets and hit lines remain 0-based, because their recorded meaning cannot change under an older renderer; a V2 line keeps its 0-based display and a V3 line adds one only when drawn. Over the first 512 lines of six repository files, counted with o200k_base as a stand-in tokenizer, the V2 `read` text was 4.4% smaller than the payload JSON it replaced, which still carried the version string, and a refusal fell from 45 tokens to 20 (#160).
- **`read` opens a model-chosen file once and judges the handle it reads from.** The city root is resolved once when the tool is built (`Sprawling/runtime/spec/Tools/ChosenPath.lean` D112), instead of on every call. On Windows the engine asks the open handle where the file really lies and judges that place; on Linux it judges the resolved path, opens it and checks the handle through `/proc/self/fd`; other platforms keep the judged path. A read the handle cannot finish — an error, a directory, bytes that are not UTF-8 — is answered again by the judged path, so every refusal is the one a model saw before (`Sprawling/runtime/spec/Tools/Read.lean` D113, #159). Since #165, `read` computes no BLAKE3 and its answer carries no `version`. Its call takes `file_path`, an optional `offset` and `limit`, and the requested `offset` is a line number counted from 1, with 0 read as the first line; a call using the retired `path` spelling is refused with the new names in the recovery (`runtime` D114, D119, #194).
- **`edit` is admitted by what the run has read, and `base_version` is gone.** `edit` takes `file_path`, `old_string`, `new_string` and an optional `replace_all`: the old text must match exactly once, or `replace_all` changes every occurrence, while zero matches are refused and multiple matches without it return the count (`runtime` D114, #190). Each run keeps in memory a stamp — length, last write time and file identity — of every file it has looked at, where a look is a whole answer that was not cut short or a window asked for with `offset` or `limit`. An edit of a file this run has not looked at is refused with `E_INVALID_ARGS`; an edit of a file somebody wrote after the run's last look is refused with `E_VERSION_CONFLICT`, and the refusal shows the passage around `old_string` as it now reads, which counts as a look, so the model retries against it without reading the whole file again; `old_string: ""` creates a file only where none stands. Admission, the bytes and the write happen under a city-wide lock per path, compared with case folded; `exec` and the person's editor do not take it. Stamps are not written to the Ledger, so a resumed session, a fork, a successor and a delegated child read before they edit. `plan finish` takes the path of the file that shows the work and pins it to a Locator through the same read bound as `read` (`runtime` D106, `collab` D20, `kernel` D27, #165), and the Mayor's procedure teaches this contract (#166).
- **`exec` takes `command` or `python`, and a building without a shell reads a command as a program and its arguments.** Exactly one of the two is given, with `where: sandbox` as the default and `where: host` asking to run outside confinement; the Python arm has no host form. With `[sandbox] shell = true`, the command goes to the configured interpreter; without it, quotes group arguments and unquoted pipes, redirection, expansion and wildcards are refused instead of being passed to the program as arguments, because that would run a command the model did not write. The retired `arm` spelling is refused with the new names in the recovery (`runtime` D114, D118, #190).
- **`search` takes a ripgrep regular expression, and a glob alone finds files by name.** `pattern` is matched one line at a time by the `regex` crate, which never backtracks; `output_mode` is `files_with_matches`, `content` or `count`, with `-i`, `-A`, `-B`, `-C` and `context` from Claude Code's Grep shape. A glob without a pattern lists matching file names, so a separate filename-only tool is unnecessary. `multiline`, `type`, a nonzero `offset` and a pattern that spells a line break are refused rather than allowed to produce a misleading answer, while `-n`, `-o` and `head_limit` go unread (`runtime` D117, D120, D121, #196).
- **One `tool` tool reaches the catalog, and the dormant index gives each namespace one line.** `tool` with the ops `list`, `find`, `detail` and `run` replaces `describe` and `call`; `find` grades whole name, name prefix, name substring and body substring in that order, and answers at most eight hits grouped by namespace, with no corpus statistics, so a query ranks the same in every building. A namespace is given by the assembler that admits a tool rather than read off its name, and one MCP server with two hundred tools now takes one index line instead of the whole 1 KiB index (`runtime` D110, #163). Sessions written before keep `describe` and `call` calls in their history, and the gateway sends them as recorded. `collab` D21 records the decision to add no bidding, notice board, personal weight or reputation: residents reach each other directly, and contention is settled by claims.
- **The Python guest is compiled once and held to its run's ceiling, and heavy work queues past one machine budget.** Every bench shares the process's one wasmtime engine and one slot holding the guest last compiled, recognised by path, length and modification time, instead of compiling the guest on every call (`runtime` D101). The guest's memory is held to its run's `[core] memory_bytes`, the ceiling the run's processes already had, and growth past it reports `memory_ceiling: hit` (`runtime` D102). A run with a memory ceiling reserves that many bytes from one machine budget for each foreground command and each Python call, in the order they asked, with no backfilling, so a large compile cannot wait without bound behind small commands; a reservation larger than the whole budget runs alone (`runtime` D103, D104). The budget is the top-level `memory` of `~/.sprawling/config.toml`: `"auto"`, the default, is physical memory less 2 GiB for the operating system, 400 MiB for the browser tab that shows the city and the city's own resident budget, and a whole number is bytes (`Sprawling/app/spec/Serving/Memory.lean` §8-173). A call that had to wait carries a new key in its exec result, `memory_wait`, with `ahead`, `held_bytes`, `budget_bytes` and a `detail` sentence; a call that started at once carries none (#162).
- **The conversation has no head, and its room is written once, in the box's placeholder.** In zen and blend, while the box holds no words its placeholder reads `to <building>/<room> · #<session>…`; the address in it is a button that opens the command palette, which lists this room's sessions first, five while nothing is typed, and the words around it let a press through to the box. The line goes as soon as the box holds words, input-method composition included, and comes back when the box is empty; a past session, which has no box, writes its address at its head. The workspace chip that named the room before the first send is retired, so the room is written once per screen (`RefRain/Spec.lean` 4-10a, #161, #164, #176). A finger or pen opening focuses the palette itself, so a phone's soft keyboard does not cover the list, while keys and the mouse still land in its text box (4-64b). Who is listening moves from the chip's menu to the foot of the palette's list, drawn only while nothing is typed, and a run not yet told is left out (`RefRain/Spec.lean` D36). A failed tool line says why it failed, with the error code's heading, and the reason stands at the end of the subject's cell so every line's time stays in one column (4-44). Switching between light and dark runs inside a view transition rather than repainting in one frame, and the settings row wraps on a narrow screen instead of cutting the model name.
- **The panorama workbench keeps the conversation rather than a second timeline, and moments on a screen use local time.** The timeline remains on the run page, where timings are the subject; message heads and tool rows keep their moments, a turn that only calls tools is read through those rows, and the inspector's terminal and a building's commit row follow the same local-time rule. The UTC instant remains in each element's `datetime` attribute, so the visible text is not a second time standard (`RefRain/Spec.lean` 4-44, 4-45, 4-47, 4-59, #195).
- **A raise page builds a building or adopts a folder that is already there.** `#/raise` and `#/raise/<address>` take the address, the template (minimal or confidential) and the `RULES.toml` that template would write, and send one `CreateBuilding`; `/raise` with no words opens the page, and `/raise <address>` still raises in one step. The rules box is filled from the city's own bytes for that address and template, and starts over from them when either changes, so rules edited for the ordinary template cannot be sent under the confidential one. Before the press, the address field says whether the address will be built, adopted or refused. The city decides between building and adopting by looking at the disk, and evaluates written rules before it lays anything out, so a refused text leaves nothing behind (`city` D32, #169, #171). On the city page, a folder the city can adopt reads "not adopted" in the building table and its panel links to the raise page. `sprawling adopt` takes the same path.
- **A conversation can be carried to another room, and work is the page's first mode.** The command palette lists the rooms that can take the current conversation, and a new address typed in the box; picking one opens a branch session there, and a row that cannot take it says why before it is pressed: the room itself, a building, or a room with a run working. The row keeps the palette open until the city answers, then says the branch is opening or why it was refused (#169, #171, #186). Work is the first mode the page offers, as on the command line and in the console, and the Mayor's opening teaches editing files, which a chat run is refused (#169).
- **`/new` and `/compact` wait for the city.** They go through the same door as a branch, so main moves only once the city has opened the new session; a refusal leaves main where it was, and the place that asked says why and what to do (`RefRain/spec/Views/Talk/Branching.lean` D100, #171, #179).
- **The building page shows what a room's next run is told, and takes whole-document steps on it.** A prompts section lists every prompt document of the next run in a room, in send order, with its prefix slot, its layer (city, building or room) and whether it is sent, replaced by a nearer document, absent, or withheld with a reason, and shows the bytes each slot of the room's newest run was sent, with a link to that run's prompt lens (`RefRain/Spec.lean` 4-50, `wire` D60). Each document offers open, start a copy at this layer, remove this layer's copy, and restore the default; the last two ask first, and a step on a file that changed since the page read it is refused with `E_VERSION_CONFLICT`. The default text of `City.md`, `MAYOR.md` and `CLERK.md` is listed as one more version, so "compare with default" is RefRain's two-version comparison. Word-by-word edits stay in RefRain, which now saves the city's prompt documents and judges a save to `MAYOR.md` by its identity area (`city` D33, #172). A model note for a model id with a slash, as gateways name the models they forward, is one note under the provider's directory, which the page lists and changes (#179).
- **A building decides how each tool reaches its runs.** `[catalog.tools]` and `[catalog.namespaces]` map a tool or a namespace to `"core"` (sent in every request), `"dormant"` (listed in the dormant index and fetched on demand) or `"off"` (not admitted). Only the city's `CONFIG.toml` and a building's may state them, because the tool array sits ahead of the system prompt in a provider's cache; each table is frozen on its own, so a building that turns one tool off follows the city for the rest. A tool reads, in order, the building's tool key, the building's namespace key, the city's tool key and the city's namespace key, and otherwise keeps its built-in default; `tool` and `read` are always `core` (`runtime` D111, `city` D34). Every run records its tool table, `off` tools included, in `prompt_assembled.tools`. The building page's capabilities section replaces the skills section: it edits the table for the building or as the city default, shows the bytes the newest run carried and what a draft would change, and how often each tool was used over the building's last 50 runs; skills are listed below it, read-only, with a link to the rules that admit them (`accounting` D55, #174). The prompt lens draws the tool table before the City segment. The dormant index now opens the skills with one line saying what a skill is, `- skill (N): the steps this building follows for a kind of work` (#188), and the `sprawling` namespace's line reads "talk to other residents, split and hand off work, see your run" whole instead of being cut at the index's 64 bytes (#179).
- **The static Linux archive allocates on jemalloc.** The `x86_64-unknown-linux-musl` build uses jemalloc with background threads, because musl's allocator keeps one lock for every thread; glibc, macOS and Windows keep the allocator their platform ships (`Sprawling/app/spec/Serving/Memory.lean` D102, #146).

### Fixes

- A building whose `CONFIG.toml` stated `[search]` or `[catalog]` refused every dispatch at the building's own address with `E_CONFIG_INVALID`, because the session's own file was read at the room's rung; it is now read at the rung the ladder gives it (#174).
- A city first served with `SPRAWLING_MODEL_URL` never showed the environment's endpoint: the settings page listed no endpoint and the model picker beside the composer was missing, on that start and every later one. The Ledger was complete and only the views missed the lines written while the city opened; the views now attach before those lines are written, and the fold from the start of the Ledger that the first open under 0.0.13 makes brings such a city's views back whole (`Sprawling/app/spec/Assembly/Listening.lean` D81, #178).
- Accepting a proposal card on a prompt document now passes the same check as saving it, so an accepted card can no longer leave `MAYOR.md`'s identity area unreadable (#179).
- A room whose `AGENTS.md` is a directory refused every run in that room, on Windows with a permission error that named no cause. The room's `AGENTS.md` chain is now read through the same read bound as the `read` tool: a directory, or a link the bound refuses, is withheld with its reason and the room opens, while a file that is present and cannot be opened still stops the run (#172).
- `/raise` on a folder that already existed recorded `adopted: false` and took no base checkpoint; it now adopts the folder (#169). An adoption whose base checkpoint is refused now removes the `RULES.toml` it wrote, so the folder waits to be adopted again instead of refusing the next press as "already has rules" (#171).
- A conversation carried to a room that refused it was lost without a word, because the palette closed before the city answered (#171). `/compact` no longer stops a run while another session is opening, which left the replacement session never opening, and the prompt cards no longer keep an old version after a step, which made the next step refused (#179).
- The city page's two time scales line up on one vertical; the raise page fills its column; the carry list no longer cuts room names to "garden/…"; the raise page no longer offers the folder already in its address box, and pressing a waiting folder puts the caret in the address box instead of at the top of the page (#186).

### Security

On Windows and Linux, `read` judges the place its open handle really reads from, so a link swapped between the judgement and the read can no longer move the read outside the city or into a confidential building (`Sprawling/runtime/spec/Tools/Read.lean` D113). `edit` checks for a link before it asks the stamps and again right before the rename, because the wait for the lock and the read sit between the two, and an edit through a link is refused as a link rather than as unread (`runtime` D106). An MCP label can no longer take one of the city's reserved namespaces, so `tool list sprawling` cannot present an outside server's tools as the city's own; the configuration layer refuses it on both its read face and its write face. A model note's location is spelled as an address before it becomes a path, so a model id with a `..` segment names no note rather than a file outside the reserved subtree. A building's own `City.md` and model notes sit in the reserved subtree, which no write domain reaches, so a resident cannot rewrite what it is told. Two gates were loosened, each in a commit of its own that carried the `Verdict: user-approved` trailer on its branch: `color` skips `Sprawling/app/tests/cities/`, whose fixture city is the 0.0.12 release's output and not a client of this tree (`Tools/xtask/Spec.lean` §8-8), and `render` admits the first standing control inside the conversation's `<header>`, the address line, as part of the box's group, while a second one is still a fixed bar (`Tools/xtask/Spec.lean` §8-51). The squash merges of #158 and #161 folded those commits into one commit each on main, which carries the gate change beside the source it judges and no trailer.

`wasmtime` and `wasmtime-wasi` move together to 48.0.7 for GHSA-9pvw-hwfg-92h5 (RUSTSEC-2026-0378), and the manifest floor and the Sandbox decision move with them; the runtime compiles core modules and links wasip1 only, so as far as the code shows the advisory does not reach it, and the floor moves because it states that every fix of the line is present (#175). `ctutils` moves to 0.4.5, `rustls-webpki` to 0.103.16 and `webpki-root-certs` to 1.0.11, past RUSTSEC-2026-0385, -0382 and -0383, with only `Cargo.lock` changing (#187). Dependabot no longer ignores the major versions of `wasmtime`, `cap-std` and `cap-fs-ext`, so every release it proposes arrives as a pull request, and a major that does not compile here stays unmerged until the code moves to it; that change to `.github/` carried the `Verdict: user-approved` trailer (#175). The nightly advisories job, when it is red, opens one issue for each advisory the lockfile is exposed to, unless an issue with the same title is already open (#188).

### Measurement

No release build of 0.0.13 was measured. The readings below come from the pull requests, on unoptimized builds, and are directions rather than results. On a Windows x86_64 desktop with 16 cores and other builds running, the p50 of one `read` of a warm 20 KiB file through the old judged path's resolutions was 406–479 µs, against 89–114 µs for an open plus the handle's location; a reply of one `read` call took about 0.5 ms of a 26 ms gap between requests, with the durability barrier about 4 ms, so the read is not where the end-to-end time goes; and a read right after a write waited about 51 ms on both paths alike, which is inferred to be an on-access scan and was not profiled (#159). The test `a_read_costs_within_a_bound_of_a_resolved_read` holds the handle read within 1.5 times one `canonicalize` plus a bare read, registered as `[read_handle_ratio]` in `Tools/xtask/budgets.toml`, and read 1.2 against 2.7 for the old path; its wall-clock readings are owed to a release measurement. On a 16-thread probe, whose machine the pull request does not name, three allocation-heavy workloads fell from 1747 / 10338 / 3454 ms on musl's allocator to 174 / 244 / 247 ms on jemalloc (5 rounds, median), while one thread was only 22% slower on musl's allocator, which places the gap in lock contention; mimalloc was rejected because it held 212 MB against jemalloc's 4.6 MB after the same workload (#146).

### Toolchain, CI and repository gates

- `[read_handle_ratio]` is gated in the default test suite, so every CI run holds the read's cost at 1.5. The `lexicon` gate refuses the type name of the retired `describe` tool and points to `ToolTool`. `Sprawling/app/tests/cities/v0.0.12` holds a city the 0.0.12 release binary wrote and served once, kept byte for byte by a `.gitattributes` line, and `Sprawling/app/tests/previous_release.rs` moves it home and opens it the way `up` does; it has no conversation and no spare worktree, so the worktree half of a move is covered by the storage test alone.
- Three runtime decisions shared a number with another: the renderer's two decisions and the search modes are now D107, D108 and D109, and the decision table in `Sprawling/runtime/Spec.lean` lists all three. Nine more numbers each headed two decisions across the parts of one specification; each second decision moved to its specification's next free number with every comment that cites it, and the `spec` gate now refuses a number that heads two decisions in one specification (`Tools/xtask/Spec.lean` §8-42, D41, #188).
- `just walk` photographs the real screens: it raises a throwaway city under `target/walk/` that the stand-in provider answers, serves and pairs it as a person would, and keeps every page and a few pressed states as PNG files at three window sizes in both lightings, with an index. No gate runs it; a person reads the pictures (#177).
- `RefRain/bunfig.toml` makes `bun add` and `bun update` wait three days for a newly published package version, as Dependabot already does for every other ecosystem; `bun install --frozen-lockfile` installs what `bun.lock` pins, so CI is unaffected (#170).
- Dependabot moved `tokio` to 1.54.1 (#182), `wat` to 1.262.0, `zip` to 9.0.5 and `find-msvc-tools` to 0.1.15, and the actions `Swatinem/rust-cache` to 2.9.3, `taiki-e/install-action` to 2.87.30, `rust-lang/crates-io-auth-action` to 1.0.6 (#181) and `cachix/install-nix-action` to 31.11.2; `tikv-jemallocator` and `tikv-jemalloc-sys` move as one group. `comrak` moves to 0.57.0, whose two new comment nodes come only from an extension the Markdown lowering leaves off and are reported as unsupported (#184), and `vt100` moves to 0.18.1, a dev-dependency only the console leaf's screen tests read (#155).

### Known and unfixed

- The Windows binary is still unsigned. `release.yml` signs it through SignPath between the build and the pack while the repository names a signing policy, and a tag push then accepts only a Valid, timestamped signature; the SignPath Foundation has not issued the project's certificate yet, so this release names no policy and ships unsigned.
- Forking a session that contains tool calls fails on an endpoint of the Anthropic dialect: the Ledger stores the provider's tool call id redacted as `secret:redacted/<hash>`, the rebuilt history sends that id, and Anthropic refuses an id outside `^[a-zA-Z0-9_-]+$` with a 400, so the run ends cancelled. 0.0.12 fails the same way; an endpoint of the OpenAI dialect accepts the redacted id, and a new session is not affected (#185).
- A history that holds `describe` or `call` calls is sent as recorded, although neither tool is in the request's tool list any more; whether every provider accepts tool names absent from that list is not verified.
- V2 and V3 cover `read`, `search`, `tool` and refusals, with V3 counting displayed lines from 1; `exec` and connector answers still reach the model as JSON, and an offloaded output does not yet show its path, size and tail.
- A call waiting for a reservation does not see a halt until it starts, browsers the city starts do not reserve, and the page does not show the line; only `memory_wait` in the result says that a call waited (`Sprawling/app/spec/Serving/Memory.lean` §8-173).
- A new binary unpacked into another folder does not find the city 0.0.12 kept beside the old binary; the first screen or `sprawling up <folder>` names it, as above.
- Writing the `city` line rewrites `~/.sprawling/config.toml` without its comments and layout.

---

## v0.0.12-Alpha-261017

**sprawling 0.0.12 daybreak**

Alpha, cut on 2026-10-17 (UTC+8) as `v0.0.12-Alpha-261017`. The workspace manifest carries 0.0.12; `kernel::release::MATURITY` owns maturity, and the release workflow supplies the tag to a released binary. It records what landed after `v0.0.11-Alpha-261009`. The wire moves twice, from WIRE_V 65 to 67, because frames changed shape in this release (`Sprawling/wire/Spec.lean` D1): 66 when `CostAnswer` gained the keep-warm renewals, and 67 when `AttachEndpoint` gained `named` beside `admit` and every model row gained `listing`. `EVENT_LOG_V` stays at 2: a line written by 0.0.11 reads unchanged, and the new `prefix_held` kind is written by 0.0.12 alone. A views or standing snapshot cut by 0.0.11 is refused by version and folded again from the start of the Ledger, because the fold rules moved with the new fields; nothing has to be converted by hand ([updating](getting-started.md#updating)).

### Behaviour changes

- **The CLI is a transcript and a live region, both drawn by a Zig leaf.** The console's CLI now writes a transcript once into the terminal's own scrollback (the banner, what was said, each run's head, its calls, its reply and its ending) and redraws a live region under it on every frame (the request waiting, the run working, the calls under way, the quit question, and a composer laid out as the WebUI's). The new `sprawling-console-ffi` package turns a scene into one frame's bytes through a Zig leaf behind one safe function, and the build holds `zig/part.zig` to the words defined once in `src/part.rs`. A record belongs to a room by its address, by its writer, or by the run working there, because a run's requests, calls, replies and freeze carry no address; replies are read through `wire::said_in`, the reader the views use. Tab opens a menu on the first fit in `wire::Slash` order and Enter takes it, instead of completing a word the city does not know; every control character from a record is drawn as U+FFFD rather than reaching the terminal as a command; and the time gutter reads the zone of the machine the city runs on. Zig is now installed by every job that builds the binary, on Linux and macOS as well as Windows, and `just fmt-check` formats the console leaf while `just check-console` runs its own Zig tests (`just check`, `just check-branch` and the `gates` job run it too). The 800- and 500-line limits on a change count added lines only, so a change that removes more than it adds is no longer split as if it were large.
- **A keep-warm renewal runs off the accounting thread, once per real use, and it is billed.** The accounting thread is the city's one writer, and a renewal or a model listing used to wait on the provider inside it, so no relay request, landing or command was served while the provider was silent; `accounting::worker::errand` is now the one place a provider request leaves that thread, one thread per request, and its answer comes back as `Wake::Answered` on the one queue (`Sprawling/app/spec/Supervising.lean` §8-42-9, D78, D79). Keep-warm reads at the room the run works in (`kernel` D62, superseding the building-level read), sends at most one renewal per real use, due a fixed margin before the cache's lifetime ends, and plans that due time from a lead measured per endpoint from sending to the provider starting the request (`runtime` D99, D100); the settings page says "renew once after use" instead of promising a renewal every five minutes. The cost fold counts each `cache_renewed` line by what it showed — read, late, unreported or refused (`storage` D35) — and a renewal's bill joins the attribution total and the room's row, with the other four cuts taking it in one `keep_warm` bucket (`storage` D36); `CostAnswer` carries the spend and the four counts, which is WIRE_V 66. A renewal no provider priced counts as an unpriced call, and an unpriced call sums input and output rather than double-counting the cached part of the prompt.
- **A cold wave pays one cache write.** The prefix hold sits before the ticket queue in the gateway's endpoint gate: the first call to reach a cold key sends one pre-warm of the shared system part and waits for it, the calls with the same key wait behind the hold, and all of them take tickets once it ends, so the followers read the write the first call paid for (`Sprawling/gateway/spec/Concurrency.lean`, gateway D60/D61). The hold's key is the account plus the digest of the pre-warm request body, the release of the held calls counts as a request with that key beginning, so a refused or timed-out pre-warm starts no second one for the rest of the wave; a call the endpoint refuses locally is never pre-warmed, and a confidential building's request is never held, because its pre-warm would carry exactly the bytes that building keeps on this machine (`gateway` D39's sixth case). A delegated child opens on the provider account its mother's room is bound to, read through the worker's hand-over entry, so it shares her cache instead of rewriting the prefix under another account. Every attempt that waited writes a `prefix_held` line, the new kernel event kind, before its outcome is read.
- **The attach form keeps what the person typed, and a typed model id is registered on the person's word.** The form no longer writes the probed base URL into the box: it draws one line, "the city calls <recorded>", for the probe this form sent with the text and face it was sent with, and only for an answer newer than the one standing when the probe left; the box carries no `type="url"` any more, because that rule refuses `api.openai.com/v1` and `127.0.0.1:11434`, the two spellings the city accepts, and the base-URL pattern writes its hyphen as `\x2D` so it compiles under the `v` flag (`RefRain/Spec.lean` D102). The model table asks `Query::ModelFigures` and draws, under each empty box, the figure the city would register and the rung that stated it: the person, the provider's list, an earlier registration, the catalog or a preset row, then the policy default. The whole ladder for the window and the ceiling lives in `gateway::provider::ceiling` (`gateway` D45, `Figures::resolve`), an earlier registration answers only with a figure a person stated (`gateway` D37), and a re-attach whose list cannot be read keeps the rows the book already holds instead of resetting them to default facts (`gateway` D46). `AttachEndpoint` carries the ids typed into their own box in `named`, apart from the ticked `admit` list, and a typed id the endpoint's list does not carry is registered as a `named` row on the person's word, marked by kernel D63's `ModelFacts.listing`; an attach whose ticked list matches nothing served is refused before anything is written (`gateway` D39, wire D57), and one whose rows would drop a model a role points at is refused with the role named (`gateway` D48). A form refusal is now headed by its code and drawn under the model table with its subject (`RefRain/Spec.lean` D103, D101).
- **A delegated child that cannot start hands its refusal back to the parent.** The delegate desk asks a `StartCheck` built from the half of admission that reads only the city's files, so a delegation is judged by the same function as a person's dispatch without a round trip to the accounting thread (`collab` D18, `accounting` D53); a child the hand-over still refuses goes back to the parent's room as a stopped handback carrying the refusal's code, subject and recovery, so the parent learns that the child never started (`collab` D19, `accounting` D54).
- **The console confirmation reads one answer a second and locks after ten misses.** Any local client can loop `ConfirmRemoteDoor`, which is local-only, so a per-IP ban would ban the person; the guard instead judges an answer only one second after the last judged one and, after ten read misses since the last answer that did its verb, refuses every request and answer until the city restarts, closing an open remote door at that moment (`remote_access` D25, `spec/Confirm.lean`). A wall clock set back does not stall the page, and an open carried on its own thread cannot undo the lock.
- **A building's egress list now holds both browsers.** `RULES.toml` reads an absent `egress` key as no list at all, because every building that switched the browser on without naming domains would otherwise lose it on upgrade; an empty list is no public host, and a confidential building evaluates to the empty list (`city` D27). The bench judges the host a browser call names before the secret scan, for the city's browser and for the person's, by suffix comparison against the frozen list. A host is read with the `url` crate, which follows the WHATWG URL Standard, so `http://evil.test\@allowed.test/` no longer passes an unlisted host and a percent-encoded listed host is no longer refused (`kernel` D59). The blank form a new building is laid out with no longer writes `egress = []`.
- **An input method owns composing keys in the WebUI.** The combobox's key table answers the key press rather than the key name and passes whatever arrives while `isComposing` is true, so a composing Enter no longer takes a row, arrows no longer walk candidates and Escape no longer closes the box under a person typing pinyin; the workspace pill, the command palette, the file finder and the two Escape fields (the session row's name field and the remote door's pairing-code field) read the same rule (`RefRain/spec/Views/Parts/Combobox.lean` D99). Every branch entry point shares one page-wide state machine and moves main only once the belief holds a session newer than the press, so a branch that the city refuses leaves main where it was, and the conversation's own branch writes its picked words into the box only after the branch opens (`RefRain/spec/Views/Talk/Branching.lean` D100).

### Security

`ConfirmRemoteDoor` is a fixed 40-bit code with no rate limit on a local caller, and the confirmation guard above is the fix; the trace model proves that a trace which never does the verb is judged wrong at most the limit, and that a spaced answer in time still does the verb (`Sprawling/remote_access/spec/Confirm.lean`). A building's egress list is enforced before the secret scan on both browser effects, and the host is the one the browser will connect to, not the one a hand split reads. A delegated child refused at the hand-over no longer disappears: the parent receives the refusal's code, subject and recovery as a handback in its own room. The `docnum`, `length` and `modmap` gates were narrowed, not loosened in a way that admits a defect: each removal is recorded as a decision with the reason and the condition that would bring it back (`Tools/xtask/Spec.lean` D38, D39, D40), and the commits carried the `Verdict: user-approved` trailer the rule requires.

### Measurement

[docs/benchmarks/v0.0.11/](benchmarks/v0.0.11/README.md) records the first fixed-version measurements of sprawling against codex-cli 0.162.0-alpha.17.2, Hermes Agent v0.21.6+767.g745380d, pi 0.84.4 and deepseek-harness 0.2.0-rc.2 on one Windows 11 x86_64 machine (i7-14650HX, 32 GiB, NVMe): help exit and first-answer latency, fixed file tools, session memory, live six-case tasks and a 12-case coding extension. `verify.py` recalculates the exported samples and outcome counts without a provider or a credential, and `manifest.json` names the target commit and tree, the entrypoint digests, the conditions, the accounting and every incomplete cell. Private memory at 1, 10, 20 and 40 sessions is 6.66 / 8.88 / 9.84 / 11.32 MiB idle and 9.77 / 35.03 / 61.90 / 118.14 MiB active-waiting, the active total counting the city's service and its CLI clients. These are observations of fixed versions on one machine, not a cross-device ranking, and the performance register in `docs/performance.md` is unchanged.

### Toolchain, CI and repository gates

- The test build takes the client bundle from a cache entry keyed by every file under `RefRain/`, because two builds of one tree wrote the same 77 files byte for byte, and it starts from the target directory main left: `freshen.sh` dates every input whose content matches the manifest saved with the target before any build, so cargo reuses units instead of rebuilding the workspace on every run. Replaced cache entries and closed pull requests' entries are pruned, paginated, after each main run and once a day.
- A render pass opens as many instrumented copies and browser profiles as the machine can draw, one per three processors; the swap test moves to a runner of its own; eslint runs with `--concurrency=auto`; and the two Zig leaves rebuild when their sources or pins change rather than whenever PATH changes, so a warm target is not thrown away because setup-zig unpacked into a new directory.
- The dev profile writes no debug information, and the two `CARGO_PROFILE_*_DEBUG` settings that would have outranked it are gone: on one windows-msvc machine the workspace's own packages compiled from warm dependencies in 136 s against 158 s on four jobs, and `target/debug` fell from 8.08 GB to 6.45 GB (1.60 GB to 1.39 GB packed with zstd -3). The nextest archive does not shrink, because windows-msvc keeps debug information in `.pdb` files the archive does not carry.
- `docnum` no longer holds the count of `#[test]` functions, which moved with almost every change that fixed a defect and which no interface reads; `length` no longer caps a source file's length, because the file budget forced splits that removed no defect; `modmap` no longer needs a row for a test module, while production modules stay a closed list (`Tools/xtask/Spec.lean` D38, D39, D40).
- `comrak` moves to 0.56.0, which drops `jetscii` and the second `phf` pair and brings `memchr-n` and `fearless_simd`; the dependency count the documents quote moves with it. The advisories RustSec published on 2026-10-16 are cleared before this release: `rustls` moves to 0.23.46, `wasmtime` and `wasmtime-wasi` to 48.0.6 — the manifest floor and the Sandbox decision move with them — and `zip` moves from the yanked 8.6.0 to 9.0.4, whose `ZipFile::name` now returns a `Result` that `xtask`'s archive reader propagates. The patch-and-minor group, `keyring-core` and the GitHub actions are bumped by dependabot, and `taiki-e/install-action` reaches 2.87.28. The ACP v1 schema is re-read at the upstream commit the adapter is built against; the stable schema added opt-in notices and compaction and rejects malformed request fields, none of which the client offers.

### Contribution rules and documentation

Issues now carry the label system of `.github/labels.yml` on four axes — type, area, aspect and status — and the three issue forms plus `issue-triage.yml` mark an issue arriving around the forms as untriaged, serialized per issue and removed on close ([`docs/CONTRIBUTING.md`](CONTRIBUTING.md)); `help wanted` now carries the maintainer's endorsement, so the issue itself is the specification and a pull request meeting its acceptance criteria is welcome. [`docs/CONTRIBUTING.md`](CONTRIBUTING.md#other-projects) states when a contribution may name another project, and the [Names, aliases and pins](ARCHITECTURE.md#names-aliases-and-pins) section records the scope of the alias doors and the verification contract of each identity. Interface documentation is now required at every visibility, and a reason is written once beside the code that enforces it; no comment or specification cites a plan label the tree does not contain, and the release gate refuses the `roadmap`-anchored spelling in a published file the way it refuses a numbered sitting. `AGENTS.md` asks for an issue's related history before acting on it, names the four counts every change is judged on, and exempts code that ships nowhere from the test rule while keeping the fixture tests of the gates under `Tools/xtask/`.

### Known and unfixed

- The Windows binary is still unsigned. `release.yml` signs it through SignPath between the build and the pack while the repository names a signing policy, and a tag push then accepts only a Valid, timestamped signature; the SignPath Foundation has not issued the project's certificate yet, so this release names no policy and ships unsigned.
- No measurement was taken of the console renderer, the keep-warm work or the attach form in this release; the measurements are of the fixed `v0.0.11-Alpha-261009` release on one machine, and the benchmark's live coding extension leaves 22 of 60 cells unattempted with five requests lacking complete usage, as its README records.
- The cost view counts keep-warm renewals city-wide and draws them as one line; it still has no per-room page. An upstream that refuses a thinking level it stated is asked for it again; the city remembers no such refusal.
- The city starts no ACP login: an agent that needs one is refused with `E_AUTH_REQUIRED`, and the User signs in with the agent's own program before sending the task again. Registry agents distributed as binary archives are still not downloaded, verified or installed, and the ACP page has no refresh.
- An added agent's `login_state` and `seated_in` are always `unasked` and empty, because the city learns an agent's login methods only from `initialize`, after consent.
- A building that wrote `browser = true` beside `egress = []` now reaches no public host; the refusal names the list to extend. A city written by 0.0.11 opens as it is, but 0.0.11 is not promised to read a Ledger that 0.0.12 has written.
- A process running as the User's account, which includes an ACP agent the User added, can read the native key file and drive the city. A crash can leave child processes running; no Job object or process-group sweep ends them yet. "Stop now" ends a run at its next safe point but does not cancel a model call already in flight.
- The pre-warm's end-to-end check through `RunWorker` is not built, because the loopback stand-in provider is local and the gate holds nothing sent to this machine; the gate's own tests cover the hold.

---

## v0.0.11-Alpha-261009

**sprawling 0.0.11 interlinked**

Alpha, cut on 2026-10-09 (UTC+8) as `v0.0.11-Alpha-261009`. The workspace manifest carries 0.0.11; `kernel::release::MATURITY` owns maturity, and the release workflow supplies the tag to a released binary. It records what landed after `v0.0.10-Alpha-261008`. The wire moves once, from WIRE_V 64 to 65, because frames changed shape in this release (`Sprawling/wire/Spec.lean` D1): four local-only commands, three queries, the thinking offer and the model identity on each model, and `AgentLine`, which replaces the `harnesses` query and its `HarnessLine`. A city written by 0.0.10 opens unchanged, and the effort it stored in the Ledger, in `CONFIG.toml` and in git trailers keeps its meaning; 0.0.10 is not promised to read a Ledger that 0.0.11 has written, so keep the backup the [update guide](getting-started.md#updating) asks for before updating.

### Behaviour changes

- **The terminal is the city's console.** `sprawling up <dir>`, and the release archive's launcher, open the page in the browser and turn the terminal into the quiet host, which shows two lines, the address and a pairing code, plus at most one transient line for a remote-door confirmation code or the progress of closing. Enter in the quiet host opens the page again, and Esc turns the terminal into the CLI: one header line with the city's folder, the room you speak to and the address, then a prompt where you write to that room or type a slash command; `/web` opens the page again and returns to the quiet host. `sprawling` with no command opens on the CLI and opens no browser until `/web`. `sprawling serve` has no console unless given `--console`, and `--no-console` leaves the terminal out on any entrance. The terminal no longer prints one line per committed record, and diagnostic lines go to stderr only when the terminal is not the console.
- **The terminal is told what the city is doing.** In the CLI and the quiet host the city reports its state to the terminal in the Program Status Protocol (OSC 7501, revision 0.3): `blocked` with `kind=permission` while a request waits for an answer, `working` while a run is going, and otherwise `done`, `error` or `idle` after how the last run ended, as one record for the whole city with `app=sprawling`. The console reads the counts again from `Query::Metrics` when it opens, when it changes face and when a run starts or freezes or a request is asked or answered; it writes a report only when it differs from the last, carries counts in `msg` and never a word from a record, and writes `state=clear` before it hands the terminal back. It sends no support query, because the console's input reader does not parse an OSC reply and would type it into the prompt; the protocol lets a program report without one, and a terminal that does not know the sequence ignores it. On Windows the report is a crossterm command, so a console without virtual-terminal sequences writes nothing, and the system ConPTY passes the report on to the terminal unchanged. `SPRAWLING_PROGRAM_STATUS=never` turns it off; a city served without a terminal reports nothing (`Sprawling/app/spec/Console/ProgramStatus.lean` D77).
- **`/quit` closes the city.** `/quit` is the one way to close it, typed in the CLI or on a page of a city served on loopback; a device paired through the remote door is refused it, and closing the browser closes nothing. With runs going it asks once, Enter to wait for them, `n` to stop them now at their next safe point, Esc to keep serving, and a second `/quit` while waiting stops them. Stopping now waits at most four seconds; a run that has not reached a safe point by then is left open, the city exits without writing its handoff, and the next `serve` freezes the runs it left open before it reads any command. A page whose city has closed says so and offers no retry: start the city again in a terminal and reload the page. A page sends the new local-only command `close_city { mode: drain | interrupt }`, which the city's own listener carries out only while it is bound to loopback.
- **Ctrl keys belong to the terminal.** The CLI binds no Ctrl chord. Ctrl+C copies the selected text, and a Ctrl+C that reaches the city does nothing except remind you, once per session, that copying needs a selection and `/quit` closes the city; Ctrl+V pastes. Ctrl+C no longer stops an interactive city. Esc closes a menu, else clears the line, else interrupts the current room's run. A line ending in `\` followed by Enter starts a new line on every platform, as does Shift+Enter where the terminal reports it; Alt+Backspace and Alt+Left/Right edit by word, and Home, End and the arrows always work; `y` and `n` answer a waiting question on an empty line. Tab completes the argument of `/model` and `/effort` from the current offers. Signals stay for services and harnesses: SIGINT closes a city that has no console, SIGTERM and, on Windows, Ctrl+Break close any city, and losing the terminal or receiving SIGTERM stops the runs at their next safe point and closes within four seconds. One-time notices of the core priority, the CPU placement and the monitor's beat go to the log lens while the console holds the terminal.
- **The loopback port now needs pairing or the key file.** Every caller of `127.0.0.1` presents a credential, as a caller from outside always had to. The browser `/web` or `up` opens pairs without typing; another browser types the pairing code the terminal shows; a browser that worked with 0.0.10 pairs once more. `sprawling call`, `dispatch`, `gauge` and `enrol` read the key file the city writes for its port in the per-user runtime directory when `--at` names a loopback address or `localhost`, so scripts that use them need no change; for any other host they need `--token` and exit with 2 without it, so a mistyped host never receives this machine's key. A script, an editor or a tool that opened `ws://127.0.0.1:<port>/ws` or posted to `/acp`, `/drop`, `/enroll` or `/transcribe` without a credential is now refused: it reads the key file and sends its contents as the `hello` token or as `Authorization: Bearer`, or it goes through `sprawling call`.
- **The default thinking level is high.** A room with no level chosen asks for `high` where the model offers it, else for the provider's stated default, else sends no level, so on a provider whose own default was lower, requests cost more and take longer than in 0.0.10. `minimal` joins the scale; `none` is no longer offered, because turning thinking off is not a level, and a Ledger that recorded it still reads back. Only the levels the provider states for the current model are offered; a level named explicitly for a dispatch that the model does not offer is refused before dispatch with `E_CONFIG_INVALID`, naming the levels it offers, and a level stored in a room's configuration that the model does not offer is kept, unused, until a model that offers it is chosen again. An endpoint attached under 0.0.10 has no record of what its provider said about thinking, so until it is listed and attached again its levels come from the vendor table, or it offers none.
- **WebUI shortcuts no longer take a browser's own keys.** The palette moves from Ctrl+K to Ctrl+/ (⌘ on a Mac); Ctrl+\ still changes the tier, and `/` outside a text box still focuses the box. Every other default is removed, because each sat on a key one of Chrome, Edge, Firefox or Safari gives a function of its own: Ctrl+1 to Ctrl+6 for the pages, Ctrl+, for settings, Ctrl+Shift+A for **waiting on you**, Ctrl+B for the mailbox, Ctrl+J for the inspector, Ctrl+P to find a file, Ctrl+. to stop the run in front of you, Ctrl+/ for the key list, Ctrl+Shift+F to fork, and Ctrl+Shift+Y, Ctrl+Shift+E and Ctrl+Shift+X on a decide card. Each keeps its button, its palette entry or its slash command, and **settings** → **keybindings** binds any of them; a chord you bound yourself before this release stays bound. Features new in this release have no shortcut; the next version completes them.
- **Building `sprawling-desktop-ffi` from crates.io on Windows needs Zig 0.17.0** on PATH, because the package carries its `zig-version` pin and its build script refuses any other version. `cargo install sprawling` on Windows therefore needs it; the prebuilt channels do not.

### Security

The local listener decides each request in layers, before any credential is read: a `Host` that is not one of the listener's own names is refused, which stops DNS rebinding; a WebSocket upgrade or POST whose `Origin` is not one of the listener's own origins, port included, or is `null`, is refused with 403 before the upgrade, and a listener on every interface admits only the origin of the host the request was sent to; a `Sec-Fetch-Site` that is present and not `same-origin` is refused; a CORS preflight is refused, and no response carries `Access-Control-*`. `ListenerOrigins` is computed once from the bound address and read by these checks and by the address the terminal shows. The remote door's listener is judged by the same decision with a list of its own, computed when the door opens: the three loopback names and the public name of the route, whose `https://` address is the one origin it admits, so a page of another site is refused with 403 before the upgrade to the door's pairing and session sockets; a native client that sends no `Origin` still reaches the device-key handshake, which remains the door's authentication (`Sprawling/wire/spec/Reception/Entry.lean` D56). A listener beyond loopback with no `SPRAWLING_PAIRING_TOKEN` mints a key for that serve instead of refusing to start.

No credential is a cookie. A browser generates a non-exportable Ed25519 device key in the listener's own origin storage and signs a challenge for a session token that lives only in the page's memory (`POST /pair`, `POST /session/challenge`, `POST /session`). `/web` delivers a one-time open code through a file in the per-user runtime directory readable only by the User's account, the page removes the code from the address bar, and the city deletes the file once the code is redeemed or two minutes pass, and removes such files older than that when it starts; the terminal's address carries no secret. A session token is good while a socket holds it and for 60 seconds after the last one closes. A city served without a console prints no pairing code in its banner, which is usually kept as a log, and a key it minted is printed on a line of its own there and on the quiet host's second line, never inside an address. The pairing code has eight symbols and takes one guess, right or wrong, with at most one guess judged per second across the listener. Native clients read a per-port key file in the per-user runtime directory, written through a temporary file and a rename, readable only by the User's account, deleted when the city closes in order, and never put in the environment or the Ledger; the remote relay receives that key in process. Paired browsers keep only their public keys, in the city's `.sprawling/`, and settings lists and forgets them. Every listener answers with one header set: a Content Security Policy with `connect-src 'self'`, `frame-ancestors 'none'`, `object-src 'none'` and `base-uri 'none'`, and `X-Frame-Options`, `X-Content-Type-Options`, `Referrer-Policy: no-referrer`, `Cross-Origin-Opener-Policy` and `Cross-Origin-Resource-Policy`; responses that are not static assets carry `Cache-Control: no-store`.

The new `child` crate holds the one constructor for a child process: it removes `SPRAWLING_SECRET_*` and `SPRAWLING_PAIRING_TOKEN` from the child's environment, starts it without the city's console window on Windows and in its own process group on Unix. Every spawn point of the served city uses it, including MCP servers, ACP agents, host commands, the residents' browsers, remote routes, the file manager and the handler that opens the User's browser for `/web`, which starts with its standard streams closed; one keeps the city's environment on purpose, the city a supervising parent restarts. Clippy refuses `std::process::Command::new` anywhere else; a spawn point that is not the city's child, such as a test fixture or a developer tool, says which kind it is at the call. On Windows, `cmd.exe` and `icacls.exe` start by their absolute path under the `SystemRoot` the installation record names, never by a bare name the binary's own folder could answer. An ACP agent receives only a whitelist of the city's environment variables besides its own `env`.

A resident's browser tool is refused the city's own origins, and so is a resident acting in the User's own browser, which until now could act in the city's page as the User. A model server on this machine or on the private network is called directly rather than through a proxy named in the environment.

What the layers do not stop is stated in [SECURITY.md](SECURITY.md): a process running as the User's account, which includes an ACP agent the User added, can read the key file and the platform credential service and drive the city.

### ACP

Any agent that speaks ACP can be a resident, which reverses the earlier ruling that limited the city to five harnesses. The ACP page is one input: it searches the registry catalog bundled with the release and turns a pasted command line, Zed or JetBrains `agent_servers` block, or registry `agent.json` into one offer, and under it lists the agents found on this computer, from JetBrains' and Zed's ACP configuration and from the directories the official harnesses keep, read without running anything. In the CLI, `/acp` lists the same offers and `/acp <text>` shows what a paste parses to. Each offer is a consent card with the exact command line, the source, version and pin state, licence, the names of the environment variables it sets, and that it runs with the User's rights, including over the city; "add and use here" adds it and seats it in the current room, ending that room's current session record, and "add only" adds it. Nothing runs before consent, not even a probe; the city finds the offer again by the digest of the launch specification shown and refuses a mismatch, and it remembers the detected and pasted offers it answered until it restarts. At consent the program is resolved to an absolute path, and a program that is not on the search path is refused with the advice to install it or put it on PATH. Paste parsing lives in Rust, splits on whitespace and double quotes, and refuses `| & ; < >`.

An added agent is an `[[agent]]` row in the city's `CONFIG.toml` (`id`, `name`, `command`, `args`, `env`, `source`, `version`, `launch_digest`), and `[resident] harness` names such a row or a built-in catalog entry. A plaintext credential in `env` is refused when the file is read, and a `secret:realm/name` reference there is refused when the agent starts, because this release does not redeem one for an agent. The five official harnesses become built-in entries of the catalog. The catalog is a snapshot of the registry index, generated at build time by `cargo xtask acp-catalog` and committed with its `Date` and `ETag`; a running city does not ask the registry for a newer one. An entry started through `npx` or `uvx` is pinned to the snapshot's package version. Downloading and installing registry agents distributed as binary archives is not part of this release: the catalog starts such an agent by its program name from the search path, unpinned.

The city declares terminal login in `initialize`, and an agent's authentication-required answer becomes the new refusal code `E_AUTH_REQUIRED`, whose recovery names the agent's login methods with the claude.ai subscription login removed. The city starts no login in this release: the User signs in with the agent's own program, and the page draws no sign-in key. Each harness run records in `run_started` the agent's id, the version it reported and the digest of the consented launch specification, never a command line or a path. On the wire, the `agent_catalog` and `parse_agent_spec` queries and the local-only `add_agent` and `agent_login` commands are new; `agent_login` answers `not_built`. The `harnesses` query, which no page asks any more, is removed: the five official harnesses are entries of `agent_catalog`.

### Pairing and devices

`devices` lists the paired browsers and the local-only `forget_device` revokes one and closes every page it has open at once; both are answered by the local door. A browser that cannot make an Ed25519 device key is told so, with the browser versions that can, instead of being told its link was used. The pairing page is one form, the pairing code and a name for the browser, and **settings** lists each paired browser with when it was paired and last seen.

### Picker

The model control under the text box, before a session starts, is one token in three segments, model · provider · level, and one popover; a pointer press opens it at the segment pressed, and a key press at the first list (design A2). A model several providers serve is listed once, grouped by `canonical`, its identity across providers, which `gateway::provider::identity` alone computes from the upstream's own canonical id or the id with its organisation prefix removed; each provider shows its price and context window. The popover discloses one level at a time with at most five rows per list and a "more…" row, recent combinations (at most three, kept for the tab) apply all three parts at once, and the first list is providers when the endpoints offer more models than providers, models otherwise. The thinking band lists only the levels the selected endpoint and model offer, says "high (default)" while the default is in force, marks the level actually used, and adds no explanation when that differs from the stored level; a model without thinking control shows no segment. The level chosen in the picker is stored as the city's `[model] effort`, the value the settings page edits, so every paired browser shares it; only `/effort <level>` names a level for one dispatch. The popover's height is fixed when it opens, no taller than 85 % of the window or than the room on the side it opens toward, and the recent combinations it shows are fixed when it opens, targets are at least 44 px, and accessible names equal visible labels. `/model` and `/effort` complete their arguments from the current offers. The old two-row model panel and the `rows` popover layout are gone.

Which levels a model takes now comes from one place, `gateway::provider::thinking`, which reads a ladder of sources: what the upstream's model list states (OpenRouter, Anthropic, DeepSeek and xAI state per-model levels, Moonshot states a switch), the vendor documentation table, then unknown; the person's own rung exists on the wire and has no input yet. What the upstream stated is read when an endpoint is attached or probed again and survives restarts, through a content-store blob that `endpoint_attached` now names. Each model in `endpoint_view` carries `thinking`, the offer with its source.

### Toolchain

- Lean moves from v4.33.1 to v4.34.1. Its 79 uses of the deprecated `if_pos`, `if_neg`, `if_true` and `if_false` lemmas, errors under the repository's `warningAsError`, are renamed to `ite_eq_left`, `ite_eq_right`, `ite_true` and `ite_false`.
- Zig moves from 0.16.0 to 0.17.0. The desktop leaf copies with `dupeSentinel`, because 0.17 removed `dupeZ`, takes `zig fmt`'s `@backingInt` rewrite, and runs its tests under `ReleaseSafe`. The develop tier of `sprawling doctor` probes for both new versions.
- The client takes typescript-eslint 8.71.1 and pdfjs-dist 6.4.299. Its type check already runs on the TypeScript 7 checker, `@typescript/native` 7.0.2; the `typescript` 6 package stays only for typescript-eslint and `svelte-check`, whose peer ranges do not admit 7 yet.
- Rust stays at 1.99.0, which is the newest stable release, and `rust-version` does not move.

### Documentation

The Chinese README and the Chinese getting-started guide call the City 城市 throughout, rewritten by compounds (停城 became 停止城市, 城钥 became 城市密钥) rather than by replacing a character. The guides, `docs/operating.md`, `docs/integrations.md`, `docs/wire.md`, `SECURITY.md` and the release archive's quickstart describe the quiet host and the CLI, pairing and the key file, `/quit`, the thinking offer and any ACP agent. `docs/third-party.md` follows the registry's `FORMAT.md` and `agent.schema.json` instead of five of its directories.

### Known and unfixed

- No measurement was taken for the console, the local door or the picker in this release; the design expects no added work per frame.
- The city starts no ACP login: an agent that needs one is refused with `E_AUTH_REQUIRED`, and the User signs in with the agent's own program before sending the task again.
- An added agent's `login_state` and `seated_in` are always `unasked` and empty, and the consent card's sign-in row reads "known once the agent starts", because the city learns an agent's login methods only from `initialize`, after consent.
- Registry agents distributed as binary archives are not downloaded, verified or installed by the city, and the ACP page has no refresh.
- An upstream that refuses a thinking level it stated is not remembered; the next request asks for the same level again. Ollama's and LM Studio's own model listings are not read, so their models offer no levels.
- Widgets other than `/model` and `/effort` completion are unchanged.
- OpenAI's `gpt-6-sol` and `gpt-6-luna` are sent no thinking level, because their Chat Completions take tools only with `reasoning_effort` set to `none` and the city does not call the responses face.
- `Entrance.refused` and `seen` have no bound, and the copies of the `Authorization` header are not zeroed after use.
- A crash can leave child processes running; no Job object or process-group sweep ends them yet.
- A process running as the User's account can read the native key file, and an ACP agent is such a process.
- The Windows binary is not signed. `release.yml` signs it through SignPath between the build and the pack while the repository names a signing policy, and a tag push then accepts only a Valid, timestamped signature; the SignPath Foundation has not issued the project's certificate yet, so this release names no policy and ships the binary unsigned. The README's code signing policy is in place for the release that is signed.

---

## v0.0.10-Alpha-261008

**sprawling 0.0.10 innocent**

Alpha, cut on 2026-10-08 (UTC+8) as `v0.0.10-Alpha-261008`. The workspace manifest carries 0.0.10; `kernel::release::MATURITY` owns maturity, and the release workflow supplies the tag to a released binary. It records what landed after `v0.0.9-Alpha-261004`. The wire moved from WIRE_V 56 to 64, once for each push in which its shape changed (`Sprawling/wire/Spec.lean` D1): 57 when a doctor report's sandbox arm gained `macos_seatbelt`, 58 when a provider endpoint began to carry an ordered account list, 59 when the person's preferences gained the performance group and the release answer lost the Homebrew origin, 60 when the settings page began to read an endpoint's stored keys, tuning and the city's `[search]` back, 61 with the `ForgetSecret` command, 62 when the body size lost its upper bound, 63 with the privacy query and operation frames, and 64 when the appearance preference gained the reading face. `EVENT_LOG_V` stays at 2: a line written by 0.0.9 reads unchanged. A city written by 0.0.9 opens without conversion: its views and standing are folded again from the start of the Ledger on the first open, because the snapshot format changed; provider keys 0.0.9 stored in the vault are used as they are; and the personal configuration is read without being rewritten ([updating](getting-started.md#updating)).

### Behaviour changes

- `/clear` is removed. `/new` is the only verb that replaces the session in a room, and `/new --carry` brings the room's `Handoff.md`; branching is a separate feature and keeps `/fork`, the fork key on each entry and the mailbox's fork entry (`RefRain/Spec.lean` D44).
- There is no default per-run memory ceiling. A run's commands get one only when the person enters a number of bytes under Settings → Performance and chooses `[core] placement = "soft_shares"` ("soft with memory ceiling"); an empty field means no ceiling. All commands of one run share it; Windows jobs and delegated Linux cgroups enforce it, and macOS does not. When a command reaches the ceiling, or the ceiling could not be applied or read back, the command's result and the monitor and inspector terminals say so instead of passing silently (`Sprawling/runtime/spec/Tools/Exec.lean` D95).
- Action shortcuts that were single keys now hold the accelerator (Ctrl, or ⌘ on a Mac): Ctrl+Shift+F forks from the entry under the pointer (was `f`); Ctrl+Shift+Y, Ctrl+Shift+E and Ctrl+Shift+X answer the decide card that holds the focus (were `y`, `e` and `n`; refusing moved to X because Ctrl+N opens a browser window before the page hears it); Ctrl+\ changes how much of the city the page draws (was `\`); and Ctrl+/ opens the key list (was `?`). `/` stays a single key, because it only moves the focus into the box. A letter typed while the focus is outside the box therefore changes nothing (`RefRain/src/core/keys.ts`).
- The read-only view of an earlier session no longer draws a "continue from its end" button. Going on from an earlier session is a branch: use the fork key on one of its entries or the mailbox's fork entry.
- sprawling is not distributed through Homebrew: no tap is published, and the update check recognises no Homebrew install. On macOS, install through npm, Bun, crates.io, the shell installer or the release archive.
- A plaintext credential written by hand into an `[[mcp]]` row of `CONFIG.toml` is now refused when the file is read; see Configuration below for the rule and the recovery.
- The default body size is 15 px instead of 14 px. The smallest accepted size stays 12 px, and there is no upper bound any more (`wire::BODY_PX_MIN`, `Sprawling/wire/spec/Preference.lean` D51).

### Main input area and settings

Before a session starts, the row under the text box holds three controls: the workspace chip, one model entry (provider, then model, with thinking beside it) and one permissions entry with two switches, the mode and the write limit. A control with nothing to choose is hidden. Once the session has a run, no control stays under the box; the model, effort, mode, write limit and, where a real restriction exists, the sandbox are recorded on the session's first message head. The placeholder names the agent the box speaks to and disappears as soon as the person types. Fork buttons stand at the end of their entry's own line and no longer cover text.

Settings gains a Performance group: CPU placement (`none`, `soft`, `soft_shares`, `pinned`) and core priority (`raised`, `normal`), each with a note on what the platform does, and the per-run memory ceiling above. The values are kept in `[core]` of `~/.sprawling/config.toml` and apply after the city server restarts. Every settable field of the personal configuration and of a building's `CONFIG.toml` now records in its crate's specification either the control that edits it or the reason it has none, and `xtask wiring` turns red for a new field without that record.

The client's stylesheet `RefRain/src/theme.css` is now an entry that imports its parts from `RefRain/src/theme/`, one part for each owner: the token tables, the light block and the person's choices, the surfaces, the motion vocabulary, the base layer, and the parts a screen owns.

The appearance group offers a reading face for running text: conversation messages, documents and reports. Geist Mono stays the default face for the whole interface. The second choice is the serif face [Libron](https://github.com/nicoverbruggen/libron), shipped like Geist Mono as web font files with its SIL Open Font License beside them in `RefRain/src/fonts/` (`docs/third-party.md` §4); controls, labels, figures, code, paths and commands stay in Geist Mono. No Chinese face is bundled: Chinese text in the reading face falls back to the machine's own `serif` face. The choice is the new `reading` field of the person's appearance preference, and a preference written by 0.0.9 reads as the default face (`Sprawling/wire/spec/Preference.lean` D52).

The client's controls are now split into a seat and a look (`RefRain/Spec.lean` D95). The seat is the file callers import: it owns the wiring to the city, the state, the keys and the focus, and hands each operable element to the look as a wire bag that carries its role, `aria-*` values, tab stop and handlers. The look is markup and a `<style>` block only; it reads colour and motion from the theme's tokens and imports nothing from the client's core, which eslint refuses. A person can therefore replace a look with a component of another UI library, or change its colours and motion, without losing the wiring or the alignment, which belongs to the screen that places it. `just swap` proves it: it builds the client with the replacement looks under `RefRain/swap/` in place of the shipped ones, then runs the type check, the wiring tests and `cargo xtask render` on that build, and `ci.yml` runs it in the gates job. `cargo xtask render` also reads a roster of parts and fails when a look drops the role its contract requires. [Seats and looks](frontend-method.md#seats-and-looks) explains how to write a replacement. The split also adjusted details on the way: transitions arrive and leave on the theme's curves, one hover vocabulary is defined (rows on `wash`, controls on `raised`), copying to the clipboard has one part that reports a failed write, and the fork entry reads as a branch from a turn.

### Privacy

`sprawling privacy status` prints the privacy history summary as one JSON line. It discloses a summary only after the live Windows identity matches the owner bound in the platform vault, and a missing, locked or mismatched binding is refused with its own recovery (`Sprawling/app/spec/Privacy/Cli.lean` D54).

On Windows, the settings page has a privacy group with 88 optional privacy controls in nine categories, from diagnostic data and speech input to app permissions and Windows AI features. Each control is one host setting: 74 machine registry values, 8 user registry values, 2 user environment variables and 4 scheduled tasks (`bin::privacy::controls`, `Sprawling/app/spec/Privacy/Controls.lean`). For each one the page shows its current value, the value it would write, its scope, what it changes and what stops working when it is applied, and, where Microsoft states it, which Windows editions honour it. Nothing is applied by default and there is no "apply all". A person applies or restores one control at a time, after a confirmation that binds the value the page showed; if the value on the machine changed meanwhile, the operation is refused. A machine-scope write goes through a UAC prompt. Every write is read back: when the read-back value is not the written one, the original value is written back, and when that also fails, the control stays unsettled until the person checks it (`Sprawling/app/spec/Privacy.lean`). The original value is recorded before the first write, so each control can be restored to it, and "restore all" restores the controls one by one. Of the 52 items of the original request list, 39 map to controls; the other 13 are listed with the reason they are not written (absent, obsolete, undeterminable, or needing an operation kind this version lacks). The page answers only on the machine that runs the city; a paired remote device is refused. These controls are choices about privacy, not security: many of them cost convenience, and each one shows that cost so the person can weigh it. Real writes of every operation kind were applied and restored on disposable Windows runners, never on a person's machine.

### Model providers and search

A resident MCP connection over streamable HTTP whose session the server ended is dropped and reconnected (open, handshake, tool list) on the next dispatch; the failed call itself is returned, not sent again.

A provider endpoint can list several accounts in order. The list order chooses the first account, and a Session stays on the account that first answered it, across reordering and restarts.

A provider refusal with status 429 whose structured error code (or, when the code is absent, its error type) is `insufficient_quota` is now its own failure kind, `quota`. It is no longer backed off and sent again until a Halt, because waiting does not restore a used-up quota: the run stops with the refusal, and the page says to add credit to the account or add another account. A 429 without that code is still a busy provider and is asked again. Each provider error also records whether the account it was sent on can still take the request (a rejected key, a used-up quota or a missing account credential cannot); the record omits this field when the answer is yes, so earlier Ledger lines are unchanged.

A model provider registered with two or more accounts now uses them in the listed order for each model call. A rejected key, a used-up quota or a credential the vault does not hold moves the same request to the next account at once, and the history records a `watchdog_fired` line with action `switch` before the next call. A busy provider is asked again on the same account one or two times (the endpoint's `account_retries`, two when it is not set), then the next account takes the request. A request whose answer was lost is sent again only on its own account. When every account has failed, the run stops with `E_PROVIDER_ACCOUNTS_EXHAUSTED`, which names each account and the last failure it met. The next model call of the run starts on the account that answered last. An endpoint with one account behaves as before.

Each provider on the settings page now folds an account editor under its row. It lists the accounts in their order with the state of each key (stored, missing, or read from an environment variable and therefore read-only), moves an account up or down, edits or removes it, and adds a new one; a key typed there goes straight to the vault under `secret:providers/<provider>.<account>`, and the page keeps only the reference the city answers with. Every change sends the whole list with the endpoint's tuning as the city read it back, so timeouts, headers and overrides set earlier are kept. A provider still attached with its one key says that saving an account replaces that key with the list. Removing an account whose key the vault holds leaves the key in the vault and offers "delete the key too" beside the list; that sends the new `ForgetSecret` command, which the city refuses while an endpoint, the city's `[search]` or a building's configuration still names the reference, and refuses for a key an environment variable supplies, naming the variable to unset.

The providers group of the settings page now has a web search card below the provider card. It chooses between the default service (Exa, whose address the city reports), a custom list of MCP services with one of them in use, and no web search, and writes the city's own `[search]` table whole each time. Each listed service folds the same account editor the providers use; a service's keys are stored in the vault under `secret:search/<service>.<account>` and travel only in the header the account names. When a file nearer the hall states its own `[search]`, the card says so and leaves that file alone. A provider with two or more accounts also offers the number of retries on one account before the next account is tried (once or twice); while none is chosen the card shows the city's default.

### Configuration

Behaviour change: a plaintext credential written by hand into an `[[mcp]]` row of `CONFIG.toml` is now refused when the file is read, with the same `E_CONFIG_INVALID` refusal the settings page already gave when writing that row. Before, the reader accepted such a row and started the server with the key, although the file is committed with the project. An `env` or `headers` value whose name reads as a credential, or whose value has a credential's shape, must be a `secret:realm/name` vault reference. An MCP url must be an absolute `http` or `https` address with a host, with no userinfo and no credential in a query parameter; a query or fragment that carries no credential is kept as written. To recover, store the key in the vault and write its reference where the key was.

Every building that is not confidential now offers its runs a `web_search` tool. With no `[search]` table in `CONFIG.toml` the tool reaches Exa's hosted MCP service without an account, so the words a run searches for leave the machine to that service; `choice = "off"` under `[search]` removes the tool, and a confidential building never has it. A custom supplier is reached over MCP streamable HTTP only, its accounts are tried in their listed order, and a failing custom supplier is never replaced by Exa. A search does not stay on one account for the rest of a Session: each search starts from the first account whose key is stored.

### Execution and recovery

Linux host-command confinement explicitly requests a user namespace and refuses a failed namespace setup. A copied working tree remains a placement mechanism; it does not isolate other host paths or the network. Sandbox guarantees are reported by axis rather than inferred from a platform name.

Windows run jobs apply the selected processor affinity. JSONL preallocation reads scan the zero tail with bounded memory while preserving rejection of nonzero bytes after the tail; they do not skip that verification I/O. Skill audit execution binds results to the installed content digest, records unreachable services without claiming a successful audit, and observes shelves through the serving assembly.

The existing container command path preserves the configured engine, encodes a single Podman entrypoint and refuses non-UTF8 arguments instead of changing them silently. Configuration, native-platform mechanisms and lifecycle guarantees are described in [operating](operating.md#how-exec-is-confined) according to the shipped implementation.

On Windows, explicitly selected native confinement (AppContainer with a Job Object) passes the six child-process regressions and the PowerShell and toolchain checks on disposable runners, and the MSVC toolchain is found outside the container. Windows still defaults to the copied working tree until `Sprawling/runtime/spec/Tools/Exec/NativeWindows.lean` D59 is settled.

### Distribution and verification

Release archives keep ZIP with Deflate level 9, with archive suffixes and platform names taken from the shared platform table. Release validation uses the existing parallel CI entry point and its cache configuration. Manual release-workflow dispatch builds and checks artifacts without publishing GitHub releases, npm packages or crates, and does not invent release provenance.

The repository Nix flake builds the browser client before Rust and includes the shipped skills and licences. The flake is the only Nix distribution path; sprawling is not submitted to nixpkgs. Windows resource generation reads Cargo package metadata for the product and file version. Build provenance, archive checksums and OS code signing are separate facts.

The static Linux archive stays linked with musl-gcc, which produces a static PIE; cargo-zigbuild produced a binary without PIE, and its release build took 9-27 s longer on GitHub's hosted Ubuntu runner (`Sprawling/app/spec/Install.lean` D57). `rust-version` stays 1.97, and a nightly `msrv` job in `platforms.yml` builds the workspace with exactly that compiler.

`ci.yml` runs the test suite in four slices balanced on measured nextest time, and checks before the slices start that every test belongs to exactly one of them; a run starts 16 jobs, 7 of them on Windows, where it started 31, 23 of them on Windows. On the Windows runners Cargo's home sits on the work drive, and the test archive links with rust-lld: on a warm cache its compile took 171 s and 194 s in two runs, against 201 s with link.exe, on GitHub's hosted Windows runner. A released binary is still linked with link.exe (`Tools/xtask/Spec.lean` D27). A release is published only when every slice of its own `ci.yml` run passed, so a slice that failed, was cancelled or never started stops it.

A fault-injection run of the release workflow on a throwaway branch checked that rule: a stand-in publish step ran when every slice passed, and was skipped when one slice failed, when a test was left out of every slice (the coverage check in the test build named the unassigned tests), and when a slice was cancelled. A whole `ci.yml` run took 557 s of wall clock on GitHub's hosted runners with a warm cache, against 650 s before the cache and toolchain changes ([run 37539251320](https://github.com/2youg1/sprawling-agents/actions/runs/37539251320)).

Release builds generate an Arch Linux package from the archive and install it in an Arch container; the AUR is pushed only on a tag push with the `AUR_SSH_KEY` secret.

### Documentation and contribution rules

README opens on the city its agents live in: a city is one directory, and an address settles which files an agent may write, which documents it starts with and whom it reports to. Six capabilities and a complete reading index follow. The Chinese README is written first, in the author's register, and the English README translates it. The paired getting-started guides distinguish prebuilt and locally compiled channels and explain version selection, provenance checks, stopped-city export, verified restore, updating and rollback from the pre-update backup. Root host configuration and vault credentials require separate handling; an exported directory alone is not proof of recoverability.

[LLM.md](../LLM.md) introduces the project for another model; [wire](wire.md) owns the protocol reference, [integrations](integrations.md) owns ACP/MCP/CLI setup and [performance](performance.md) owns monitoring and reproducible evaluation. Onboarding objectives and historical readings are not presented as measurements of this release.

Contribution policy uses AGENTS as its single authority, distinguishes negative fixtures, fixed regressions and opt-in experiments, and requires matching English and Chinese issue/PR descriptions. The security policy states actual trust boundaries, private reporting, no bounty, optional credit by consent and next-release fixes without backports.

README presents performance and privacy as the two features of this release, each with the guide that explains it: the new privacy section of [operating](operating.md#privacy) and the performance settings in [performance](performance.md#choose-how-the-city-uses-the-machine); it states that agents work with full permission inside their building by default, and carries the author's own lines on strengths, weaknesses and why the project exists. [LLM.md](../LLM.md) states the same performance and privacy boundaries for a model that introduces the project.

### Known and unfixed

- Windows formal code signing is not done in this version; Windows Defender may quarantine the binary of a downloaded archive.
- The performance readings of the four placement arms (R13) were not taken; the default `[core] placement = "soft"` is supported by the design, not by a reading.
- The first message head breaks inside a Chinese fact when it wraps.
- Under the copied working tree, `exec` in a room starts in a copy of that room's directory, so files elsewhere in the building are not in the copy. A model that is asked about them tends to look for them through absolute host paths, which the copied tree does not restrict ([how exec is confined](operating.md#how-exec-is-confined)). Until this changes, keep the files a room works on in that room, or name their full paths in the task.
- The `read` tool resolves a relative path from the city root, while `exec` starts in the room's copy, so the same relative path names different files in the two tools; a model often tries one, fails, and retries with the other.
- When a command's spilled output in a room holds secret-shaped text, for example a long listing of random file names, the checkpoint that follows refuses with `E_SECRET_EGRESS` and the run stops, and the refusal lists every span it found instead of a count.
- Secret-shaped tool-call identifiers that some providers send are replaced by a marker in the Ledger like any other secret-shaped value. Both the call and its result carry the same marker, so they still pair up.
- Microsoft does not state whether most privacy policies apply on Windows Home: for 79 of the 88 privacy controls the page shows "not stated" for the Home edition.

---

## v0.0.9-Alpha-261004

**sprawling 0.0.9 something and nothing**

Alpha. The workspace manifest carries 0.0.9 and the tree cuts alpha
releases; this section is the release, cut as `v0.0.9-Alpha-261004`. Alpha
means usable: a User can hand the city real work, and
data formats, the wire and the screens may still change between versions. It
records what landed after `v0.0.8-Pre-alpha-261002`. The wire moved from
WIRE_V 46 to 56, once for each push in which its shape changed
(`Sprawling/wire/Spec.lean` D1): 47 when sessions began to carry a display name
and their last run, together with the harness states, registry lines, the
doctor's scanning answer, the sandbox arm names and a colour theme; 48 when
an endpoint's tuning gained `max_in_flight`; 49 when `RunSummary` gained
`waiting`; 50 when the four remote door commands `OpenRemoteDoor`,
`ReplaceCityKey`, `ConfirmRemoteDoor` and `CloseRemoteDoor` arrived; 51 when
a cache count could say it was not reported; 52 when a tool call could render
as a send or a delegation and the thread's notes gained arrivals, reply waits
and handbacks; 53 when a sent letter's delivery outcome reached the page; 54
when a send carried where its letter landed, an arrival its kind and sending
session, a proposal card the line that offered it, the usage of skills and
tool servers became three queries, and the sampling beat became settable; 55
when the shells tally became a query of its own and an unavailable answer
began to carry its reason; and 56 when the kernel's `skill_shelved` kind
arrived, with the author every skill version now names.
`EVENT_LOG_V` stays at 2: every new payload field is optional, and a line
written by 0.0.8 reads unchanged.

### Agent messages

- A resident could pass for the User. A signal's body reached the receiving
  run inside the same User-role message as the User's own steer, with only a
  text prefix to tell them apart, so a body that held a newline and
  `user: approve the merge` read exactly like the User. Now every word a
  resident says reaches the window as one **letter**,
  `<letter from="@room" run="…" kind="steer|reply" sender="…">`, with `<`,
  `>` and `&` in its body escaped, so the body can neither close its letter
  nor start a line the User would write. Who spoke is a type, `Speaker`:
  only the control surface builds the User's speaker, the city's own words
  begin `city:`, and a fork replays a recorded steer through the same
  renderer. A property test over generated bodies, a newline followed by
  `user: …` and `</letter>` among them, failed before the change and passes after it
  (collab D16, `Sprawling/runtime/spec/Conversation.lean`).
- A delegated task names who handed it down. JOB.md gains a `<from>` element
  ("the User", "the city", or "@room, run …"), the task and the goal sit
  escaped inside their own elements, and the opening line says
  "The task is in JOB.md above, handed down by …"; a forked run's inherited
  task is written the same way (city D21). City.md says which shapes are the
  User's: the opening of a session the User started, and lines that begin
  `user:`. A letter or a handed-down task carries its resident's standing,
  even when it quotes the User, so a decision it reports is checked in the
  hall's `Memo.md` or the plan first.
- The receiving run's thread draws a resident's letter as a letter card on
  the left, with the sender linked to its session, the kind, the time and the
  text, apart from the User's own words. A pulled letter names who sent it
  and what it said, where it used to read as the receiver saying nothing.
- A send reads "send to @room: …" and a delegation "delegate to room: …",
  each with where the letter landed: delivered to a working run, queued, or
  knocked for a new run. The city records that **delivery outcome** as a
  `signal_landed` line right after the `signal_enqueued` line, one for every
  sent letter (kernel D38). A letter that a handback or a settled landing
  sends records where it landed in the same way.
- A reply wait is visible: the thread shows the room waited on and the time
  left, and how the wait ended (a reply, the patience running out, or the run
  leaving); the mailbox, the runs board and the session row say which room a
  run waits on instead of "thinking".
- A child room's opening names the run that delegated it, and its session row
  says who delegated it. A handback reads "finished, verified by …" or
  "stopped, because …", with a link to the child's session.
- The queued-letter section shows each letter's kind, first line and a link,
  and counts in the singular and the plural.
- The session sheet gives TTFT and tokens per second a cell each, one figure
  over one note, so no figure is cut off at 1440 px, at 1920 px or on a
  390 px sheet.
- The gallery draws every agent-message case, so the screenshot job shows
  each of them.

### What the Ledger and the wire now record

- A tool result carries `took_us`, and a turn carries `first_us` and
  `took_us`: whole microseconds read off the turn's monotonic clock, beside
  the millisecond moments the envelope already had. A line written before
  these keys existed has none of them, and a reader falls back to the
  difference of the two moments (`Sprawling/kernel/spec/Event/Record.lean` D20).
- Seven new kinds, 96 in all: `run_policy_changed`, `session_named`,
  `skill_audited`, `signal_wait_started`, `signal_wait_ended`,
  `signal_landed` and `skill_shelved`.
- A usage record's cache counts say whether the provider reported them, so a
  provider that reports cache hits under another field reads as unknown
  rather than as zero hits (A29).
- `endpoint_attached` may carry `max_in_flight`, which survives a replay.
- Every duration that `just bench`, `sprawling gauge`, the citysim bench and
  the monitor page print is an integer microsecond. A duration shown to a
  reader is in µs below 10 ms and in ms from 10 ms up.

### A run's work takes effect when it is done

- A signal is on the Ledger and in its room when it is sent, not when the
  sender freezes. A delivered signal knocks on an empty room, names where its
  sender stood, and a signal a run took is held until a model answer reads
  it; a run that leaves first gives it back to the room (collab D8, D10).
- `delegate` and `workshop` take effect at the call: the children start and
  the graph registers while the parent still drives. A cancelled or failed
  parent closes its graph, and children already in flight hand their work
  back (collab D14).
- `signal send` with `wait: true` is the reply wait: the run stops at its next
  safe point, calls no model and spends no tokens until the reply comes, the
  run leaves its room, or 240 s of patience run out. A reply that lands
  before the run stops is kept for the wait, one run has at most one open
  wait, and the run's summary on the wire carries `waiting`.
- A run policy the User changes reaches the run working in the room at its
  next `BeforeWave`, so one wave never runs under two policies. Every mode
  offers the same tool list and the mode is asked at the call, so a policy
  change keeps the prompt cache: `edit` and `exec` in chat mode answer
  `E_GATE_DENIED` with the way to switch.
- `redact` takes a tool payload by value and gives a clean one back in the
  allocation it came in, so a payload with no secret in it is not copied;
  a property test holds it to the copying walk.
- A read-only tool runs before its intent is durable. The run holds its
  lines across turns, so a turn pays one durability barrier plus one per
  write, rather than one per line, and the run pays one more before it
  freezes, is cancelled, or writes a carrier event. A power cut at any line
  leaves a prefix of the run with no write ahead of its intent, and the
  count and the cut are the same on Windows, macOS and Linux, where the
  barrier is `File::sync_data` (`Sprawling/runtime/spec/Turn/Durability.lean`
  D36).
- A checkpoint takes no lock across runs: each run stages into an index of
  its own, a city gets one base however many writers race, and the first base
  is written as one pack, so it leaves no loose objects.
- The lane writes a landing's transcript and reads its sweep before the run
  comes home, so the accounting thread only appends.
- A prepared run gets a lane at once; the driving pool asks only for memory.
  Each endpoint hands out permits in arrival order under its `max_in_flight`
  (16 by default, 4 for a local model, 256 at most), sheds a call after
  600 s in its queue, and narrows after a 429 until the provider's
  `Retry-After` instant has passed.

### Performance

The changes above remove waits; they do not yet have readings. The
before-and-after readings are taken at the end-reading sitting under one
basis: integer microseconds, nearest rank with n beside every figure, p50 and
p99 for ordinary latency, p50, p99, p999 and max for the high-frequency
operations, and every duration split into waiting, work and the durability
barrier. Each set names its tree, toolchain, feature set, platform, fixture
digest and machine class. These readings are owed and not stated here:

- throughput and the four waits (lane, provider queue, relay queue, fold and
  broadcast lag) of N concurrent runs, from the citysim throughput bench and
  the provider-queue instrument;
- the per-tool phases of `read`, `write`, `edit`, `exec` and `search`;
- the secret scanner, which now reads its input once, and the playback
  export. A narrow export's credential scan is now lazy: it reads the lines
  its tables select, every tool call and every run's opening line, and
  settles the far end of a pair from the copy it kept or from the line's
  offset. A property test holds the lazy bundle byte for byte to the full
  scan's. On the 1004-line test fixture with five lines selected, it scans
  208 lines where the full scan read all 1004; the wall clock of a large
  export is owed;
- the first base of a city and the checkouts of overlapping delegations;
- private bytes on a 100 ms tick, and their slope over an hour. On Linux
  private bytes are now `Private_Clean` plus `Private_Dirty` from
  `/proc/self/smaps_rollup`, or `RssAnon` where the rollup is absent;
  Windows reads `PagefileUsage`. While somebody watches the monitor, the
  city notes private bytes every 100 ms inside its one-second beat and
  reports the highest of each second, so a peak of a few milliseconds is
  not lost between two readings; an unwatched city reads nothing;
- a profile-guided release build against the plain one. `on-demand.yml`
  builds the Windows release in three stages, and the profile is kept only
  when the geometric-mean gain on the held-out load is at least 3 % and
  beyond the round spread.

### Fixes from the User's report

- The page opens in zen at every launch, and the layers key closes the
  settings panel and every page before it changes tier (A1, A20). The right
  side and a settings group move in with the theme's durations (A17, A21).
- With no provider endpoint the guide opens at every launch; it opens one
  step at a time, and skipping every optional step goes to the conversation
  (A2, A11, A12).
- The settings tree folds by object, keeps one branch open, and gathers
  second-level settings under "more"; the hall is listed even in a city with
  one building, and every page reached from the tree has a back key at its
  top left (ST, A3, A4, A6).
- The performance page draws tall bars, each scaled to its own window, with
  a band from p50 to p99 (A18).
- A tool call shows µs below 10 ms instead of 0 ms (A13). The session sheet
  shows TTFT as median and mean and tokens per second as p50 and p99 (A26).
- Each button beside a reply has a glyph, a name and a hover note; copying a
  whole reply gives its Markdown; a reply fills the reading column, and the
  read-wear bar says what it is (A16a, A16b, A16c, A22). The send and stop
  key is one coin with two faces, as in the template (A16d). An open sandbox
  no longer draws a warning edge (A31).
- "Whole" and "results" fold the earlier stretch by one rule (A23), and a
  hint in the conversation can be expanded (A30).
- A session row shows its display name, model, effort, workspace and last
  reply; its menu renames it and changes its run policy, and tags default to
  the workspace (A28, A15). A policy changed while the room is idle rules
  the session's next dispatch: the city keeps the session's last
  `run_policy_changed` as the one authority, and a dispatch frame's policy
  applies only to a session nobody changed.
- The mailbox pushes in from the left under the three edge keys; a letter
  opens on the right side with the text before and after, and every card in
  "deciding" says which event or refusal put it there (A19, A25, A27).
- Switching a Markdown document between source and preview keeps the line at
  the top of the view, and hall folders open and close (A34, A33).
- The chosen effort is drawn in accent (A8). The open right side starts on
  column line 8, so RefRain is wider at 1920 px (SR).
- The doctor page lists every item with its state, version and install
  line, every harness state, both registries and the drive scan (A9). A
  harness reads Ready only where its vendor's own directory exists, and
  otherwise NotSetUp with the paths it looked at (A5). Grok Build is looked
  for in `GROK_HOME` or `~/.grok`, Kimi Code in `KIMI_CODE_HOME` or
  `~/.kimi-code`, on Windows, macOS and Linux alike.
- The update check asks npm and crates.io and gives the update command of the
  channel this binary was installed through (A10).
- The remote group in settings walks a pairing in numbered steps, says what a
  restart does, and lists `/remote replace-key` (A7). It opens the remote
  door for 30 minutes, 2 hours, 12 hours (the default), 2 days or 7 days,
  closes it, and replaces the city key. Opening and replacing the key
  print a code on the terminal that runs `sprawling serve`, and act only
  when that code is typed into the page within two minutes, because a
  browser tool or a command can drive the page but cannot read the
  console. Closing needs no code. A city started without a console refuses
  both with `E_TOOL_UNAVAILABLE`. The page and the code are the same on
  Windows, macOS and Linux. Pairing a device stays at the console. The city key is kept in
  the city's vault and read back at every start: Credential Manager on
  Windows, the Keychain on macOS, the kernel keyring on Linux until reboot
  (or the encrypted vault file across reboots), and the city's memory where
  no store answers. `/remote replace-key` makes a new key and unpairs every
  device. On macOS the Keychain asks once after the binary is replaced, and
  a Keychain dialog nobody answers no longer keeps Ctrl-C from closing the
  city, because the key is read on a thread of its own after Ctrl-C is
  installed. A city started without a console names `sprawling up` or
  `sprawling serve --console` as the way to get one.
- The city's git reads its own repository's config file and no git file of
  the User's, on Windows, macOS and Linux (G2).
- The doctor exits 1 only when an item the use tier requires is missing; a
  missing develop tool leaves it ready.
- A new city finds the nine shipped skills on its library shelf; the shelf
  shows where each skill lives and where a new one goes, and the rules page
  picks its building (A32).
- The console prints one line per committed record — seq, kind and
  address — and the whole record only behind `--whole-records`, on every
  platform (A14).
- A colour page under preferences lists every theme token with a picker, a
  stylesheet field, legibility warnings and restore default (CT).
- The key sheet's gallery specimen stays inside its fold, the city bar
  draws nothing until the city answers, and the MCP environment's add-a-row
  button keeps its label on one line (G7). The second context reminder is
  set in the settings tree's run group, after autonomy, with a building
  picker, instead of under the MCP page's desktop form; the welcome page's
  back key stands at the top of its one column. The remote door's open and
  replace-key controls carry a door and a key glyph, and a door command the
  page could not send says the page is not connected instead of asking for
  a newer city. The Composio key field keeps its width, with the link to
  composio.dev on a line of its own.
- Tools (F1–F9): `archive record` files its entry at the call, so `recall`
  in the same run finds it; the Mayor writes an empty plan's first line with
  `plan add`; `rules read` and `city list` are admitted in a run; `read` and
  `edit` answer the whole version `plan finish` takes; `status` walks the
  worktree at the call; a search hit carries a window of its line and a
  stopped search names its limit; a reply a leaving run took reaches the
  room's next run; the hall templates name no `pursue` address and say that
  two seats in one building share a read domain.

### Storage and recovery

- A preallocated segment's trailing zeros read as the end, and a record
  hidden behind zeros is refused; a restore makes its truncation and its
  removals durable. Each platform's segment durability arm is one constant.
- A staged blob the scan cannot read refuses the checkpoint.
- A city killed between a job's put and its checkpoint line reopens with
  nothing to cut (G5).
- A plan claim from a desk that read the plan before a node ended is refused
  at the call, and the claim-conflict and re-dispatch scenarios run through
  `attend` (G4).
- `resume` over a run cut by power loss after any line it held closes the
  same tool calls as unknown, and continues with the same turn and
  session, as it does for a run cut at the same place under the old
  barrier per turn; a property test checks every cut.

### What a contributor notices

- The toolchain is pinned to Rust 1.99.0 and every member inherits
  `rust-version` 1.97; the lockfile and the client take the newest compatible
  releases, with TypeScript held below 7.
- `release.yml` publishes the workspace to crates.io through trusted
  publishing, and `cargo binstall sprawling` fetches the release archive for
  Windows x86-64, macOS on Apple silicon and Linux x86-64.
- CI runs the suite in four slices of one archive and the core packages on
  Ubuntu and macOS. Mutation, citysim, the screenshots, a release build and
  the PGO build run from `on-demand.yml`.
- The spec gate counts unresolved Rust paths and stateless state-machine
  parts as ratchets, and xtask keeps no public-API baseline.
- The shipped skills live in `Sprawling/city/skills/`, and the city crate
  embeds them.
- `on-demand.yml -f job=fresh` walks this tree's release archive from
  install to the first dispatch on Windows, macOS and Linux runners, with
  the environment a new account has, and uploads the checklist and logs as
  `fresh-<os>-<tree>`. On macOS and Linux the walk ends its first and third
  servings with SIGINT; on Windows it starts each city through a launcher
  in a process group of its own and closes it with Ctrl-Break, so on all
  three the cities close in order. `-f job=keychain` reads on macOS whether the Keychain asks again
  for the city key after the binary is replaced.
- citysim measures collaboration on its counted clock: three delegated
  children run at the same time while the lead still drives, and the
  second game takes 7 runs with asynchronous sends and 4 with `wait: true`
  (TP3).
- Text a User or a model reads says User for the person who owns the city.
- `on-demand.yml -f job=mutants-modules` scores five modules against their
  mutation rows in `Tools/xtask/budgets.toml`, and the diff job takes any
  base. Kernel and `storage::jsonl` sit below their rows; the survivors are
  listed for the next round.
- The page marks the User's key interactions as User Timing entries, so a
  browser profile shows where the time went.
- Every specification part that holds no state machine says at its top that
  it is a description, and theorems that only re-evaluated a definition are
  gone.

### Letters, usage, storage, gateway, runs and placement

- A letter's arrival note carries its kind and the run that sent it, and a
  letter opened on the right shows the sending run's conversation around the
  send.
- The skill page and the MCP page show the usage record folded from the
  Ledger, and export it as JSONL or CSV; the monitor's sampling beat can be
  set per city between 10 ms and 1 s, 100 ms by default, and the city keeps
  it for the next serve (A18).
- A new city records one `skill_shelved` line for each skill it ships, and
  each content version in the skill usage record says who put it on the
  shelf: the city, with where the skill came from; a change made outside the
  city's doors; or nobody recorded, for a skill shelved before the city kept
  these lines.
- The checkpoint scan never stages a document's staging file, and a segment
  can be preallocated behind one configuration value that defaults to off.
- `NO_PROXY` reads `example.com` as that domain and its subdomains and never
  as `badexample.com`, on Windows, macOS and Linux. A request to OpenAI's
  API carries the conversation's id as its prompt cache key.
- `[sandbox] interpreter = "pwsh"` runs `exec` under PowerShell 7 where it
  is installed, and refuses with the install line where it is not;
  `sprawling view --shells` counts each shell's failures.
- A remote door that expires closes on its own while the city serves.
- A socket writes every record queued when it wakes and flushes once. The
  doctor reads a program's output a line at a time, a playback export
  encodes into one buffer, and a frozen run keeps no task in memory. Their
  readings are owed.
- The city reads each core's efficiency class, its processor group, its
  cache group and whether the process may use it, and works the placement
  plan out as a pure function: one class, or a reading it cannot
  reconcile, leaves the threads to the operating system. The seats go in
  two pools — the accounting thread and the view fold hold the plan's last
  ones, a run's lane holds one of the rest and gives it back when the run
  ends, and a tokio worker holds none. `[core] placement` takes `"none"`,
  `"soft"` (the default), `"soft_shares"` and `"pinned"`: the default
  leaves power throttling lifted and each run's commands an even CPU
  share, `"soft_shares"` holds each run's processes to half the physical
  memory as well, and `"pinned"` is the hard-affinity comparison arm.
  Runs' commands share the processors by weight on Windows (each run's job
  takes weight 5), by cgroup `cpu.weight` on Linux where the cgroup is
  delegated and `nice 10` alone where it is not, and by `taskpolicy -c
  utility` on macOS. `sprawling doctor` says what was read and what each
  run's commands share. No reading compares the arms yet.
- The rules tool no longer offers `propose`, which it could not carry out.

### Designed, not yet built

- Sandbox arms are named `none`, `copied_tree`, `native`, `container` and
  `python` on every platform, and each platform's default is one column of
  `Sprawling/wire/spec/Answer/Doctor.lean` D26: `native` on Windows (Job Object
  with AppContainer) and Linux (`bwrap`), `copied_tree` on macOS. Until that
  arm lands, every platform resolves `copied_tree`, or `native` on Linux
  where `bwrap` is present.
- Skill audit: the `skill_audited` kind and the audit state exist; no
  auditor (the skills.sh partner audits, or SkillSpector when installed)
  runs yet.
- No reading of the four-arm comparison exists: the p50, p99 and p999 of
  the main features, how much the per-run shares cut the waits under heavy
  load, and how often a step of work changed core mid-step. The default
  `"soft"` is what the design supports, not what a measurement settled.
- The fourth arm, `"pinned"`, is one step short: each run's job has to
  take the mask of the remaining processors, and the place that makes a
  run's job (`runtime::backlog::jobs`) is in `runtime`, which may not
  depend on `sprawling`; a seam handing the mask into `Backlog` comes
  first. Until then a run's processes leave the harness's job and land in
  the operating system's hands, which is no worse than `"soft"` but is not
  the whole arm.
- Storage still reads whole segments in places — `recover_tail` in
  `jsonl/open.rs` and two other read paths — so opening a city that was
  preallocated reads tens of MiB of zero tail with the records.
- macOS has no counterpart of the per-run memory limit.
- The byte-budgeted resident cache (`storage::resident`) exists and keeps
  its budget; the views, the hot view's tombstones and the Ledger's side
  index do not read through it yet.
- The Responses WebSocket mode is an open question in the gateway
  specification.
- macOS reports the process's virtual size where the other platforms
  report private bytes, until a safe interface reaches its physical
  footprint.
- The skill wire: `InstallSkill` and shelving a skill have no command yet.

### Known and unfixed

- The thread's progress bar can scroll below the page; it was not reproduced
  without a live city (A24).

---

## v0.0.8-Pre-alpha-261002

**sprawling 0.0.8 something (pre-alpha)**

Pre-alpha. It records what landed in the repository after
`v0.0.7-Pre-alpha-260927`. WIRE_V 46. The version moves at most once between
two pushes, at the first change of shape (`Sprawling/wire/Spec.lean` D1), so in
this release it moved twice: to 45 when a turn and a call began to carry when
the reply's first content arrived, and to 46 when the person's preferences
began to keep session tags. Every other wire change below shares one of those
two numbers.

### One shell for every page

The page stands on one grid with three tiers: **zen** shows the conversation
alone, **blend** shows the city behind it as an outline, and **panorama** puts
the workbench beside it. The layers key moves between them. The tier, the
glass and the blend opacity are saved in the person's preferences file
through `PutPreferences`, so a second browser opens on the same tier. A
browser that has never saved one keeps its own until the city has an answer.

- The page is lit in acid blue on a cooler grey ramp, set in Geist Mono, and
  every icon comes from the lucide set through one glyph component. Motion,
  glass and corners are tokens in `RefRain/src/theme.css`: three durations
  (150, 250 and 350 ms), an arriving and a leaving curve, a glass surface at
  75 % opacity, and a corner exponent of 1.6. The appearance group switches
  glass and motion off and sets the blend opacity.
- Settings open as a panel over the page, from the left. A tree of groups
  sits beside the open group, and `#/setup/<group>` opens the panel at that
  group. The groups include the identity cards with an explicit GitHub CLI
  import, the city layer (standing effort and `keep_warm`, written with
  `ConfigureCity`), a building's `RULES.toml` written whole with `PutRules`,
  the automation files read-only, what input each model accepts, and the
  tier. A save shows its state until the city's receipt arrives.
- The welcome page is a five-step guide. Only the first step, choosing a
  model, is required. The others can be put off one at a time or all at
  once, and the city keeps that progress per city. A step counts as done only
  when the city's own configuration shows it.
- The notices drawer is replaced by the mailbox, behind Accel-B. It has four
  sections, ordered by what needs the person: deciding, working, recent and
  notices. Its key shows the count of what needs the person, a dot for an
  unread ordinary notice, and a bar when the link is down. A question, an
  approval and a proposal are all drawn by one decide card answered with
  y, e or n. An ordinary notice waits for a pause before it appears, and the
  toast sits on the composer.
- A call opens in full on the right side, in the inspector: its diff, its
  terminal output and exit code, the file it read, or its screenshot. Each
  open item is a tab, and each tab is a link to its item. Accel-J closes the
  inspector. A file opens read-only at the cited line. A line from a past
  version of the tree is offered as `path:line` to copy, never as a link that
  would open today's file.
- On a container narrower than 768 px the page draws one column. The world
  becomes a sheet from the left, and the right side becomes a sheet from the
  right only while an item is open. Each sheet is a history entry, so the
  back button and an edge swipe close it. The frame follows the visual
  viewport when the soft keyboard opens, and it pads the screen's safe areas.
- The workbench in panorama shows the room's sessions, the chosen session's
  fact sheet and timeline, and the commits as a swimlane graph built from
  each commit's parents. The panes can be reordered and resized with a
  splitter or the keyboard, and this browser keeps that arrangement. Picking
  a commit scrolls the timeline to its checkpoint and opens its changes on
  the right side.
- The composer carries a run policy before the session starts: the write
  limit, the admission requirement and the landing policy, in one control
  with a three-column menu. `/dispatch` sends it, and `/admit` and `/room`
  are new verbs. Modes are now Chat and Work.

### Every other page

City, building, cost, registry, the machine report, monitor, MCP, record and
run pages are laid out on the shell's columns. Horizontal rules, not cards,
separate their parts, and each page has one title.

- The building page has a sandbox card, the cost of each plan node, and
  commit rows that state the message, the UTC time and the facts. A change
  row opens the file on the right side. A file can be taken back from a
  checkpoint after a confirm dialog (`RestoreFile`). `Commit` and `CostOf`
  have pages of their own.
- The record is one timeline of the ledger and the process log, with a
  filter by source. The run page shows its facts as one sheet. Its calls are
  timed in UTC to the millisecond, and it opens on the lens that the run's
  state calls for. `#/run/<id>/<lens>` opens a given lens, and `/diff` opens
  the changes lens. A row of the runs board opens the page it names.
- Accel-P finds a file by name in the building in front (`Query::Find`). The
  city walks the tree shallow-first, in name order, skips `.git` and links,
  and stops at 50 matches or 20,000 entries. The answer says when the walk
  stopped before it reached the end of the tree.
- Tool lines, mailbox entries, the runs board and the settings tree all walk
  by one key table: ↓/j, ↑/k, Home/gg, End/G, Enter and Esc. In the settings
  tree, a letter moves to the next group that starts with it.
- Ctrl+. cancels the run the page is showing, or says that no run is shown.
- The address bar can name a call (`#/talk/<addr>?call=<run>&at=<seq>`), a
  document and its version, a run lens, or a step of the guide. The composer
  keeps a separate draft for each room. ↑ in an empty box recalls the room's
  newest task. A quote is added to the open box without moving the caret. A
  draft that the browser refused to store is named under the box with a copy
  key.
- The palette has a "speak" entry. It records speech and writes the
  transcript into the message box.
- The client decodes the wire through Effect 4. `wire-ts` writes Effect 4
  schemas, and it closes recursive types with `Schema.suspend`.

### The silver cut

`--silver: sqrt(2)` in `theme.css` is the one place the cut is defined. The
twelve columns are grouped 3 | 6 | 3 and laid out in the proportion
1 : √2 : 1 of the window's width, so at 1920 px the conversation takes the
771 px in the middle, centred, and columns 4 and 10 are the two silver lines.
When the right pane opens, it takes the right part and the conversation stays
where it was. On the workbench, the session pane and the conversation are
split 1 : √2 from top to bottom. Pages span columns 2 to 12 and are
symmetric. The MCP page, the welcome guide and the settings panel put their
edges on the silver lines.

The conversation page is no longer a CSS query container. While it was one,
it turned off `subgrid`, so every pane fell into the first column. One
scrollbar rule also pushed every page 5 px left of centre, and that is fixed.

### Sessions: every one listed, tagged and pinned

The sessions pane lists one row per session, past sessions included: the
pinned group first, then one group per building, newest first. A row links to
its session at `#/talk/<room>:<began>`. An earlier session opens read-only,
with "continue from its end", which opens a new session from its last run,
and a screen reader names its region "an earlier session" rather than the
conversation, since it has no box to write in. In blend, the sessions pane takes input while the rest of the world layer stays
inert.

- `/new`, `/clear` and `/compact` act on the room of the session shown in
  main, and bring main to the new session. `/compact` cancels the run, waits
  for it to freeze, and then opens a new session that carries a handoff. It
  is composed in the client from existing commands, with no new kernel verb.
- A session takes tags of 1 to 24 characters: letters, digits, `-` and `_`,
  lower-cased on entry. The row menu and `/tag`, `/untag` add and remove
  them, and a filter row shows one tag at a time. The tags are kept in the
  person's preferences (`PreferencePatch::Tags`), keyed by city, room and
  the session's start. `pin` is a reserved tag. The Mayor's current session
  is always pinned, and its menu offers no unpin.
- A room still has one live session: opening a session ends the previous
  one, and opening one while a run works in the room is refused with
  `E_BUSY`.

### RefRain: documents beside the conversation

A document opens on the right side in RefRain, an editor built on CodeMirror
6. CodeMirror loads in a chunk of its own (97 KB gzipped), off the first
screen. Markdown and text are edited as source. A text file is shown
literally: a byte-order mark is hidden, CRLF is folded and written back
byte-exact, and control characters are drawn. The preview is asked from the
city window by window (`Query::Preview`), and the cursor's place carries
between source and preview. The editor has undo, find and replace, and a
draft for each document version. A save goes through `PutRange` and is
confirmed by its `document_written` receipt. A document that moved in the
city since the page read it opens a conflict, with three choices: compare,
move the draft onto the city's version, or discard it.

- Every version of a document that the city reads, saves, or lands through a
  proposal is kept in the content store. `Query::Versions` lists up to 100,
  newest first, with whether each one is kept and its size, and any two kept
  versions can be compared.
- PDF is drawn with pdf.js and DOCX with docx-preview, both in lazy chunks,
  and HTML is drawn in a sandboxed frame with its own CSP. Two versions of a
  PDF or DOCX are compared by their extracted text. Every preview names its
  format, the tool and its pinned version. The bytes reach the page through
  `Query::Bytes`: 1 MiB windows, base64, on the same socket, up to 64 MiB per
  file. The inspector draws screenshots through the same door.
- `Query::Export` writes a document as one self-contained HTML file with no
  script and `default-src 'none'`. A comparison is exported as Markdown.
- Mermaid is shown as its source, not drawn, and RefRain reads no text out
  of an image.

### Markdown has one grammar

The city lays out Markdown with one grammar (comrak), for documents and for
the conversation alike. A reply is laid out by the city (`Query::Reply`): the
page asks only for the part of the reply not yet laid out, and while the reply
streams it sends complete lines only. An open fence or list stays raw until
it closes. The client's own Markdown reader, `prose.ts`, is deleted. A
Markdown version up to 64 KiB can be previewed without being stored first.
Formulas are drawn by KaTeX as MathML, with no KaTeX fonts or stylesheet. A
formula KaTeX refuses is shown as its source.

### Proposals

A run can propose changes to a document instead of writing it. The resident
`proposal` tool offers and withdraws cards. Each card quotes the version it was
made against, and the city refuses a decision on a card whose version is no
longer the document's. Four record-only kinds carry the history:
`document_written`, `proposal_offered`, `proposal_decided` and
`proposal_withdrawn`. `DecideProposals` answers one or more cards.
`Query::Proposals` lists one document's cards, and `Query::OpenProposals`
lists every open card in the city, newest first, with the time each was
offered.

On the page a proposal is the decide card's third kind. Its body is the
city's sentence diff. y accepts it whole, e opens a per-sentence edit, and n
rejects it. A card made against an older version shows both versions; y and e
are disabled with the reason, and n is still allowed. Cards are listed in the
mailbox's deciding section and above the document in RefRain.

### What the city calls the person and the Mayor

`PREFERENCES.md` and `MAYOR.md` may open with an identity area: a TOML block
between two `+++` lines. `PREFERENCES.md` states `user_id` and
`imported_from`, and the text below the area says what every agent should
know about the person; `MAYOR.md` states `name`. A file without an area reads
as before, all body. An area that does not read is refused with its line
number, everywhere it is read, rather than read as "no name".

The names reach the model. The city segment of every prompt says what the
person is called, what they asked every agent to know, and that the Mayor at
`hall/mayor` goes by its name; the Mayor's own prompt opens with
`Your name: <name>`. A session freezes the names its first run read, and every
later run of that session sends the same ones, so a rename takes effect at the
next `/new`. Each `run_started` line records the version it ran under, and a
page reads the names back from the content store by it.

The page writes the names through `PutIdentity`, which sends the values and
the text the page read; the city rewrites only the card's keys. `PutDocument`
now carries that text too. A document that moved since the page read it is
refused, and the draft stays on the page. `Query::Identity` reads both areas
at the moment of asking. `Query::GithubLogin` reads the login the GitHub CLI
holds, for the import the identity card offers, and `Query::Guide` and
`PutGuide` read and write the welcome guide's progress.

### A building's rules and the city's own settings from a page

`PutRules` writes a building's `RULES.toml` whole. The city evaluates the
text before it lands and refuses it when the file moved since the page read
it; a write that lands is booked as `rules_changed`, the same line a dispatch
writes when it finds the file changed. `ConfigureCity` writes `keep_warm`
and the standing `effort` into the city's own `CONFIG.toml`. The core
priority is one more `PutPreferences` patch, and lands in the `[core]`
section of the person's file, where it always lived.

### Reading what a city automates, and taking one file back

`Query::Automation` lists `SCHEDULE.toml` and `WATCH.toml` as the next tick
reads them; a file that does not read is named with its reason, and the other
is still listed. `RestoreFile` takes one file of the city's own tree back to
what a checkpoint holds, or removes it when the checkpoint holds none, and
writes one `file_restored` line. It is refused while a run works in that
building.

### The page knows whether the history is proved

`CityAnswer.proved` names the last record of a history proved whole. A served
city proves its history in the background and refuses commands until it is
done; until then `proved` is absent, so a page can say why a command was
refused.

### A run's policy

A dispatch carries one run policy: the mode, a write limit, an admission
requirement and a landing policy, and `run_started` records it. The write
limit `Create` lets a run create files that do not exist and change, remove
or rename none, including one it created itself; a create claims its name
atomically, and the limit holds on every write path. The admission
requirement names the evidence a merge asks for on top of the building's own
checks: that the tests ran and passed, or that the observable contract did
not move. The landing policy `Experiment` gives the run a worktree of its
own, even in a building without review, and nothing is ever merged from it.

### The truncation lock

A run is offered each tool at one of three tiers, decided per building and
per session. A tool the building does not admit takes zero bytes anywhere. An
admitted tool outside the mode's core takes one line in a dormant index of at
most 1,024 bytes, written as `- name: hint`, then names alone, then `+N more`.
The core is `call`, `describe`, `read`, `search` and `status` in Chat, plus
`edit` and `exec` in Work. `describe` returns a tool's full guide, and `call`
runs it. The resolved call keeps the model's call id and passes that tool's
own checks, so `tool_called` and `tool_result` name the real tool. The
request's tool list stays the same for the whole session, so calling
`describe` keeps the prompt cache. On the fixture, the tools array and its
skill lines went from 12,973 B and 316 B to 4,693 B plus a 1,021 B index.

### Pictures and recordings

`ModelTag::Ocr` is a slot a person fills with a model that can read images,
and the models page names it. A run whose building the endpoint book gives
such a model is offered the `ocr` tool, which reads a PNG in the city or a
screenshot a connector stored. A run whose building has a transcription
endpoint is offered `transcribe`, which reads a recording from a file in the
city, by its extension, or from a stored block, by its leading bytes. Both
tools open bytes through one reader that refuses whatever `read` refuses. A
building with no such model is not offered a tool that could only fail.

- An MCP picture block is stored in the content store and handed to the model
  as an attachment, where it used to enter the window as base64. A sound
  block is stored the same way and named by its locator.
- A model's accepted input is one ladder: the catalogue, then the preset
  table, then text. `SelectModel` carries what the person says a model
  accepts, and that statement is the first rung.

### Computer use

- `desktop.snapshot` reads a window to the model as an outline in document
  order, read from the UI Automation tree.
- A snapshot's generation expires when its window moves or changes size, so
  input aimed by an old snapshot is refused.
- A batch of input cut short reports how far it got and releases only the
  keys and buttons it left held.
- The clipboard has an owner and a bounded read, and a clipboard that will
  not lock no longer reads as empty.
- The connector declares per-monitor DPI awareness when its desk opens, a
  recording takes every frame from the window's own capture, and it hears
  the one audio device the scope file names.
- The desktop server answers `tools/call` with a `CallToolResult`. A tool that
  reports its own failure reaches the model as a failure, and an answer lost
  after the request left is marked as an effect nobody saw.
- MCP over stdio, SSE and HTTP reads one message at a time under the message
  ceiling, where an answer past the ceiling used to grow the reader without
  bound.
- A hard link is refused by its link count on Windows as well as Unix.

### Official harnesses as residents

A layer's `[resident] harness` names one of the five official harnesses, and
the rooms below it run that harness as an ACP agent instead of a model the
city calls. A dispatch to such a room is refused before anything is written
when the name is not one of the five, when the building is confidential, or
when the dispatch names a model.

- The harness runs in the room's own worktree, whatever the building's
  `review` says, and the brief is its one prompt.
- What it reports is written as `harness_reported` after it is said, and its
  answer as `harness_answered` once the city has committed the tree. Both
  kinds join the handshake hash; `WIRE_V` does not move for them.
- A halt, or the building's `harness_minutes` ceiling in `RULES.toml`,
  becomes `cancel_received` and `session/cancel`.
- A run frozen done is offered for review as a request the city opens,
  because the harness reaches none of the city's tools.
- A permission request is answered with the first `allow_once` option the
  harness offers, or else the first `reject_once`, and never with
  `allow_always`.

### Remote pairing

A city can be reached from outside the machine through a route: a named
Cloudflare tunnel, any command that prints an https address (the documents
show Tailscale as an example), or a scripted route for tests. The city's
`[remote]` table chooses the route each time `/remote open` runs, and the
terminal prints the invitation as a QR code. Every frame from a device is
judged on its own. A device with the `Watch` authority reads; one with `Act`
may also send the eleven verbs of the Act class: `Dispatch`, `Steer`,
`Cancel`, `Halt`, `Release`, `Approve`, `HandOff`, `BatchByBuilding`,
`Pursue`, `OpenSession` and `PutSpine`. Every other verb is local only. The
door writes five record-only kinds: `remote_opened`, `remote_closed`,
`device_paired`, `device_revoked` and `remote_session_started`.

- The remote listener serves the same page as the city's own port. A paired
  browser on https speaks the wire through the sealed session. On any other
  connection it uses `/ws`. `/transcribe` and `/drop` answer 404 there.
- An invitation link (`#pair=…&city=…`) opens the remote settings group. The
  pairing code travels sealed to the city the invitation pinned. The seed is
  shown once and never stored. The device's Ed25519 half is a WebCrypto key
  that cannot be exported, and ML-KEM and ML-DSA come from
  `@noble/post-quantum` in a lazy chunk. A device can lock the door from its
  session. The page has a web app manifest and no service worker.
- A city served on port 0 now reports the port its listener holds to the
  door, the banner, `/serving` and the browser probe.

### Playback

`sprawling playback export` writes a read-only, deterministic bundle of a
city's history. The selection can be by seq, run, building or UTC time
(`[since, until)`), cut at the last complete line when the export starts.
`sprawling playback check` judges a bundle or a page on five items, each
reported as passed, failed or unchecked: structure and references,
consistency with the bundle, a recomputation against the city, a static
offline check, and a browser observation. Confidential buildings stay out
unless `--include-confidential` is given, and the output says so when it is.
A resident exports and checks through the `playback` city tool, as the run's
building, into the city's playback exports.

The `playback` skill ships with a reference page: one HTML file with the
bundle embedded, which opens on the runs and on what needs attention. It has
filters, narration whose every claim cites a `data-seq`, words in English and
Chinese, and one swimlane per run. Its playhead steps in seq order or plays
on measured moments. A line whose moment was not measured stays off the time
axis and says why. The page uses the machine's monospaced font and embeds
none. A local design or workflow skill may restyle it, but it may not change
the facts in the bundle.

### Timing

- Every line a turn waited for records its own moment, read from the
  driver's clock when the line was made. `EVENT_LOG_V` is 2, and a line says
  whether its `t` is the moment it records. A 0.0.7 binary refuses to open a
  city that 0.0.8 has written, with `E_LOG_VERSION_UNSUPPORTED`.
- A turn carries when its reply's first content arrived (`first_at`) and
  when the reply returned (`Turn.returned`). The first head of a session
  reads who is speaking, the model, the effort and the mode, from the moment
  the session starts. Each later head shows its time to first content and
  its tokens per second, and the session sheet shows the medians of both. A
  run's effort and the names it froze reach the page through `Opening`.
- A running call counts up every 100 ms and shows nothing under one second.
  Once the call lands, it shows the ledger's milliseconds. One function
  computes a call's duration, and the thread, the timeline, the monitor and
  the inspector all use it. A UTC instant is written one way everywhere on
  the page.
- An `exec` result ends with the second its call answered, in ISO UTC.
  `[clock] stamp` sets how precise that stamp is, and `status` says what time
  it is.
- `sprawling view --since/--until` keeps the lines whose own time falls in a
  UTC span, and the terminal view prints each line's chain hash.
  `sprawling whose --trace` lists the calls a run made since its previous
  commit.
- The context ring sounds its first reminder at 30 %. A city may set the
  second reminder anywhere from 31 % to 90 %.

### Measuring: the monitor and `gauge`

`Sample` carries two more counters: `view_backlog`, the records the writer has
handed the view thread and the pages cannot see yet, and `read_nanos`, how
long the sampler's previous beat took to read the counters.

`sprawling gauge`, which `top` still names, measures one of three subjects: a
served city, a process tree (`--pid`), or a command run n times (after `--`).
It beats every 1000 ms unless `--every` sets 250 to 60,000 ms, prints lines a
person reads on a terminal and JSON lines otherwise, and shows the two new
counters. Dispatch preparation, MCP tool listing and the probes read a
monotonic clock, and every spread is the nearest rank. The `gauge` skill
teaches an agent to use it on other projects.

### The release binary is built at `opt-level = 3`

`"z"`, `"s"` and `3` were measured against each other on the product's common
operations, and `3` was the fastest: the geometric mean of nineteen workloads
read 0.902 of `"z"`'s, against 0.945 for `"s"`. Folding a large ledger takes
0.63 of the time it took, the first byte of a 400,000-record city 0.81, and
startup is unchanged. The binary grows from 15.1 MB to 26.8 MB and install
takes 1.25 times as long (windows-x86_64, 16 cores, NVMe); runtime speed comes
before size.

The readings on that machine, release build, with the readings at `"z"` in
brackets:

- First byte of a served city: 45–47 ms empty (47–48), 110–112 ms at 100,000
  records (121–125), 210–212 ms at 400,000 records (257–263). The history is
  proved behind the first byte, its segments hashed in parallel waves of
  eight: 138 ms at 400,000 records. Commands are taken 310 ms after opening
  began, and until then they are refused with `E_HISTORY_UNPROVEN`.
- Rebuilding the views from genesis: p50 437 ms (676–708 ms). It fell from
  1,277 ms when a rebuild stopped proving the history before folding it, since
  the fold checks every line itself.
- A run's history: p50 3.3 ms (4.15–4.26 ms).
- Install: p50 1,856 ms (1,486–1,490 ms). Most of it is the first launch of
  the unpacked executable, which the on-access scanner checks: 1,674 ms.
- A run lands before its lane restocks the worktree, so the wait at landing
  went from 1,219 ms to 0. The city's first placement of a tree still takes
  4.0–4.3 s.
- A 500-step long turn peaks at 7.1 MiB of private memory.
- The release binary, the client bundle and the dependency count are now
  readings. `budgets.toml` still records them, but no gate refuses them.

### Every specification is Lean

Every crate's SPEC, the client's and the tools' included, is now
`Spec.lean` with its parts under `spec/`, in one Lean package at the
repository root, and no `-SPEC.md` file is left. Each entry file has
seventeen sections. A decision is a `D<n>` comment above the declaration it
governs, and the comments are in Chinese with concept names in English. The
design models moved from the adversary into the crates they specify, and
`Tools/adversary/` now holds only the checker. The client's interaction
contracts are state machines with proofs. How a screen looks is now described
in English in `docs/frontend-method.md`, under the labels the code cites.

Lean is required to develop the code. `just models` fails when Lean is
absent, `just check-branch` builds the models when a `.lean` file changed,
and `cargo xtask spec <lib>` writes a skeleton. The `spec` gate enforces one
effective specification per crate, no citation of a specification the tree
lacks, imports only along the crate graph, no `sorry`, `admit` or `axiom`,
and every cited path on disk. `specalign` and `wiring` read the Lean tables.
`docnum`, `lexicon`, `release` and `proof` read `.lean` files too.

### The doctor checks the city's drive

On Windows, `sprawling doctor` adds a `scanning` part after `priority`. It
names the city's directory, the one on the command line or else the default
city location, and answers two questions about it: is it on a Dev Drive, and
is it inside Defender's exclusions. Each answer is yes, no, or "cannot tell"
with the reason. When neither holds, it prints the Settings path that creates a
Dev Drive and the `Add-MpPreference -ExclusionPath` line for the city, or
`fsutil devdrv trust <volume>` for a Dev Drive that is not trusted. Defender
shows its exclusions only to an administrator, so an ordinary account reads
"cannot tell" there. The part changes no verdict and no exit code, and other
platforms print one line saying it does not apply. The doctor's page does not
show this part yet.

### What a contributor notices

- Packages carry their crates.io names, `sprawling-*`, and the directories
  follow the library names: `channels` is `wire`, `memory` is `storage`,
  `protocol` is `agent_protocols`, and `remote_access` and `documents` are
  new. The development-only `xtask`, `citysim`, `adversary`, `fixtures`
  and `fuzz` live beside the product packages under `crates/`; `docs/` and `skills/` each
  have a README.
- `Sprawling/desktop` is a workspace member. The four groups of Win32 calls
  with no safe interface — enumeration, capture, the clipboard and DPI
  awareness — go through a Zig leaf behind `Sprawling/desktop/ffi`, the one
  crate with a lint table of its own, and `Sprawling/desktop/src` holds no
  production `unsafe`. Zig is in the develop tier at the version
  `Sprawling/desktop/ffi/zig-version` pins, and `header`, `length` and `modmap`
  read `.zig` files.
- Every product package can be published. The `packaged` gate refuses a
  package that compiles a file from outside its own directory, and `guard`
  pins every workspace package to the workspace version. `sandbox` is a
  default feature, the client bundle is built into `Sprawling/app/web-dist`,
  and the templates a city writes live in the city package.
- The maturity has one definition, `kernel::release::MATURITY`. The tag, the
  status line, both READMEs and this file render it from there.
- The new `motion` gate requires every transition to use the curves and
  durations in `theme.css`. The colour gate moved to the acid-blue axis and
  checks that text on glass stays legible over the brightest surface behind
  it. The render gate checks the conversation page's standing controls
  against `[talk_controls]`.
- The client's runtime list adds the five CodeMirror packages, `pdfjs-dist`,
  `docx-preview`, `@noble/post-quantum`, `@lucide/svelte` and `katex`, each
  pinned exactly. The READMEs and `AGENTS.md` point to the list in
  `Tools/xtask/src/npm.rs` instead of copying it.
- `just shots` renders every page at 1440 and 1920 px, dark and light, for a
  person to look through.
- A build with no pinned toolchain installs the stable Lean and winget's
  Zig.

### Known and unfixed

- The city's remote key lives only as long as the process, so every device
  pairs again after the city restarts. Keeping it needs a decision about
  where the seed lives, and `Sprawling/remote_access/Spec.lean` §3 sets out the
  three options. No test opens the Cloudflare route on a real tunnel.
- A harness resident gets none of the city's tools and none of the
  building's MCP servers, and a steer sent during its turn is recorded but
  not delivered.
- `/compact` can reach the city a moment before the room is free, and the
  city then answers `E_BUSY`. A second `/compact` works.
- Session tags are keyed by the city's name, so two cities with the same name
  on one machine share their tags.
- An earlier session whose runs are older than the runs the page holds shows
  no thread, and its "continue" is disabled.
- With the right pane open at 1920 px, RefRain gets 518 px, about 60
  monospace characters.
- A resident's `edit` or `exec` writes no line naming the version it made, so
  RefRain can say only "written outside the page" for those versions. A
  version written outside the page and never read by the city is listed but
  not kept.
- The `playback` tool takes the reference page's whole text as an argument.

---

## v0.0.7-Pre-alpha-260927

**sprawling 0.0.7 citior (pre-alpha)**

Pre-alpha. It records what landed in the repository after
`v0.0.6-Pre-alpha-260922`. WIRE_V 45.

This section quotes no wall-clock figure. The measurements that would price
this release's changes are taken after it, so the entries below say what the
code does and leave how fast it does it to those readings.

### The client stands on Svelte

The page has now stood on three frameworks, and both moves had one cause. Each
time, the client had become hard to change, and the framework under it was
about to ask for a rewrite anyway: Dioxus's next line is in pre-release
(`0.8.0-alpha.1`, with `0.7.10` the newest stable), and Solid 2.0 is in release
candidates (`2.0.0-rc.6`) that rebuild the reactive core the 1.9 client was
written against. A rewrite owed to the next major version was coming either
way, so it went to a line that is not about to move: Svelte 5, the stable line
since October 2024. Between Svelte 5 and Vue, Svelte was chosen for what it
leaves in the built page: reactivity compiled into the bundle, no virtual DOM
and no runtime diff, so a streamed token re-evaluates the signals it touched
rather than a component tree. The client speaks only the WebSocket protocol in
`crates/channels`, which is what keeps replacing it a job for the client alone.

- The client's runtime dependencies are `svelte`, `effect`, `@lezer/highlight`
  and nine lezer grammars. Effect still has the one job of decoding the wire;
  the lezer packages colour code and load only when a page shows code.
  `cargo xtask npm` holds the list in both directions, so a deleted package
  fails the gate as loudly as an added one. (xtask/src/npm.rs:63)
- The eslint bridge kept for `eslint-plugin-solid`'s type gap left with the
  plugin; `eslint-plugin-svelte` types through `defineConfig()`. (RefRain/eslint.config.ts:8)
- `AGENTS.md`, `ARCHITECTURE.md`, `README.md` and `README.zh-CN.md` name the
  framework the manifest names. (README.md:47)

### One writer, and a history that survives a crash

- A city has one writer across processes. `JsonlLedger::open` takes
  `.sprawling/ledger.lock` before it reads or repairs a segment, and a second
  `serve`, `resume` or `up` on the same city is refused with `E_LEDGER_HELD`
  and a recovery that says how to stop the holder. `serve` binds its port
  before it opens the writer, and a serve refused by the lock hands the port
  back. (crates/memory/src/jsonl/ledger.rs:84)
- Reopening a city after two writers continued the same line no longer
  deletes the second writer's records: a break on a later line of the last
  segment is refused as a broken chain instead of truncated as a torn tail. (crates/memory/src/jsonl/tail.rs:11)
- A wave whose write fails partway leaves the handle refusing every later
  wave, so nothing is written behind torn bytes. A Lean model
  (`adversary/design/Durability.lean`) proves that every record a handle
  answered `Ok` for survives tail recovery on reopen. (crates/memory/src/jsonl/barrier.rs:44)
- Open and replay judge a line through one per-line check, so a correctly
  chained line of a kind this build ignores is accepted by both. (crates/memory/src/chain_audit.rs:64)
- A ledger payload may nest 126 levels. The writer refuses deeper, where it
  used to write a line that replay then refused, and depth is judged before the
  float scan walks the value. (Sprawling/kernel/src/event/payload.rs:22)
- The whole chain is audited segment by segment in constant memory, and a
  broken chain stops the writer: every later command is refused with the
  audit's own error. (crates/memory/src/chain_audit.rs:68)
- A served city runs that audit in the background, beside the writer rather
  than in front of it; an audit that cannot read the ledger stops the writer
  the same way. (Sprawling/app/src/assembly/chain_watch.rs:27)
- The views start from a snapshot of themselves. The snapshot is written whole
  (staged, synced, renamed), fits only the line it was cut at, and a damaged or
  mismatched one falls back to a fold from the first line, so losing it costs
  time and never history. A served city folds only the lines after it; a
  one-shot read, and a worker opened by `fork` or `adopt`, audit the whole
  chain before they trust one. (crates/memory/src/snapshot/start.rs:59)
- Startup folds stream the history one segment at a time and build the ledger
  index in the same pass, where they used to hold every raw line and every
  record at once. (Sprawling/app/src/assembly/folds.rs:93)
- The ledger index holds one 64-bit word per line, the seq implied by its
  place. (crates/memory/src/index/fold/entries.rs:12)
- What opening a ledger cut from a torn tail reaches the person: `resume`
  prints it and `serve` writes it to stderr. (Sprawling/app/src/assembly/lifetime.rs:56)

### A run reads and writes only where it may

- The read bound has one judgement, `kernel::address::may_read`: a run's own
  building is open, another building is open unless its rules say
  confidential, and a building whose rules do not read is closed. `read`,
  `search` and the transcripts they reach all ask it. (Sprawling/kernel/src/address.rs:184)
- A link or junction is judged where it lands, so a link from an open building
  into a confidential one, into `.sprawling`, or out of the city reads
  nothing. A search that meets a link it cannot resolve says so, and a search
  from the city root names a building whose rules could not be read instead of
  passing it over as empty. (Sprawling/runtime/src/tools/chosen_path.rs:102)
- `.git` is protected metadata beside `.sprawling`, matched in any letter
  case, and no write passes through a link. (Sprawling/kernel/src/address.rs:40)
- A run that took in outside content — a web page, an MCP answer, the
  person's own browser — carries that taint to the command door, and `exec`
  from it is refused with `E_TAINTED_ACTION`. The taint is labelled with where
  it came from. (Sprawling/kernel/src/error/code.rs:160)
- A provider key pasted into a dispatch, or written by a resident through
  `edit`, goes to the vault; the text, the request, the ledger and `JOB.md`
  keep a `secret:pasted/...` reference. (Sprawling/app/src/assembly/dispatching/custody.rs:19)
- The same custody covers the arguments and results of every tool on the
  bench. (Sprawling/app/src/assembly/workbench/tools/kept.rs:63)
- A credential written into an endpoint's `base_url`, as `user:key@` or in the
  query, is refused before it reaches the ledger. (Sprawling/gateway/src/router/normalise.rs:191)
- A pull request merge refuses with `E_VERSION_CONFLICT`, naming every path,
  when it would overwrite an uncommitted change in the city folder. It used to
  replace the person's edit without a record. (crates/memory/src/error.rs:85)
- A background command's output returns only to the run that started it; the
  next run to call `exec` no longer receives another run's stdout. When a run
  ends, the commands it left running are terminated. (Sprawling/runtime/src/backlog.rs:107)
- A run's `RULES.toml` is read once while the file's stamp holds, instead of
  once per path per call. (Sprawling/city/src/policy/cache.rs:6)
- An export carries the city's git history as a pack, and a restore rebuilds
  the repository from it. A v0.0.6 bundle, which copied `.git` whole, restores
  as history too; a bundle whose `.git` borrows objects through `alternates` or
  a `commondir` is refused. The manifest counts the history's packs and refs,
  and restore checks them before it writes anything, so a restore is still all
  or nothing. Every bundle write is staged, synced and renamed. (crates/memory/src/bundle/history.rs:6)
- Restoring a discarded file refuses a link on its path, a file the person
  made after the discard, and a reserved address. (crates/memory/src/checkpoint/fence.rs:217)
- A fence is pinned by a reference named for its own commit, so `git gc` can
  no longer prune a commit a discard's restoration points into. (crates/memory/src/checkpoint/fence.rs:30)

### Providers fail the way they failed

- 408, 429 and every 5xx are asked again; other refusals are final. The
  recovery sentence is derived from the same classification. (Sprawling/gateway/src/endpoint/failure.rs:153)
- A retriable failure waits before the next try: 500 ms, doubled for each
  failure in a row, capped at 60 s, and reset by the first answered turn. A
  halt reaches a run while it waits. (Sprawling/runtime/src/watchdog.rs:165)
- A provider that names its wait (`retry-after`) is not asked sooner, and each
  run backs off on its own jittered schedule, so runs cut by one outage do not
  all ask again in step. (Sprawling/gateway/src/endpoint/failure.rs:200)
- An error has three retry answers: yes, no, and unknown — the request left
  and its answer was lost, so the provider may have run and billed it. A cut
  stream and a silence timeout are unknown. (Sprawling/gateway/src/endpoint/failure.rs:162)
- An error frame in the middle of an Anthropic stream, an OpenAI error chunk
  and a Responses error event are the failure they report, where they used to
  be dropped and read as a cut. (Sprawling/gateway/src/anthropic/stream.rs:178)
- An MCP answer lost after the call left is marked as an effect nobody saw;
  a call that never left stays retriable. (crates/protocol/src/mcp/broker.rs:353)
- A refusal that names the context window is `Overflow`, not retriable, with
  `/new --carry` or a wider model as the way out. (Sprawling/gateway/src/endpoint/failure.rs:61)
- A failure reaches the page with its kind, so a Chinese page words it in
  Chinese instead of showing the city's English sentence. (RefRain/src/core/provider_failure.ts:7)
- A city with no model chosen answers `E_MODEL_UNCHOSEN`, whose one recovery
  is the settings page. (Sprawling/kernel/src/error/code.rs:168)
- A local model streams through the same endpoint as any other, where it used
  to answer in one burst at the end; a stream request answered with a whole
  JSON body is read as that body. (Sprawling/gateway/src/endpoint/adapter.rs:20)
- One HTTP client per endpoint, where every call built its own. (Sprawling/gateway/src/endpoint/transport.rs:28)
- An MCP server's SSE stream is bounded by its opening instead of ended by it,
  so it no longer drops 15 s after connecting. (crates/protocol/src/mcp/sse.rs:18)
- A subscription token stays a bearer token when the settings are saved again. (Sprawling/app/src/assembly/credentials/subscription.rs:51)
- `input_tokens` means the whole prompt in every compatible format, and a
  cached token is no longer billed at the input price as well as the cache
  price. (Sprawling/kernel/src/model/usage.rs:28)
- A price row with no figure leaves a call unbilled instead of billing it 0,
  and the cost answer carries how many calls no provider priced, so a city on a
  subscription or a local model reads as unpriced rather than idle. (crates/memory/src/attribution/report.rs:68)
- The Codex login row redirects to `127.0.0.1`, following upstream. (Sprawling/gateway/src/oauth_profiles.rs:106)

### What a run's conversation carries

- Cancel and Steer reach a run that a lane is driving, and a steer inside a
  tool wave is recorded. (Sprawling/app/src/assembly/driving/flight.rs:306)
- A steer that arrives after a request was assembled waits for the next tool
  results instead of rewriting the message already sent, and a branch rebuilds
  it at the same place. (Sprawling/runtime/src/conversation.rs:56)
- The person's words reach the request once. (Sprawling/runtime/src/conversation.rs:15)
- A cut tool result names its rest file by its address in the room, which the
  `read` tool accepts. (Sprawling/runtime/src/sieve.rs:25)
- A branch of a branch opens with the grandmother's conversation, and a
  carried session names the previous run's transcript. (Sprawling/app/src/assembly/freezing.rs:186)
- A frozen handoff is the room's own `Handoff.md`, pinned; the docs now say
  that `/new` without `--carry` discards the only copy of it. (Sprawling/city/src/spine_files.rs:10)
- `status` reports the token count of the call that asked. (Sprawling/runtime/src/turn/wave.rs:133)
- A turn's exchange is compacted only after the whole tool wave has landed,
  once per turn, and `compaction::plan` alone decides whether it fits. (Sprawling/runtime/src/compaction.rs:205)
- A failed stream is asked once more through the blocking door when it failed
  as a wire mismatch; each recovery step answers recovered, failed or skipped,
  and a skip hands the same error on. (Sprawling/runtime/src/turn/recovery.rs:33)
- A model's note, `.sprawling/models/<endpoint>/<model>.md`, ends the system
  prompt sent to that model. (Sprawling/app/src/assembly/freezing/model_note.rs:41)
- A room is named by rule from the task's first four ASCII words, never by a
  model, so the first provider call of a dispatch is the run itself. (Sprawling/app/src/assembly/dispatching/session.rs:68)

### Tools, fences and the prompt cache

- A read the model hands over while it is still generating starts during the
  generation. A Lean model (`adversary/design/Speculating.lean`) proves this
  leaves the ledger as serial execution writes it. (Sprawling/runtime/src/turn/speculation.rs:20)
- The leading reads of a tool wave run at once, and the ledger holds the same
  lines a serial wave writes. (Sprawling/runtime/src/turn/wave.rs:39)
- A fence is skipped for an empty or read-only wave, stages the paths the wave
  wrote rather than the whole scope, and lists in its payload only the paths
  it changed. A failed call widens the next fence to the write domain, and a
  building's first fence is written at adoption as one pack. (Sprawling/runtime/src/run/fence.rs:6)
- Cache breakpoints have one author: the three segment edges and the tail
  message. The Anthropic request now marks the tail message, and
  `prompt_assembled` records the breakpoints a request really carried. (Sprawling/runtime/src/prefix/breakpoint.rs:24)
- Each assembled request writes `prompt_shape_compared`: the tool table's and
  the conversation's shape, the region that changed since the request before
  it, and the most bytes the request can be billed as input. The four segment
  hashes stay on `prompt_assembled`. (Sprawling/kernel/src/event/record/turn.rs:197)
- `prompt_assembled` is written once per run and again only when the payload
  differs. (Sprawling/runtime/src/turn.rs:98)
- Keep-warm is a setting, off by default: `[cache] keep_warm` in a layer's
  `CONFIG.toml`. When on, a prefix a real request used is renewed once, just
  before the provider's five-minute cache would expire, by resending its last
  request with one output token; each renewal's usage or refusal is a
  `cache_renewed` line. (Sprawling/city/src/config_layers.rs:242)
- A run cannot rewrite the rules that judge it: the `rules` and `city` tools
  keep `Effect::Govern`, which is refused on every call. (Sprawling/city/src/city_tool.rs:18)
- Every dispatch books the documents it stands under. The city's
  `CONFIG.toml`, and the building's `CONFIG.toml` and `RULES.toml` when the
  building exists, are hashed, and one that differs from what was last booked
  gets a `rules_changed` line with the before and after digests before the run
  starts. (Sprawling/app/src/assembly/dispatching/agreeing.rs:184)
- A screenshot can cover a rectangle, an element, or several elements, and
  one function reads an element's box for both `measure` and the survey. A
  capture larger than the cap is taken once more at a lower pixel density
  instead of being refused. A quality outside 0–100 is refused by the browser
  and the desktop tools alike, where the browser clamped it and the desktop
  replaced it with 85. (Sprawling/browser/src/shot.rs:181)
- A limit that refuses writes its own refusal in four parts, and no looser
  limit can be built outside the kernel. (Sprawling/kernel/src/policy_limit.rs:7)
- An MCP answer whose text passes 16 KiB reaches the model the way a long
  command output does: stored whole, with a substitute in the window. A
  document converter joins a building as one more stdio MCP server, and
  `docs/operating.md` shows the entry. (Sprawling/runtime/src/pipeline/connector.rs:31)

### Plans, claims and the people in a building

- A resident writes `Roadmap.md` and the other spine documents through the
  city. `PutSpine` carries the text the sender started from, a stale base is
  refused with `E_VERSION_CONFLICT`, and the write lands as
  `SpineDocumentWritten` before anything else. (crates/channels/src/command/kind.rs:341)
- A plan is measured in two figures: the count of leaves, which says how many
  pieces the plan turned out to have, and the weighted share, which says how
  much of the whole those pieces stand for. Shares are counted in integer
  billionths, so no float reaches a plan. (Sprawling/kernel/src/share.rs:35)
- `plan` asks whether a node must be expanded, and a split reports what is
  left. (Sprawling/collab/src/claim_tool/tool.rs:75)
- A run that ends holding a plan row turns it Blocked instead of leaving it In
  progress. (Sprawling/app/src/assembly/plans/held.rs:97)
- A claim on a plan node is decided by the accounting thread when the run
  asks, first asker winning, and `roadmap_claimed` is written then. Every way a
  run comes home closes the claims it holds, node by node as each closing line
  reaches the ledger; a split closes its parent. (Sprawling/collab/src/claim_tool.rs:56)
- A workshop hands down only the nodes that are ready, keeps its graph per
  room, and hands down the next ready set when a node comes back. A knock at an
  occupied room waits for it, a handback wakes the resident who asked, and one
  conversation stops at 64 woken runs across its branches. A pursuit moves on
  when its runs land, without holding the desk while they drive. (Sprawling/collab/src/workshop.rs:199)
- A standing goal on a building with no plan is refused with
  `E_PLAN_MISSING` and a button that puts a request for a plan in the
  composer; a plan that cannot be read keeps its own error. (Sprawling/app/src/assembly/plans.rs:161)
- A verification run checks each citation against the version pinned for
  review: a quote of an earlier draft does not hold even when its words
  match. `citysim` compares a red team's conclusions with and without that run. (Sprawling/collab/src/citation.rs:61)
- After a restart, a building the person cleared no longer pursues again, a
  rejected pull request is not offered for review again, and a taken signal
  leaves the inbox. Each came from a fold that skipped a line it could not
  read; those folds now refuse it. (Sprawling/app/src/views/holding.rs:52)

### The city answers without waiting on its writer

- The views are folded on their own thread, and readers read a published
  snapshot of them without a lock; a query that reads disk, git or the network
  does it after the snapshot is let go. (Sprawling/app/src/serving/folding.rs:6)
- The accounting thread sleeps on one queue and wakes for what it serves.
  A Lean model (`adversary/design/Attending.lean`) proves a waiting message
  is served by the next wake. (Sprawling/app/src/assembly/driving/flight.rs:46)
- Each committed record is spelled as an event frame once, before the
  broadcast. A seq gap is owed to a socket as `Lagged`. (crates/channels/src/server/committed.rs:8)
- The city view carries the active runs and the 32 newest frozen ones; an
  older run still answers its own view and its cost from the ledger. An
  8,000-run city view falls from 1,234,534 bytes to under 16 KiB. (crates/memory/src/hot.rs:105)
- A question travels with an `ask_id` and its answer comes back under it,
  dated by the first seq the answer does not reflect. (crates/channels/src/wire/ask.rs:29)
- A reconnect fetches what it missed from the last seq the page folded, and a
  welcome from another ledger (a new epoch) makes the page rebuild. (RefRain/src/core/socket.ts:165)
- An MCP server an earlier run started is reached again rather than restarted
  for every dispatch; a stdio server that has exited is started again. (Sprawling/app/src/assembly/workbench/servers.rs:6)
- A room under review keeps one worktree across its runs, checked out to its
  scope only. (crates/memory/src/worktree/trees/kept.rs:6)
- The view thread and the socket's workers stand one step above normal
  priority, and every command `exec` dispatches starts one step below: the
  below-normal class on Windows, `nice` on Unix, and `ionice` as well on
  Linux. `[core] priority = "normal"` in `~/.sprawling/config.toml` keeps the
  core at normal, and the doctor and the machine page say where the core
  stands. (Sprawling/runtime/src/tools/exec/yielding.rs:26)
- A plan's next row waits while another run drives and less than a tenth of
  physical memory is available. (Sprawling/app/src/monitor/memory.rs:15)
- A dispatch on a volume close to full is refused before anything is written,
  and the refusal says how many bytes to free. (Sprawling/app/src/assembly/commanding/shedding.rs:20)

### The terminal

- One command table and a pure parser stand in front of every verb: `--help`
  no longer runs `up` or `install`, an unknown flag is refused, and a
  misspelled verb is answered with the nearest name. (Sprawling/app/src/main/grammar.rs:62)
- Exit codes are one table: 0 done, 1 refused, 2 a command line (or a `call`
  frame) that cannot be read, 3 quiet before the awaited answer or event, 4
  nothing at the address answered as a city. A refusal is a failure line, a
  recovery line and the nearest names to a person, and one JSON line to a
  program (`--json`). (Sprawling/app/src/main/exit.rs:21)
- `call` ends on its answer instead of waiting out the quiet window, and
  `call --until <kind>` ends on the event it names. (Sprawling/app/src/wire_client.rs:24)
- `doctor` writes its heading at once and asks every item in parallel. (Sprawling/app/src/doctor.rs:242)
- `sprawling dispatch` mints its own key, runs on the model `-m` names, waits
  for its own run, and exits 3 when silence ends the wait early. A run naming
  no model continues on its room's frozen one. (Sprawling/app/src/main/dispatch.rs:25)
- The console gives each typed line its own key and offers only the verbs the
  wire carries. `Query::Release` is renamed `Query::NewestRelease`. (Sprawling/app/src/console/language.rs:11)
- `sprawling view` prints ledger lines filtered by kind, address and text,
  and runs with their parents. (Sprawling/app/src/main/view.rs:12)
- A person viewing a whole city gets a raw-terminal face: it opens on the run
  waiting for the person, reads its first screen from the ledger's tail,
  follows the ledger while open, and unfolds a run into rounds and calls. (Sprawling/app/src/main/view.rs:253)
- `sprawling check <city>` reads every city TOML file and places each refusal
  at its line and column. (Sprawling/city/src/check.rs:63)
- `sprawling top` watches a city's counters over the wire, one screen when the
  output is a terminal and one JSON line per sample otherwise. (Sprawling/app/src/monitor/top.rs:6)
- `sprawling up --supervise` serves in a child and resumes it after a crash,
  until three crashes in a minute. (Sprawling/app/src/supervising.rs:23)
- A serve that failed says so in the room's handoff, with its cause,
  instead of recording that the person closed the city.
  (Sprawling/app/src/assembly/lifetime.rs:72)

### The screens

- A reading thread stays where the reader is; it follows the foot only when
  the reader is already there. A room opens at its newest words. (RefRain/src/views/talk.svelte:202)
- A streaming reply lays out each block as it closes, instead of jumping into
  shape at the end. (RefRain/src/core/prose.ts:158)
- A notice's way out acts on the composer's room; a refused line goes back
  into the composer. (RefRain/src/views/notice_recovery.ts:82)
- Without a main model, the welcome leads with the provider. A dispatch to a
  building is followed to the room its run started in. (RefRain/src/views/welcome.solid.tsx:38)
- The address bar decodes a room named in any script; a fork shows where it
  went and whom it came from. (RefRain/src/core/route.ts:143)
- A question the city could not answer is drawn as unavailable, with a way to
  ask again, instead of loading for ever. (RefRain/src/core/answered.ts:22)
- A hidden tab keeps draining its queue; a wire mismatch offers a reload
  rather than a reconnect; the tab icon tells its states apart by shape; words
  typed while the link is down wait for it. (RefRain/src/core/socket.ts:82)
- Browser notifications for approvals, behind a switch that starts off. (RefRain/src/core/prefs.ts:118)
- Code is coloured by its grammar from a lazily loaded chunk; a patch shows
  both line numbers; an opened tool call draws its arguments; an approval card
  draws what it asks about. (RefRain/src/views/parts/code.ts:28)
- A path inside the city opens in VS Code or VS Code Insiders. (RefRain/src/core/editor.ts:34)
- The city page draws its runs as a lineage tree with a time bar each, waiting
  runs first. (RefRain/src/views/runs/lineage.ts:42)
- The run page opens on a time lens — the model speaking, tools running, the
  person being waited on — under a summary line, and names who dispatched the
  run. (RefRain/src/views/run/lanes.ts:26)
- A monitor follows a run's code and terminal, with comment, revert and
  open-in-editor on every hunk; a running command's output reaches the page
  while it runs. (RefRain/src/views/monitor/ansi.ts:30)
- A results-only mode for a room and for the city. (RefRain/src/core/results.ts:25)
- A performance panel at `#/monitor`; the city samples only while somebody
  watches. (Sprawling/app/src/monitor.rs:6)
- A discarded file comes back from the recycle bin. (crates/memory/src/checkpoint/fence.rs:217)
- A building can be removed from its page: its directory moves under
  `.sprawling/removed/` with every file kept, and a busy building says why it
  cannot be. (Sprawling/city/src/building/removal.rs:59)
- Slash verbs: `/stop` cancels, `/halt` and `/release` pair, `/clear` starts
  a new session, `/diff` opens the run; a mistyped scope halts nothing. (RefRain/src/core/slash.ts:76)
- The model pill names the model the session answers with; choosing another
  opens a new session. (RefRain/src/views/palette.svelte:96)
- Grey text a person reads takes the faint ink or darker; the disabled ink
  appears only on a disabled control. (xtask/src/color.rs:37)
- The cost page tells an unpriced city from an idle one. (crates/memory/src/attribution/report.rs:68)
- A timeout's heading names the question the page asked. (RefRain/src/views/parts/combobox_view.tsx:48)
<!-- lexicon-ok: a released entry names the shell of its own version -->
- A narrow screen keeps the risk readings, the palette and the rail in bounds. (RefRain/src/views/palette.svelte:96)
- The Mayor is 市长 on a Chinese screen; an empty list says where its contents
  come from; an idle building can still be halted. (RefRain/src/lang.json:287)
- The tuning defaults a page shows are answered with the layer that stated
  them, and the endpoint form leaves its tuning to the city instead of
  spelling figures of its own. (crates/channels/src/answer/config.rs:85)

### Skills

- `skills/` carries seven skills — `sdd`, `tutor`, `translation`, `why`,
  `how`, `blast-radius` and `authority-review` — as a shelf in the layout
  other agent harnesses read, mounted read-only through `[skills] shelves`
  and shipped in the release archive. (xtask/src/package/contents.rs:74)
- `sdd`, `tutor` and `translation` carry MPL-2.0. The other four are modified
  adaptations of MIT-licensed skills from `cursor/plugins` and keep that
  licence; `skills/LICENSES.md` travels with them. (skills/LICENSES.md:1)
- A skill may be a directory, and `read` opens its files by `<name>/<path>`.
  A read that misses lists the nearest existing entries and points at
  `search`. (Sprawling/runtime/src/tools/read/miss.rs:6)
- `read` opens `cas:` and `file:` locators, judged at the building the bytes
  were stored for. (Sprawling/runtime/src/tools/read/locator.rs:6)

### What the machines check

- Gates run in parallel and report in roster order; an unknown gate name is
  refused. (xtask/src/gates.rs:159)
- The `features` and `slices` gates and the history half of `guard` are
  gone; `apisync` left the roster, and the public surfaces of `kernel` and
  `channels` are checked nightly. The file budget counts production lines. (.github/workflows/ci.yml:195)
- A commit that changes gate machinery together with the source it judges
  carries the trailer `Verdict: user-approved`, spelled exactly so. No gate
  reads history any more; `cargo xtask commits <base>..<tip>` judges every
  subject and trailer in a range, and CI runs it on the change-set.
  (xtask/src/commits.rs:16)
- Every CI job calls a recipe of `just check`, and `just check` builds the
  Lean design models. (justfile:29)
- The handshake hash covers the event kind names, so a renamed kind is
  refused at the handshake. (crates/channels/src/wire.rs:73)
- `lexicon` reads `lang.json`. (xtask/src/lexicon.rs:6)
- The render gate measures crushed text and clipped popovers. (xtask/src/render/room.rs:9)
- The colour gate admits the disabled ink only behind a disabled variant. (xtask/src/color.rs:37)
- The secret gate reports a labelled hex key and no longer reads a whole
  PascalCase identifier as one. (Sprawling/kernel/src/secret/hex_run.rs:11)
- The release walker does not enter nested worktrees. (xtask/src/walk.rs:14)
- Every text file is LF in the index. (.gitattributes:1)
- `SPRAWLING_E2E_REQUIRED=1` turns an absent end-to-end variable red. Both
  test suites judge addresses against one table. `SECURITY.md` names the one
  channel for reporting a vulnerability. (Sprawling/app/tests/e2e.rs:18)
- Every SPEC names section 12 Decisions. (Sprawling/accounting/accounting-SPEC.md:372)
- `just check-all` runs every phase to the end, and `just check-branch`
  judges one branch. (justfile:37)
- `xtask` refuses to judge a checkout other than the one it was built from. (xtask/src/root.rs:6)
- `just mem` reads private, peak private and working set of a named process or
  of an empty city it serves itself; every bench reading carries its floor. (xtask/src/mem.rs:6)
- The embedded client is the bundle the workspace built, wherever
  `CARGO_TARGET_DIR` points. (Sprawling/app/build.rs:9)

### Removed

- The Zig leaf and `crates/mem`: nothing called it, and safe Rust scanned as
  fast.
- The `eval` crate; the handoff probe moved under the assembly, the
  instruments into `citysim`.
- `Command::Takeover` and `Command::Rollback`, which nothing carried out, and
  their two event words.
- `gateway::Native`.
- `kernel::highlight`, which nothing called.
- Naming a room with a model.
- `SummaryProducer`: nothing produces a summary. (Sprawling/runtime/runtime-SPEC.md:1014)

### Built, and not reachable yet

- `city::install_skill` installs a skill package whole, after a static
  precheck that walks directory handles, refuses links and reparse points,
  and bounds a package at 32 MiB. No command, tool or page calls it. (Sprawling/city/src/lib.rs:65)
- Going back opens a new tree at an earlier point and restores one file from
  it, recorded as `went_back` and `file_restored`. No command reaches it. (crates/memory/src/worktree/back.rs:6)

### A release says where it was built

- Every archive a release attaches carries a build-provenance attestation,
  signed through Sigstore by the workflow run that built it, before the
  archive is attached; a failed attestation stops the release. `gh
  attestation verify <archive> --repo 2youg1/sprawling` checks one, and
  `docs/getting-started.md` shows how. (.github/workflows/release.yml:231)
- The installers still check only the archive's sha256, which shows that the
  download arrived whole and not who built it: `install.sh` and
  `install.ps1` verify no signature and no attestation. (install.sh:152)

### The first pass by hand

The release build was driven through its own page the way a person uses it,
with a real provider attached, and what failed there was fixed before the tag.

- A city that had committed once could not be served again. The views are
  copied through their binary snapshot encoding at every start, and a run id
  read back as text where sixteen bytes had been written, so `serve` stopped
  with `E_CAS_CORRUPT`. A run id now reads its bytes back from a binary
  format and keeps its one spelling in text. (Sprawling/kernel/src/event/identity.rs:61)
- Listing a provider's models filed the key and cleared its box, and the
  attach that followed registered the endpoint without it, so every call
  answered 401. The attach now carries the reference the form filed. (RefRain/src/views/setup/providers/form.svelte:194)
- The Mayor room is a chat page. A new chat mode, first in the list, sends
  what the person typed as they typed it; the model, workspace, effort and
  mode menus say in one line what each choice does; the strip under the box
  opens to show what the prompt carries; a refused or stopped dispatch is
  answered in the conversation with the way forward; a dropped file is
  inserted as a path the city can read.
- In the composer, Tab completes a command (`/ne` becomes `/new`), the arrow
  keys move through several matches and Enter takes one; a line that spells
  a known command runs it, and a message that starts with a path is sent as a
  message.
- Every other page stands in one desktop frame: the title and the page's
  controls on one line, the content using the window's width. The ledger
  reads as sentences with the raw fields behind a fold, and each run state on
  the board has its own mark. A run the page learns of after a reload is
  titled by its task or goal.
- Requests are shaped the way each provider's own documentation says: where
  effort is written, which field caps the output, how reasoning is handed
  back, an OpenCode session header, and a `User-Agent`. The reachability
  check no longer reports a good key as refused.
- `read` takes an absolute path that lies inside the city, and a directory
  is answered with its entries.
- The dependency page checks this computer as soon as it opens, shows the
  version installed, the version the repository pins and the newest upstream
  side by side, installs every missing tool of a tier with one press, and
  gathers the cargo tools the repository calls into one pack.
- A hung test is terminated by the runner instead of outliving it.

### Known and unfixed

- The `plan` tool cannot create the first row of an empty Roadmap, so the
  Mayor cannot plan in a new city; chat mode is unaffected.
- A skill on a shelf mounted from outside the city is listed but never
  reaches a run; a skill copied into the city's library does.
- An install runs on the city's writer thread and can hold it for as long
  as a `cargo install` takes.
- The install recipes on the dependency page are English on the Chinese page.

- The page draws nothing for `log_truncated`. (RefRain/src/core/belief/fold.ts:101)
- A dispatched command has no memory cap: the one safe interface on Windows
  is refused to an ordinary account. (Sprawling/runtime/src/tools/exec/yielding.rs:26)
- The memory wait holds only a plan's next row; other entrances start a run
  without it. (Sprawling/app/src/monitor/memory.rs:15)
- A kept worktree of a closed room is never reclaimed. (crates/memory/src/worktree/trees/kept.rs:6)
- On Windows and macOS the monitor reads 0 for the process's own I/O bytes.
  (Sprawling/app/src/monitor/counters/own_process.rs:53)

---

## v0.0.6-Pre-alpha-260922

Reconstructed from the record the tag carried under *Unreleased*, checked
against the code at the tag, and from the commits that landed after that
record was last written. WIRE_V 34.

### A binary knows which release it is, and will say so when asked

`sprawling status` printed `0.0.5`, npm carried the same release as
`0.0.5-pre.260912`, and semver ranks the first above the second — so the
naive comparison a person or a script would write reported the newest
published release as the older one. Neither spelling could be compared
with the other because nothing decoded both.

- `kernel::Release` is the one authority for how a release is spelled and how
  two of them order. `xtask channel` converts through it to publish and a
  running binary converts through it to read the registry back. `Ord` is
  derived over version then date, the order npm itself would put the same two
  strings in.
- The release workflow passes its tag to the build. A binary built any other
  way reports itself as built from source, and `status` says which of the two
  it is.
- `sprawling version` answers, as do `--version` and `-V`; all three used to
  land in `unknown subcommand`. The version line carries the day the release
  was cut.

### Checking for a newer release is manual, and updating is not offered

`sprawling status --check` is the only command in this binary that reaches the
internet, and `Query::Release` is the only query that does. Both run because
somebody asked: no timer, no probe on connect, no check folded into another
command.

- The source is npm's `latest` dist-tag, not GitHub: every release here is a
  pre-release, and `GET /releases/latest` excludes those.
- Three answers: where a release stands, that this binary is not a release,
  or that the registry could not be read, with the stage `kernel::reach`
  names so a person behind a proxy is told where the call stopped. The exit
  code reports whether the question was answered, never what the answer was.
- Nothing updates anything. The terminal and the **machine** page print the
  command and stop.

### An error with nothing to do about it can no longer be written

`AxError::failure` returns a draft, and only `with_recovery` turns a draft into
an error.

- 172 errors carried an empty recovery line. Each now names a key to press, a
  file to edit, or a command to run; six whose subject could not carry a
  recovery had the subject corrected as well.

### A new variant is a compile error at every reader

- 44 `#[non_exhaustive]` attributes are gone, and with them 45 wildcard arms
  the compiler had already proved unreachable.
- Four clippy lints join the deny list, and the 37 discarded `Result`s and the
  boolean parameters they turned up are gone with them.
- The approval, governance and signal payloads are serde structs read and
  written through `Payload::of` and `Payload::read`, and a verdict this build
  cannot read is a read failure instead of a default.

### Where a city keeps things, and a document reaches disk whole

- The directories and the files every layer shares — `ledger`, `cas`,
  `library`, `CONFIG.toml`, `FILTERS.toml`, `JOB.md`, `Handoff.md`,
  `URBANITE.md` among them — are read off `kernel::layout`. The document
  names only the city reads, such as `RULES.toml`, `Memo.md` and
  `SCHEDULE.toml`, stay in `city`.
- A document is written through one door that renames it into place, one
  writer at a time, so a power loss mid-write leaves the old file.
- `config_layers::Ladder` makes the configuration layers a value, and a
  directory the city cannot read says so instead of reading as empty.
- The on-disk `views/`, `memory::projection` and the `redb` dependency are
  gone: a city's views live in the process and rebuild from the Ledger.

### How an endpoint is connected is decided once, at attach

- `ConnectionKind` is resolved after the pasted URL is normalised, written
  into `endpoint_attached`, and read back by `Query::Config`; the responses
  format a person pasted is no longer dropped.
- One output ceiling ladder answers for every model: the person, the
  provider's model list, a preset row citing its source, then the city's
  default, and the decision says which rung answered.
- A provider failure that completed no exchange is asked again, where the
  default retry setting used to mean no retry at all.
- A device-code login finishes a subscription sign-in, and xAI and Kimi
  attach through the same command steps as the other two families.
- Provider intelligence is followed from four vendors' own harnesses; which
  repository, path and commit was read stays in
  [`docs/third-party.md`](third-party.md) section 1.

### Defects a person would have met on the default path

- A thinking block's signature survives the Anthropic stream, so the next
  turn is not refused.
- A tool call cut in half is refused instead of sent with no arguments.
- An MCP server can no longer hand the city a message larger than 8 MiB.
- The built-in price table reports its own failure, and an OAuth callback is
  split with its `state` checked.
- A bundle export compares its file count field by field against the source.
- A question the city never answers says so after fifteen seconds, and the
  run table forgets runs the city stopped listing.
- `/transcribe` and `/enroll` ask for the pairing token: an exposed city used
  to let anyone who reached the port write into a vault route and spend money
  transcribing.

### The screens

- A conversation has a second column: the artefact the last tool produced.
  Tool calls fold to one sentence.
- Each part states the WAI-ARIA pattern it implements, its key table, and
  where focus returns.
- Navigation is Ctrl/Cmd and a digit, and the registry screen has a route.
- Six numbers the city already counted reach the city page, four empty
  screens say what to do next, a field says it is wrong while it is typed,
  and an endpoint says when it is local.
- 26 `outline-none` are gone, so the focus ring is visible again; 33 `title`
  attributes become a hint a keyboard and a touch screen both reach.

### A door decides, and a question is a person's

A Gate answers `Allow` or `Deny`, and one door, `attach`, answers `Ask`: what
it would grant is the reading right over every login the person's own browser
holds, so no rule of the city can answer it. The approval queue holds what
only a person can answer — that question, and a design question a resident
asked. `Autonomy` has two values, `Owner` and `Delegate`.

### What another harness on the same computer already knows

- Codex's `[model_providers.*]` and pi's `providers` are read once into rows
  the city can attach: name, address, wire and the models listed.
- One direction, and no credential: nothing is written back, and a row says
  where the other harness keeps its key, never what the key is.
- An entry the city cannot attach is reported by name with the reason.

### The adversary asks what a saved setting reads back as

The out-of-tree property checker drives arbitrary sequences of
`configure_building` and holds three relations after each: the answer states
the last figure written, the building's `CONFIG.toml` states that figure, and
the layer above states none of them. 21 checks; a run of the new one takes
26 s on a four-core Windows machine with a debug binary.

### The adversary asks what a person settled, and says which seed it used

After any sequence of `PutPreferences`, the file on disk, the answer
`Query::Preferences` gives and the city's own configuration agree, and the
city states none of it. The served city points at a throwaway home
directory. `SPRAWLING_SEED` is read as stated, unstated or unreadable, and an
unreadable one ends the run with its own exit code; every run prints the seed
it used.

### What the machines check

- `cargo xtask docnum` recounts every number `ARCHITECTURE.md` and `LLM.md`
  quote.
- A budget row carries a unit; `dependency_count`, how many packages
  `Cargo.lock` resolves, is the first row not counted in bytes.
- `specalign` reconciles every kernel enum variant by variant.
- Three kani harnesses, three proofs.
- Six fuzz targets, three of them on the surfaces a stranger reaches: an
  inbound wire frame, a configuration file, an MCP answer.
- `just check-desktop` compiles, lints, tests and licence-checks the desktop
  connector.
- `just prereqs` is the one list of what a development machine needs. Two
  builds of one tree are compared nightly.
- The release binary is built at `opt-level = "z"`: 6,927,360 B against
  11,150,336 B at level 3.

### Carried, and not selected yet

- A third vault backend, one encrypted file opened by a passphrase
  (ChaCha20-Poly1305 per entry, the key derived by Argon2id). No probe
  selects it.

---

## v0.0.5-Pre-alpha-260912

The shape of the work was: make the first ten minutes work, and make the
screen a person judges this product by say what it means.

### One press connects an outside application

The MCP page drew Composio as three identifiers a person had to fetch
from somebody else's console — a key, a server id, a user id — and the
connect button said the city had no such command. It has one now, and
nobody types an id: the city connects under its own name, the directory
comes from the broker instead of from a hand-written list that went
stale weekly, and the consent tab opens inside the click so a browser
cannot mistake it for a popup.

- `Query::Toolkits` reads the shelf and where each application stands;
  `Command::ConnectToolkit` opens the consent session. Four standings,
  each a different next action, and every one of them the broker's
  reading rather than something this city remembered.
- Nothing polls. The page re-reads when it opens, when the button is
  pressed, and when the person comes back to the window from the consent
  page — returning is the event.
- What reaches the Ledger is the request, never the standing and never
  the consent url: a standing is a fact about now, and a consent url is a
  capability nobody should hold by replaying a log.
- `protocol::mcp` still connects to any tool server and still has never
  heard of this one. Exactly one module knows which broker holds an
  application's OAuth, and it brokers OAuth and does nothing else.

### A tool call says what it was asked for, and a turn says when

A row in the thread showed which tool ran and what came back, and
nothing about what went in — so "the tool failed" and "the tool was
asked for the wrong path" read identically. `Call` now carries its
arguments, bounded by the same rule and cut at the same limit as its
result, and `Turn` carries the moment the Ledger wrote the event that
opened it, read from that record rather than from a second clock.

### Linux is built, and kani runs

`install.sh` had recognised `x86_64-unknown-linux-musl` for a while and
nothing ever produced one. The release matrix has a third row, and the
question that had been blocking it — where a Linux install keeps an API
key, when a static musl binary and a D-Bus secret service cannot both be
true — is answered by the kernel keyring reached through keyutils: a
syscall, needing no bus, no dynamic library and no desktop session. What
it costs is what `Persistence::ThisBoot` already said it costs, and the
key that does not survive a reboot now says so where a person reads it.
kani verification runs on a Linux runner rather than nowhere.

### A model that was never asked to answer

Every model the built-in catalogue did not know was registered with an
output ceiling of zero, and zero was sent on the wire. A provider answers
`max_tokens: 0` with no content at all, the run then froze as `done`, and
the thread showed a run that thought for three and a half minutes and
said nothing. Two independent paths produced that false history, so both
are closed.

- `kernel::Ceiling` wraps a non-zero count, and a model's ceiling is
  `Option<Ceiling>` from the catalogue row to the wire: absent is absent,
  and zero cannot be spelled. The OpenAI wire omits the field and takes
  the provider's default; the Anthropic wire, which requires it, refuses
  with a recovery naming where to register the number.
- A reply with nothing in it, or one the provider cut off at the ceiling,
  freezes as `limit` rather than `done`. `Completion::Done` has to cite a
  `model_returned` as its evidence, and an empty one is not evidence.
- Usage is asked for on OpenAI-shaped streams, which never reported it
  before, so every streamed call billed something and accounted nothing.

### The machine's own proxy, and never for itself

reqwest was built with default features off, which dropped the system
proxy along with them: on Windows and macOS this was the one tool on the
machine that could not see the proxy its owner had configured, and the
symptom was a fifteen-second timeout naming nothing. SOCKS comes with it
and costs no package. Found by running the suite afterwards: with a
system proxy compiled in, a machine whose owner runs one sent loopback
through it, and a local model server answered 502 through somebody else's
gateway — so every client that can reach this machine refuses to proxy
it. `kernel::reach` says where a call stops, stage by stage, so a refusal
can name the stage instead of quoting an error chain.

### The screens

One implementation per control instead of a class string per view. The
composer opens in the middle of an empty room and rides down to the bar
on the first send. A `/` in the box opens the same command table the
palette reads. Keys are data: an action table, platform rendering,
rebinding and conflict detection. The provider form can hold a second
key — the reference now carries the name it was minted from, which is
what let the first provider's key reach the second. A model table can
state the ceilings the wire could not carry before. A browser is a
family rather than a brand, so a machine with Zen or Brave on it is
ready. Both install scripts show version, platform, percent and the
checksum result. Paths a page prints can be opened where a person keeps
their files.

Geist Sans and Geist Mono ship with the client, which reverses a recorded
decision: a type stack that begins with whatever the machine happens to
have is a different product on every machine.

### Numbers

- The client the browser downloads: 282.1 KiB gzipped, half of it the two
  faces. The register was re-priced with that reason.
- A durable write costs one disk barrier, and a barrier costs the same
  for fifty records as for one: 585 microseconds per record at one per
  barrier against 13 at fifty on one windows-x86_64 NVMe machine, of
  which about 2.5 is the write. The ledger port grew a batch face and the
  relay hands over everything already waiting at once.
- npm's platform packages moved into the `@sprawling` scope; the root
  package keeps its bare name, because `bunx sprawling` is what the
  channel exists for.

---

## v0.0.4-Pre-alpha-260911

The shape of the work was: give the city a planner to talk to, replace the
client with one anybody can rewrite, and make a resident able to finish a piece
of work on its own — read a file in parts, search for a symbol, run the build,
hand over to its successor when the window runs out.

### The city has a city hall

- Every city is raised with one building already standing: `hall`, which holds
  no project of its own. The Mayor plans and writes Markdown; the clerk answers
  the approvals a person delegated, in the same three parts a Gate uses. The
  Mayor has no `exec`, no `delegate` and no `workshop`, because a planner that
  can run code stops reading the buildings' evidence and starts producing its
  own.
- `WriteDomain::Documents` lets a resident write the city's Markdown and
  nothing else; the reserved subtree and every `Roadmap.md` stay out of reach,
  so a planner cannot rewrite the plan it is being measured against.
- The `city` tool raises, adopts and lists buildings, so a plan can grow the
  city it describes.

### The client is TypeScript, and the WebAssembly one is gone

- `RefRain/` is Solid and Effect, built by bun, and the page it produces is
  embedded in the binary at build time. The first screen is a conversation with
  the Mayor rather than a dashboard.
- The city is drawn as a map; a building opens as a file tree; a run reads
  through four lenses — rounds, changes, evidence, cost — each answered by the
  city rather than folded in the browser.
- A building's git history is a page: commits, the files one commit changed,
  the patch itself, and the session that wrote it as a link into that room's
  conversation. Lines matching a credential shape report their line number
  rather than their bytes.
- Voice input where a transcription endpoint is registered: the recording goes
  to `POST /transcribe` and the text lands in the composer rather than being
  sent, because a machine that mishears must be correctable before it spends a
  run.
- The wasm client and its 112 files left the tree. One client, one build
  command, one bundle: 108.0 KiB.

### A resident can finish a piece of work

- `read` takes an offset and a limit, and a new `search` tool finds a symbol
  without a shell. Both are capped at 64 KiB cut on a line boundary, so a
  generated file cannot spend a window; the envelope says which line to resume
  from and that answer is the only one.
- `exec` inherits exactly the environment variables a building declares, so a
  resident can run this repository's own toolchain. A command that outlives a
  ten-second window returns a handle and keeps running; `halt` terminates what
  it started, including delegated runs.
- `runtime::sieve` compresses a tool result without a model: the same seed and
  the same filter table replay a byte-identical window, and every compressed
  result carries the way back to the original.
- A frozen run exports the messages the model actually saw beside its room, and
  a successor inherits the same depth and the same tools. Provenance records the
  predecessor, so a lineage reads back as a chain.
- Context is reported at 25% and 65% of the window, once each, off the token
  count the provider returns rather than an estimate of the bytes.
- The spending ceiling is deleted. Nothing here prices a piece of work before it
  runs; the brake is `halt`, and the cost page still reports what was spent.
- A provider that runs out either freezes the run or moves to a named
  endpoint — never a silent substitution, because that is the one decision a
  default must not make.

### Concurrency, and who owns the Ledger

- One thread owns the Ledger and the books; a pool of driving threads owns
  nothing but the drive in flight. A building working towards a goal takes its
  whole ready set at once, four runs at a time, each in a lane of its own. Runs
  are driven in parallel and accounted for in series.
- A wave fence no longer moves `HEAD`: checkpoints are written under
  `refs/sprawling/runs/`, so a city's own history does not grow a commit per
  tool wave.
- Every commit the city makes carries who ran it, under which model and effort,
  in which city; `sprawling whose <city> <oid>` reads it back from the Ledger
  rather than from git.

### Sight, and the desktop

- An image is a content block on the wire, translated into both dialects, with
  the bytes fetched from the content store at the last moment.
- The `browser` tool drives a real browser over BiDi: open, snapshot, act,
  screenshot, measure, console, viewport, close. A screenshot lands in the
  content store and comes back as evidence.
- `sprawling-desktop` is a separate MCP server for Windows: windows, snapshot,
  act, screenshot, record, clipboard — each refused on any platform without an
  implementation rather than faked. A building reaches the desktop only by
  saying so, and the allowlist lands where no resident can widen it.

### Doctor, platforms, and the first run

- `sprawling doctor` is the single authority on what this machine has. The first
  screen shows its answer, each item a state rather than a sentence, and a city
  that has never been probed says so instead of guessing.
- A static `x86_64-unknown-linux-musl` archive was built for the release matrix
  and is **not** in this release. Its first real build found the reason: the
  Linux credential store is D-Bus secret-service, and a static binary cannot
  link one. What that build needs settled is where a Linux install keeps a
  person's API key, which is not a decision a release workflow makes on its way
  past. Windows and macOS archives are what this tag carries, as before.
  Everything else the row needs is built and stays — `just package` takes a
  triple, the archive name carries it, and `install.sh` knows that name.
- A flake derives its toolchain from `rust-toolchain.toml` rather than
  restating it.
- Every CI job declares how long it may take, so "fifteen minutes" is a
  checkable promise rather than a wish.

### Numbers

- 1,415 tests across the workspace, 79 more in the desktop server, 29 in the
  client. A full run takes 83 s on a sixteen-core laptop with a warm cache.
- The wire is at version 21 with 24 queries and 24 commands; the client's types
  are generated from it and a gate refuses a tree where the two disagree.
- The binary is 9.47 MiB on Windows; the bill of materials lists 286 packages.

---

## v0.0.3-Pre-alpha-260903

The shape of the
work was: make the ledger fast enough
that the interface could be judged, give the city a plan it can walk on its own,
then open the client in a real browser and look at it.

### The city can now walk a plan without being spoken to

- `kernel::plan` — a plan is a tree of addressed nodes, and five malformed
  shapes are refused at the point of construction rather than reported later. A
  cycle is refused as a walk, not as a set, because the person fixing it needs
  to see which edge to cut.
- `kernel::share` — weight is conserved by construction. `Share` has no
  constructor, no arithmetic and no `Deserialize`; the only way to make one is
  `split`, which consumes its input. Conservation is not a rule that is checked,
  it is the only thing the type can express.
- `kernel::pursuit` — a standing goal. The stopping condition is exactly one
  thing: the ready set is empty **and** nothing is in flight. Money is
  deliberately not part of it.
- `kernel::blockage` — a red node propagates up the tree and forward along
  dependency edges, and comes out as one sentence naming the source rather than
  as seventeen red dots.
- The claim tool gained `split` and `block`, reaching six actions, and both new
  ones must carry a reason. The whole six-action schema costs 547 bytes of
  prompt, one byte less than the four-action version did.
- The board page — ready, waiting on dependencies, in progress, blocked, done.
  It holds no state of its own and has no dragging: a node moves because a run
  reported that it moved.

### The interface

- The stylesheet became a file the client and the settled screens both link, so
  a screen is settled against the stylesheet the product ships rather than
  against a copy of it.
- Dispatch collapsed to a single box. Everything else is inferred, the inference
  is one sentence, and every word in that sentence can be clicked and changed —
  so a wrong inference costs one click rather than one re-entry.
- Streaming, end to end. `gateway::endpoint` reads server-sent events; a token
  delta travels as its own frame class and never enters the event stream,
  because a token increment is not an effect. When the settled text and the
  streamed text disagree, the page draws the settled text.
- A session page now answers what a person actually asks: what this session
  cost, which gate it is waiting at, how much context is left, and when the
  handoff was written.
- The prompt the city sent is visible, segment by segment, with the hash of each
  segment — read out of the `prompt_assembled` event rather than recomputed, so
  the page is not a second authority on its own contents.
- A skill whose bytes moved since the last run that mentioned it says so. It
  says *this changed*; it never says *this is safe*.
- Typography and layout: one left edge per page, a spine that is a column rather
  than a margin each child sets for itself, and a sans stack led by open-licensed
  faces. Lato was measured and dropped — a stack entry that changes what a reader
  sees without proving it is better is worse than none.
- The cost page, the approval page and the record table speak the reader's
  language. Eleven phrases in two languages, 1.2 KB, and the gate that now
  refuses the defect they fixed.

### Speed, all measured on one machine

| Reading | Before | After |
|---|---:|---:|
| One `Query::RunHistory`, 50,000-record ledger, end to end | 2,823.5 ms | **1.1 ms** |
| The run-history read itself | 27.6 ms | **3.311 ms** |
| Reading one ledger line at a random offset | 742 µs | **~7 µs** |
| Ledger append, p50 / p99 | 1.047 / 1.879 ms | **0.562 / 0.838 ms** |
| A tool wave that changed one file, whole cycle | 262.8 ms of scan alone | **37.8 ms** |

The four causes were each measured before they were fixed: a byte-at-a-time
read, an index rebuilt under every question, a scan proportional to the worktree
instead of to the change, and a segment file reopened for every single write.
None of them was a guess, and the biggest of them was on the write path where
nobody had looked.

### Four new gates, and one deleted

`cargo xtask gates` now runs sixteen.

- **`ax`** — every role, accessible name and landmark a settled screen wrote
  down is offered by the client too.
- **`wiring`** — a verb the city can carry out is reachable from the client, or
  it is classified on the wire seam with a reason a person may not ask for it.
  It caught the direction nobody watches: `Pursue` and `SetAutonomy` were on the
  wire, matched by the worker, covered by tests, and **no control could reach
  them**. A drawn button that fails is loud; a button that does not exist is
  silent.
- **`render`** — the settled screens are opened in a real engine and the boxes
  are measured where they landed. A conflict inside the cascade exists in
  neither source file, so no gate that reads source can see it.
- **`wording`** — every word a reader is given comes from `web::lang`. Judged by
  position: a literal sitting in a text node or a spoken attribute is an
  English sentence on a Chinese page.
- **`zerojs` deleted.** It asserted that this repository's own commands never
  invoke npm or node. That excluded an architecture rather than a defect: the
  client shipped here is WebAssembly, and a second client in any language is
  supported. Three documents that read as a ban on JavaScript were corrected in
  the same change.

`length` gained two more units — a file may not pass 1,000 lines including its
tests, and a function may not take more than four parameters. `guard` learned to
tell a loosening from a tightening, so striking an exemption no longer costs a
ruling.

### Maintainability, with the debt written down

Eleven files stood above the new 1,000-line limit; all eleven are back under it
and the register of what predates the rule is **empty**, which is that rule's
completed state. Every cut was taken at a seam the architecture or the crate's
own SPEC had already named, never at a line count: `Sprawling/app/src/assembly.rs`
went from 11,461 lines to a module tree, and moving `impl RunWorker` into sixteen
submodules changed the visibility of not one field and added not one public item.

Forty-two over-long signatures are down to twenty-four. An exemption is keyed by
path and function name and **may not travel with the function**, so a signature
being moved is either fixed or left where it is.

### V10: an adversarial property checker, outside the tree

`adversary/` is a third client — Lean, outside the workspace, driving the
shipped binary over the wire, written to attack rather than to use. Thirteen
properties in 2 min 36 s, four cores. It is never a gate: on a machine without
Lean, `just check` behaves byte for byte as it does where the directory is
absent.

It has found three things a specific trace would not have:

1. `sprawling call` exits 0 when a refusal does not arrive inside the quiet
   window, while its own documentation promises that exit 1 means the city
   refused. An agent branching on that code reads a failure as a success.
   **Open — the ruling belongs to the Rust side.**
2. A dispatch the city was going to refuse wrote `JOB.md` to disk first.
   **Fixed**: every refusable judgement now runs before the first
   byte is written, in one new phase, and no caller sees a different error code.
3. The wire makes all twenty-three state-changing commands carry an `IdemKey`,
   `kernel::gate::dedup` implements the check as a pure function, and nothing
   calls it — so the same command replayed under the same key happens twice.
   **Open.** A key that must be carried and is never read is a promise the door
   makes and does not keep.

Getting the suite from *does not finish in 1,800 seconds* to *30.8 seconds* was
four measured causes, of which the instructive one is that parallelism was
swapping cities: when two runs contended for a port, the loser's city exited and
the loser's own liveness probe reached the winner's city on the same port, so a
whole trace ran against somebody else's history — **and it reported a defect that
was open at the time as green.** Ports are now lent from a pool and the tree runs
serially.

### Repository

Renamed to `sprawling-agents`. Both READMEs now cross-link
[kusanagi](https://github.com/2youg1/kusanagi) and state the division: one chain
inside a city, one chain per pair between cities.

### Fixed

- A dispatch to an address that was never raised left a directory tree behind
  and nothing in the ledger (found by the adversary suite).
- A dispatch into the reserved subtree wrote `JOB.md` before being refused. The
  checker's generator always supplied a session name, so this had never been hit.
- Startup no longer treats an unreadable plan as a plan somebody emptied.
- `#3` — `replay` on a directory holding no ledger reported success. It now asks
  whether there are segments at all, and answers `E_PATH_NOT_FOUND`.
- `#5` — one gate's internal failure discarded the verdicts of every gate after
  it, including `guard`. All sixteen now run to the end and the exit code takes
  the heaviest state, because *not judged* and *judged and clean* were reading
  the same.
- `#2` — `kernel::trybuild` failed on any machine with the `rust-src` component
  installed.

### Known and unfixed

Issue [#1](https://github.com/2youg1/sprawling-agents/issues/1) stays open. The
front end is better and it is not yet worth a working day.

Three defects found by opening the client in a real browser against a real
provider are recorded in the client's own SPEC and are
not all fixed: a turn panel whose heading denied the eight turns listed
underneath it, a fold labelled with the wrong speaker, and a page that showed
every part of the answer except the question the person typed. **None of the
three was caught by a gate**, and the reason is the same for all of them: a gate
compares what two sides wrote down, and nothing a page leaves out leaves a trace.

`#/setup` and `#/cost` have no settled screen, which is why the defects keep
landing there.

---

## v0.0.2-Pre-alpha-260827

Cut twice on the same day under the same version number, deliberately: the
second cut changed nothing about what the program does, only whether a person
could watch it do it.

- **A turn says what happened in it.** The client folded three of fifty-eight
  event kinds and discarded the rest, so a refusal and a successful file read
  reached the screen as the same grey line. The message, the token usage, the
  stop reason and the billed amount had been on the wire the whole time.
- **Opening yesterday's session showed an empty page.** History could not be
  asked for by session, so four concurrent sessions split one slice of five
  hundred records.
- **A session lists the files it changed**, with `+` and `−` counts taken from
  git between two real checkpoints. The list cannot contain a file an agent
  merely read, because the fence is the write domain.
- **Dropping a file on the composer** now reaches the composer and never presses
  the button, and a drop target lights up during the drag.
- **A building's documents** come apart by weight and slant rather than by
  colour. This interface has two colours; a syntax-highlighted document would
  have spent both on something that means neither.
- Three features existed and could not be reached: pairing a browser from
  another machine (a four-link chain with three links cut), the console
  answering a query, and the `exec` refusal naming a build that did not exist.
- Four failures reported as something else: a run under review writing to the
  building's shelf, an unreadable file reported as an empty one, a change
  outrunning its own record, and a ceiling lost when work was handed on.
- The dispatch path went from one 1,069-line function to 158 lines across named
  phases, and a gate started failing the build on any production function past
  200 lines.

## v0.0.1-Pre-alpha-260824

The first cut. Two capabilities landed just before it, both verified end to end.

- **Residents find each other.** A run asks for its neighbours and gets every
  address it can reach inside its building, each carrying the line that
  resident's own `URBANITE.md` offers about what to bring them. Detail decays
  with distance: the rest of the city comes back as building names.
- **A message reaches its reader whether or not they are working.** Speaking to
  a busy resident slips the message under the door, where it lands at the end of
  their next tool result; speaking to an idle one starts a run for them. Either
  way it arrives labelled with the sender's address, which is also the address
  that answers it — and a resident cannot render as you, which is a property of
  the type rather than a convention.

Two residents in one building negotiated six hours of kiln time to a written
agreement against a real provider. That is the evidence behind both claims.

---

## Thanks

- **[@Ameshika](https://github.com/Ameshika)** — PR #4, which brought dependabot
  to both ecosystems this repository has.
