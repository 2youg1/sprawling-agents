# Operating — running work, answering it, and what to do when something breaks

Use this guide once you have [opened your first city](../start/getting-started.md#2-raise-a-city-and-open-it). Before saving, sending or publishing, check which file, session or project the action will affect.

| What you are doing | Where to operate |
|---|---|
| Read or edit your own Markdown or PDF | [RefRain File mode](#work-with-documents-and-sessions) opens a folder on the host. |
| Send work to an agent and follow its output | [RefRain Session mode or the Calyx city terminal](#what-the-user-does-to-running-work) acts on the selected room and session. |
| Return reviewed changes to an existing repository | [Register the source commit and publish a contribution branch](#review-and-publish-a-git-project). |
| Review and share a note with selected teammates | Open a [Kasanagi Project](kasanagi.md), select the passage version and review the audience before publishing. |

[Diagnostic logs](logging.md) explain how to investigate the host. [Architecture](../ARCHITECTURE.md) describes the boundaries between the host, the browser and the city.

## Work with documents and sessions

### Open, save and reopen a document

1. In RefRain File mode, choose **Add workspace** and enter an absolute path on the computer running Sprawling. If an agent should get a separate copy of that folder, use **new / import workspace** from a city or building page.
2. Open Markdown to edit, or open PDF to read. After a Markdown edit, wait for autosave and check it wrote back to the folder you registered. If the file changed outside the editor, compare the current version with your draft before saving again.
3. Before closing the tab, read the save and draft status. When browser storage is full and the draft lives only in the tab, save it or copy the text.

In a PDF, use page previews and zoom to locate a passage. Night mode changes how the page is drawn. Attach a region to a session to send pixels from the original page. Check the destination session before sending. [RefRain controls](../../RefRain/README.md#read-write-and-work-with-sessions)

### Continue, branch or stop a session

1. Open the address control and confirm the room and session. Sending in an opened historical session continues that session. In Calyx, use `/room <address>` to switch rooms and check the address below the input.
2. To take a separate line from a past turn, select **branch from here** and send the first message. For a fresh conversation in the same room, use `/new`. In RefRain, use `/new --carry` to bring the room's current `Handoff.md` along.
3. Use `/steer` in RefRain to add direction to a running task. Use `/stop` to cancel the selected run. In the city CLI, Esc invokes `/stop` on an empty input line. If Calyx prints several candidates, send the specific cancel command for the intended run.

On restart, read the project's plan and the room's handoff before dispatching. After a reconnect, historical records can catch up while new output arrives. Check the current run outcome before sending the task again.

## Review and publish a Git project

Start with the commit you want residents to read. In an open city, register the repository with its absolute path and full commit ID.

```sh
sprawling project register ./cities/first <building> <repository-path> <source-commit>
```

1. Open the building and confirm its write rules and room. Give the room a result you can verify. The registered commit becomes the private project's starting point.
2. Inspect the run's file diff and evidence. Changes offered to a city pull request need independent verification before they can merge. Record the reviewed merge ID.
3. Publish to a new contribution branch. Inspect that branch with Git and follow the destination project's PR process.

```sh
sprawling project publish ./cities/first <building> <reviewed-merge-id> <destination-repository> <base-branch> <new-branch>
```

Use `sprawling whose ./cities/first <city-commit> --trace` to walk from a recorded city commit back to the run's calls. [Diffs, review and attribution](../start/getting-started.md#7-read-the-diff-and-the-merge-that-landed)

If a review stops after a vote, check the ledger for `pr_merged` or `pr_rejected`. A cancelled vote leaves the request open. After a cancelled edit, check the run’s private checkpoints for recoverable work. An explicit offer can still appear in `pr list` if its `pr_opened` record was saved.

**After a downgrade**, builds that match reviews by branch alone can hide a pending request when another project settles a branch with the same name. Restarting the older build repeats that result. The ledger retains the original offers. Reopen the city with a build that matches reviews by project and compare the project, branch and commit in `pr list` before voting or submitting again.

## What the User does to running work

Every one of these is recorded as an event like anything else. Each is a command you can type into any message box, and the pages offer the same commands as controls.

| Command | What it does |
|---|---|
| `/steer <text>` | adds an instruction to the run that is going, **without stopping it** |
| `/stop` | cancels the run in front of you |
| `/halt <addr>` or `/halt --all` | stops one building, or the whole city: its runs freeze, and nothing new starts there until it is released |
| `/release <addr>` or `/release --all` | lets a halted building, or the halted city, work again |
| **allow** / **deny** | answers a design question a resident asked |

Steering is not interruption. The instruction lands at the end of the next tool result, so a request already on the wire is never rewritten mid-flight; when the run is inside a command, the instruction is heard at the command's next phase boundary. What the User said arrives at the next safe point, and the run continues from where it is rather than from where it was.

A session's menu renames the session and changes its run policy — the mode and the write limit — while a run works there. The change is recorded as `run_policy_changed` and reaches that run before its next wave of tool calls, so no wave runs under two policies. A change made while no run works there is kept for the session: its next dispatch starts under the session's last change, whatever policy the page or a script put in the dispatch frame, and a frame's policy applies only to a session whose policy nobody changed. Every mode offers the same tools and the mode is asked at the call, so the change keeps the prompt cache; in chat mode `edit` and `exec` are refused with a note that names the way to switch. A run that sent a signal with `wait` stops at its next safe point and spends nothing until the reply comes, the run leaves its room, or 240 seconds pass; its run summary on the wire carries `waiting`, which tells it apart from a stuck run.

In RefRain, the rest of the `/` menu starts and shapes work: `/dispatch <task>` opens a run in the room the box speaks to, `/new` starts a fresh session at the same address (`/new --carry` brings the room's handoff along), `/fork` starts a second line from the newest run in a room, `/raise <addr>` raises a building from a template, `/cd` opens the city, `/cd <addr>` opens an established building or pre-fills the raise page for an adoptable or unknown top-level name without sending `CreateBuilding`, `/model <id>` points `main` at another model, and `/effort <level>` sets how hard the model thinks, which the page then asks for with every message it sends. A level the model in force does not offer is refused before dispatch with `E_CONFIG_INVALID`, naming the levels it offers; bare `/effort` takes the level back and leaves it to the room and the model. Both complete their argument, here and in the CLI, from the models the city serves and the levels the model in force offers. `/diff` opens the changes of the run in this room, `/go` opens a page by name, `/mcp` opens the tool servers page, `/acp` opens the ACP page, `/doctor` checks this machine again, and `/help` lists every command. `/quit` closes the city, and is offered only to the CLI and to a page this machine opened. Ctrl+/ (⌘/ on a Mac) opens the palette, which offers the same list with every page and session beside it.

In Calyx, type a task and press Enter to send it to the current room. `/help` lists the console commands. `/web` opens the page and returns the terminal to the quiet host. In the CLI, `y` and `n` on an empty line answer the question waiting in the room you speak to, and Esc closes a menu, clears an unfinished line, or invokes `/stop` on an empty line. When you switch back to a room, `/stop` can find its running work. If the target is unclear, the CLI prints a cancellation command for each candidate.

## What each page answers

**the Mayor** is the conversation with `hall/mayor`, and the page the city opens on. The panel beside the conversation shows what the current run produced: the change, the file it last worked on, and what its last command printed.

**city** is the whole city as a drawing, one block per building. The bar above it says what has been spent and carries `/halt --all` and `/release --all`. Picking a building shows its progress, what is ready and what is stuck, and the runs that worked there; **open the building** goes to its page.

A building's own page is reached from the city, so that a city with fifty buildings keeps a short rail. It holds **the plan**, the building's **rooms**, its **files**, its **commits**, its **changes** and its **skills**, and the box that gives it a standing goal. **city** and every building page offer **new / import workspace**, which opens `#/raise`; there a person raises an empty building, adopts a folder already in the city, or names an absolute path on the machine running the city and has that folder copied in. A building page also has a workspace switcher that navigates to an established building or opens an adoptable folder on the prefilled raise page. **Remove** takes the building out of the city: its files move to `.sprawling/removed`, its history stays in the Ledger, and moving the folder back to the city root and adopting it brings it back. A building with runs going is not removed until they stop.

A run's page has seven lenses: **time**, **turns**, **monitor**, **prompt**, **context**, **changes** and **evidence**. **monitor** follows the run live — the terminal, the changed files and the file it is working on — and a hunk there can be reverted or commented on, which reaches the run as a steer.

**the record** is the history through four lenses. **the ledger** is the event stream, with filters that say how many rows they hid. **the archive** searches every building's shelves at the moment you ask. **the recycle bin** is every discarded file with the way back. **the log** is the diagnostic log of this process, at the level it was started with.

**cost** is money and tokens, cut five ways, each cut summing exactly to what was billed. **the registry** lists what residents filed for keeping, by kind, building and date. **MCP** is where tool servers are added, by command, by URL or from a pasted JSON block. **settings** is providers and models, the ACP agents this city has added, the browsers paired with it, who answers approvals, the network rule a new endpoint starts with, the programs this city needs, skills, appearance, keybindings, and which release this is.

Looking at a room does not empty its queue: the queue is folded from the Ledger, and only a run that takes a signal removes it.

## Answering

An item on **waiting on you** is a design question a resident could not settle by reading the rules, and it states what is being asked, who asked, and what it is about. **Nothing else waits there.** An action is never an item: a door either allows it or refuses it from the rules, and the recovery line of a refusal names the `RULES.toml` field that would change the answer. The one door that escalates — a resident asking to drive the browser you are already using — asks for your own action on that browser rather than filing an item.

- **allow** — the resident proceeds on your answer.
- **deny** — the run is told, in three parts: what was refused, why, and what it can do instead.

There is no third answer that turns one ruling into a standing waiver. A rule is edited where the rule lives, so a permission you meant to grant for good outlives the process rather than expiring with it.

Answering does not merely unblock. What was blocked is dispatched again with your answer already settled, and identical questions are grouped into one card, so answering a group of five is one action rather than five rounds of the same question.

Settings → **run** → **approvals** chooses who answers: **me**, or **the clerk**, which answers in the three parts a refusal uses and writes its reason into the Ledger. **answered for you** under the same setting lists what the clerk decided.

An item marked **outside content** began with text from outside the city — a web page, an inbound request, a tool result. The mark is shown to whoever answers, and such an item is never grouped with another. It decides nothing by itself: what taint refuses is an effect, at the doors that cannot be undone and at discard, and a question is not an effect.

## Reading cost honestly

The cost page shows shares against the billed total rather than normalising its own rows, so an unattributed remainder stays visible instead of being divided away. Where calls came back with tokens and no amount, the page says how many calls that was and how many tokens they used. A local model reports no price at all, and a page that rendered that as `$0.00` would be inventing a fact.

**by skill** is one bucket. A tool call does not happen "under" a skill — a skill is a line of disclosure in the prefix, not a calling context — so nothing in the Ledger names the skill a call was made under, and every call lands in `no_skill`. The cut stays, reporting what it can defend.

## When something breaks

**The page asks for a pairing code.** This browser holds no device key for this city: it is a second browser, a private window, or one whose storage was cleared. Hold Ctrl+G in the quiet host, click the code to copy it, and paste it within two minutes. Each code enrolls one browser. Or type `/web` in the CLI, which pairs the browser it opens with no typing. A Safari profile that has not opened the page for seven days may have dropped the key, and pairs again the same way.

**An ACP agent asks to sign in.** The agent answered that it needs a login, and the run was refused with `E_AUTH_REQUIRED`, naming the login methods the agent declares. The city does not start a login in this release: sign in with the agent's own program, outside the city, as its vendor documents, then send the task again. A login that keeps failing is a matter for the agent's vendor: the city never holds the agent's credentials.

**A run ended and nothing is waiting.** Its outcome is on its page: **done**, **stopped**, **hit a limit**, or **ended**, with the reason. An ended run does not restart itself; dispatch again, or open the run's page and fork from the step before the problem.

**A provider fails.** The refusal says which way: the provider refused with a status, went silent mid-answer, broke off part-way, or answered in a shape the city cannot read, and each names what to check — the model name, the key, the dialect, the base URL, the extra headers. Calls carry a deadline, so a silent provider ends as a timeout rather than holding a run for ever. **list models** on the settings page asks the endpoint again and reports which step failed.

**A file is gone.** The recycle bin has a row for it, with the way back: the commit that still holds it, the stored copy in the content store, or how to rebuild it. A row git still holds has **put back**, which writes the file back to its path and records that it came back; it refuses when a file is already at that path, when a link stands on the path, or when the path is inside a reserved subtree. An approval card that asks about deleted files links here, because *deny* stops the work and puts nothing back.

**A setting does not take effect.** `sprawling check <city>` checks the city's configuration and rules, schedules, and watches. It prints the file path for each error and adds a line and column when TOML can locate the error. A setting written at the wrong configuration layer is reported by file path.

**The whole city is behaving oddly.** `/halt --all`. The halt is recorded, runs freeze, and nothing new starts until `/release --all`. Then read **the ledger** from before the trouble, or `sprawling view <city>` in a terminal, which filters the Ledger by run, kind, address, text, position or UTC time (`--since`, `--until`) and prints the run tree with `--runs`. When the trouble is a commit, `sprawling whose <city> <commit> --trace` names the run that wrote it and the calls that run made since its previous commit.

**The process died mid-call.** `sprawling resume <city>` verifies the chain, closes tool calls whose outcome was lost as unknown rather than as failed, and reports what waits for the User. Serving with `--supervise` does this after every crash and serves the city again, until crashes come too close together; then the supervisor stops and waits for Enter.

**Something looks wrong with the history itself.** `sprawling replay <private-city-dir>/.sprawling/ledger` verifies the chain offline, read-only. If a byte was changed, it names the line and refuses to go on. This is the check to run before trusting a city exported from somewhere else.

**You need more detail than the pages give.** Raise the log level: `sprawling serve <city> --log decide` explains why verdicts came out the way they did, `--log trace` adds phase changes and retries, `--log wire` adds the bytes of frames. Every line carries the Ledger position it happened at, so a surprising log line and a surprising event meet on one integer. See [`logging.md`](logging.md).

## Driving a city from a script

The [CLI integration guide](../integrate/integrations.md#drive-a-city-from-an-existing-agent-through-the-cli) owns automation examples, exit codes and recovery after a timeout. The [wire reference](../wire.md) lists frame shapes. For `sprawling gauge` and the terminal monitor, see [measure a command or process](../maintain/performance.md#measure-a-command-or-process).

## A second city that watches the first

A building whose `RULES.toml` says `browser = true` gets the **browser** tool, so a resident can open a page, look at it, click something, and take a screenshot of what it did. The arrangement worth learning is two cities: the first does the work, and the second watches the first one's own WebUI.

**Raise the two cities.** One port serves one city, so the second one gets another.

```bash
sprawling up ~/cities/first                         # 127.0.0.1:2501, and opens its page
sprawling up ~/cities/watcher 127.0.0.1:8788        # in a second shell
```

**Give the watcher a building.** `/raise watchtower` in the second city's page does it, and so does one frame. In a frame, the idempotency key is yours to choose, and it is what makes sending the same frame twice one effect rather than two. The frame comes first and the flags follow it; a frame that arrives after `--at` reads as a missing frame, and the command exits 2 without asking the city anything.

```bash
sprawling call '{"command":{"create_building":{"addr":"watchtower","template":"minimal","idem":"idem1-00000000000000000000000000000001"}}}' --at 127.0.0.1:8788
```

**Let that building drive a browser.** The line goes in the building's own rules, which live where its own residents cannot write them:

```bash
echo 'browser = true' >> ~/cities/watcher/watchtower/.sprawling/RULES.toml
```

The template already wrote `confidential = false` above it. A browser opens whatever address it is given, so it is a way out of a building whose data does not leave, and a city that reads both `browser = true` and `confidential = true` refuses the pair and says which line to change rather than choosing one of them.

**Send it to look at the first city.**

```bash
sprawling dispatch watchtower 'open http://127.0.0.1:2501/, take a snapshot, press the button that starts work, screenshot what happened, and write what you saw into Memo.md' --at 127.0.0.1:8788
```

A city with no model chosen for `main` answers that in one frame, `E_MODEL_UNCHOSEN`, so choose one on the second city's settings page first. Otherwise the second city's own page shows the browser's actions going out one at a time.

The watcher needs a paired key for the first city's loopback address. On the machine running both cities, use the second city's printed city directory to locate `.sprawling/browser-profiles/watchtower`. Create the profile directory if it does not exist. Open that profile in the same browser engine the watcher uses while its run is stopped. Pass `--no-remote --profile "<profile>"` to Firefox or `--user-data-dir="<profile>"` to Chromium. Open the first city's printed WebUI address, hold Ctrl+G in its quiet host, click the code to copy it, then paste and submit the code in the profile's pairing form. Close the manual browser before starting the watchtower so it can open the same profile. The code stays out of the task and Ledger. The first city's settings can revoke the browser when the watching is over. A city cannot watch itself this way.

**What the resident is holding.** The browser starts on the first action and stops when the run ends. Firefox is preferred because it speaks WebDriver BiDi itself and needs no driver; Chromium works when `chromedriver` is on the search path, and `sprawling doctor` says which of the two this machine has. The profile is `.sprawling/browser-profiles/watchtower` under the watcher city directory, so a login the watchtower performs belongs to the watchtower and to no other building, and it sits in the reserved subtree, which no write domain reaches, so a run cannot edit its own stored credentials.

**A screenshot is not a picture in a log.** Its bytes go into the content store, the tool result carries the `cas:` locator and the picture's size in pixels, and the picture is attached to what the model reads, so the resident that took it can look at it on the next turn, and so can you, from the ledger row, afterwards.

**Stopping.** `/quit` in either city's CLI closes that city and the browser it started. The two share nothing but a machine: two directories, two Ledgers, two ports.

## Reaching the city from another device

The remote door lets a phone or a second computer reach a city that runs on this machine, through the city’s public HTTP/3 listener. The console drives all of it. Settings > Remote on the page can also open the door for a time you pick, close it, and replace the city key, but opening and replacing the key take a second step: the request prints a code on the terminal running `sprawling serve`, beside the verb it would perform (in the quiet host, as its one transient third line), and the city performs the verb only when that code is typed into the page within two minutes. The code never reaches a page or a frame, so a browser tool or a command that drives the page cannot open the door or replace the key; closing needs no code, because it only takes access away. A city started without a console refuses opening, replacing and confirming with `E_TOOL_UNAVAILABLE`; run `sprawling serve` in a terminal of its own. This is the same on Windows, macOS and Linux. Pairing and revoking a device stay at the console, because a pairing code shown on a page could be read by whatever drives that page. Where `exec` runs in the `copied_tree` arm, a command has your account's network and credential store, so the code protects the door from the browser tools and not from `exec`.

| Typed at the console | What happens |
|---|---|
| `/remote open [--for 30m\|12h\|2d]` | Opens the door for that long (12 hours when `--for` is left out, a week at most) and prints the `https://` address a device opens. |
| `/remote pair <name> [--watch]` | Prints a QR code, the link inside it, and a pairing code that is good once, for ten minutes. A device paired with `--watch` reads the city; without it, the device can also dispatch, steer, cancel, halt, release, approve and hand off. |
| `/remote devices` | One line per paired device: its name, `watch` or `act`, and its id. |
| `/remote revoke <name>` or `--all` | Forgets the device; its sessions end. |
| `/remote close` | Closes the door. Paired devices stay paired. |
| `/remote replace-key` | Makes a new city key and revokes every paired device, so each one pairs again; a device that was revoked stays revoked. Refused while the door is open, because open sessions were made with the old key: close the door first. |

Nothing that widens access, reaches a credential, or changes the machine or the city's rules can be done from a device, whatever it was paired as: attaching an endpoint, choosing a model, writing rules or configuration, installing a tool, raising or removing a building. Those stay at the machine the city runs on. The full list is the `class` column of `Sprawling/wire/Spec.lean` §19-2.

Use the HTTPS address printed by the city. HTTP/3 requests must carry the configured authority. An authority mismatch returns 421. A WebTransport connection must also carry that same HTTPS origin, and an origin mismatch returns 403.

The history records `remote_opened`, `device_paired`, `remote_session_started`, `device_revoked` and `remote_closed`, without keys, pairing codes or session ids.

The city's key is kept in the city's vault, one key per city, and `sprawling export` does not carry it. How long a pairing lasts is how long the vault keeps the key on this platform; `/remote open` and `/remote replace-key` print which one applies, and the dependencies page shows it as `custody`:

| Platform | Where the key is kept | A paired device pairs again |
|---|---|---|
| Windows | Credential Manager | only after `/remote replace-key` or a revoke; restarts of the city and the computer keep the key |
| macOS | the Keychain | the same as Windows; after the binary is updated, the Keychain asks once whether the new `sprawling` may read the entry, because the entry is bound to the signature of the build that wrote it; the city waits on that dialog, so answer it before the city goes on |
| Linux | the kernel keyring (keyutils) | after the computer reboots, because the keyring keeps the key only until then |
| any, when no system store answers | the city's own memory | every time the city restarts |

Any program that runs as your user account can read that account's credential store, the same as for a provider key.

### Choosing the route

The city reads its own `.sprawling/CONFIG.toml` each time you run `/remote open`. It serves its built-in WebUI over HTTP/3 and uses WebTransport for remote pairing and sessions. The public listener uses UDP only. Existing `route = "h3"` configurations keep the four settings below and drop `command`.

```toml
[remote]
route = "h3"
url = "https://city.example.org"
listen = "0.0.0.0:443"
certificate = "/absolute/path/to/fullchain.pem"
private_key = "/absolute/path/to/privkey.pem"
```

1. Point the DNS name at the city host and allow inbound UDP 443. If the host sits behind a router, forward UDP 443 to it.
2. Configure a browser-trusted PEM certificate chain and matching key for that name. Keep the private key readable by the account that runs the city. Publish a DNS HTTPS record with `1 . alpn="h3"` so a browser can discover HTTP/3 on its first visit. The browser and its resolver need to support this record.
3. In the city console, run `/remote open --for 1h`, then `/remote pair <name>`. Open the invitation in a WebTransport-capable browser on the device you want to pair. Keep using that browser profile and HTTPS origin for later visits.
4. Run `/remote revoke <name>` to remove one device or `/remote close` to stop public access for everyone. Closing keeps paired devices enrolled for the next opening.

If the address itself does not load, check DNS HTTPS discovery, UDP reachability, and whether the door is open. If the page loads but reports that the remote connection failed, check WebTransport support and the certificate shown for the configured origin. Networks that block QUIC cannot connect.


## Moving a city

Stop the city and choose an export destination you can keep private.

```sh
sprawling export ./cities/first city.bundle
sprawling restore city.bundle ./cities/copy
# Replace the placeholder with the directory printed after "restored … into".
sprawling replay "<private-city-dir>/.sprawling/ledger"
```

The restore destination on the command line is the new workspace. Restore prints the associated private city directory, which holds the Ledger. Restore verifies the Ledger against the bundle manifest before reporting success. Replay verifies the restored chain offline and read-only. The bundle carries the Ledger, content objects, city and project files, and supported Git history. Store it as privately as the original workspace. Credentials stay in the host credential store and need to be enrolled on the destination.

## Checking a handoff

To see what a successor actually did, give replay the run ID of the resident that handed over the work.

```sh
sprawling replay "<private-city-dir>/.sprawling/ledger" --handoff "<predecessor-run-id>"
```

Replay verifies the entire chain before printing one JSON report. It stays offline and leaves the city unchanged. The selected run must have an opening and must already be frozen. A null `successor` means no opening in the Ledger names that run as its predecessor. The three observations use `matched`, `different` or `unknown`. Follow the `before` and `after` sequence numbers to check the evidence.

- `first_required_file` compares the first required locator with confirmed full text reads. An empty text file counts. A bare path cannot establish a particular version, and a page of text or a picture caption cannot confirm a full read.
- `first_roadmap_claim` compares the unfinished node and item with the successor’s first claim.
- `repeated_external_request` looks for the same tool, external effect and arguments with successful replies on both sides. A match warrants checking the external service. It cannot establish that the service applied a change twice.

The report tracks up to 1,024 calls per run. Missing or incomplete evidence can leave a result unknown. Check the original outcome before retrying any external action.

## Two habits worth having

**Give a building a plan.** `Roadmap.md` is the only task table, and it is the denominator for every progress reading you will see. A building without one is not broken — the pages say there is no plan to measure against rather than inventing a percentage — but nothing can report how far along it is either.

**Let the agents keep their own notes.** `Memo.md` for what needs recording and has no other home, `Handoff.md` for the next session, the archive for what was worth keeping. They are ordinary files: readable in the browser, editable in your editor, and the same bytes either way.

## What the city tells its residents

A run's system prompt is put together from files in the city when the run is dispatched, and it is frozen for the whole run: a file you edit reaches the next run, not the one already working. The run's **prompt** lens shows what the run was sent. The prompt has four parts, and the model reads them in this order.

1. **How the city works.** One `City.md`: the building's own at `<building>/.sprawling/City.md` when that file exists, otherwise the city's at `<city>/City.md`. The nearer file replaces the farther one, and the two are never joined, because a building that has its own `City.md` has said that the city's words do not hold there ([`spine_files.rs`](../../Sprawling/city/src/spine_files.rs), `city_prompt_path`). A block headed *Who works here* follows when the city has been given your name, the Mayor's name, or the body of `<city>/.sprawling/PREFERENCES.md`; that block is frozen when a session's first run starts.
2. **The building.** The building's address, its `RULES.toml`, then `AGENTS.md` at the city root and `AGENTS.md` at the building's root, in that order. Each `AGENTS.md` comes under a heading that names its path and says that where it and the building's rules disagree, the rules decide.
3. **The resident.** The run's address and name, who the resident is (`URBANITE.md`, or `MAYOR.md` and `CLERK.md` for the hall's two seats), the tools it may use, and then the `AGENTS.md` of every folder below the building's root down to the run's room. So a run in `shop/api/billing` of the building `shop` reads `AGENTS.md` from the city root and `shop/` in the building part, then `shop/api/` and `shop/api/billing/` here, the farther first and the file nearest the work last ([`policy.rs`](../../Sprawling/city/src/policy.rs), `room_agents_paths`). Only a file named exactly `AGENTS.md` counts, and no folder above the city root is searched.
4. **The run.** The task, and last the note for the model the run is sent to: `<building>/.sprawling/models/<provider>/<model>.md` when that file exists, otherwise `<city>/.sprawling/models/<provider>/<model>.md`. `<provider>` is the name the endpoint was attached under and `<model>` is the model id as the endpoint spells it. As with `City.md`, the building's note replaces the city's ([`model_note.rs`](../../Sprawling/accounting/src/worker/freezing/model_note.rs)). A model id that is not a valid address, such as one containing `:`, has no note. Because the note ends the system prompt, it is the last thing the model reads before the conversation.

An `AGENTS.md` or a model note that does not exist is left out, and the prompt carries no trace of it. A file that exists and cannot be read refuses the dispatch with `E_STORAGE_FATAL` and names the path, because a run sent without words you wrote would follow a prompt nobody chose. `City.md` must exist: when neither copy is there, the dispatch is refused in the same way. Everything under a `.sprawling/` directory is outside every area a resident may write, so a resident cannot rewrite its own instructions; the `AGENTS.md` files belong to the project and are edited like any other file in it. `MAYOR.md` and `CLERK.md` say who the Mayor and the clerk are; how they work and what they must never do is text the binary places before and after that description, and no file changes it ([`SpineFiles.lean`](../../Sprawling/city/spec/SpineFiles.lean) D30).

### The default copies

`City.md`, `<city>/.sprawling/MAYOR.md` and `<city>/.sprawling/CLERK.md` begin as copies of text the binary carries ([`Sprawling/city/templates/`](../../Sprawling/city/templates/)). Each time the city starts, it compares each copy with the defaults ([`defaults.rs`](../../Sprawling/city/src/defaults.rs), [`SpineFiles.lean`](../../Sprawling/city/spec/SpineFiles.lean) D29):

- A missing copy is written with this build's default, so deleting `City.md` and starting the city again gives you the current default.
- A copy byte for byte equal to a default that an earlier build laid down has not been changed by anyone, and it is replaced with this build's default. This is how an old city learns the tools and arguments of a new release.
- A copy someone changed is kept as written and is not overwritten. The diagnostic log names its path at the `effect` level and says that it no longer follows the default; delete it to take the default.

The names at the top of `MAYOR.md`, which the identity cards write, are not part of the comparison, so naming the Mayor does not count as a change. A building's own `City.md` and the model notes have no default, and the city never writes them.

## What the terminal shows

The console has two faces. The **CLI** shows the conversation of the room you speak to — what you wrote, what the resident answered, its tool lines and the questions waiting for you — because choosing to work in the terminal is choosing to see the work there. It never shows a credential. The **quiet host**, which `/web` switches to, shows the address, the Enter shortcut, and pairing instructions on three rows. Hold Ctrl+G to show a pairing code, then click it to copy the whole code. A temporary notice can show a remote-door confirmation code, the progress of closing, or pairing feedback. It shows nothing the city records, so no word a model wrote reaches the terminal's scrollback, and it clears its screen before it hands the terminal back to the CLI. The console reads committed records in batches on its own thread. If it falls behind the city's broadcast, it reports how many ledger records it missed. In the quiet host, it retains the most recent 512 transcript entries for the return to the CLI. A few one-time notices from other parts of the city, such as a CPU placement that could not be applied, still go to standard error and can appear inside either face.

The console also tells the terminal what the city is doing, in the Program Status Protocol (OSC 7501), so a terminal or an agent dashboard that reads it can mark the city's tab as busy, waiting or finished without reading the screen. It is one record for the whole city: `blocked` while a request waits for an answer, `working` while a run is going, and otherwise how the last run ended, which is `done`, `error` for a run stopped at its limit, or `idle` for a run that was cancelled. The record carries counts, such as "2 runs are going", and never a word from the city's history, and the console clears it before it hands the terminal back. A terminal that does not know the sequence ignores it; for one that prints it instead, set `SPRAWLING_PROGRAM_STATUS=never`.

A city served without a terminal — `sprawling serve` under a service manager, in CI, or with stdin not a terminal — has no console. It closes in order on SIGINT, on SIGTERM and, on Windows, on Ctrl+Break, so a supervisor or a test harness stops it the way it stops any service. The page, `sprawling call` and `sprawling view` show every record in full. Both faces behave the same on Windows, macOS and Linux.

## Closing the city

`/quit` is the one command that closes the city, typed in the CLI or on a page this machine opened; a device paired through the remote door is refused it, and closing the browser closes nothing. With no run going, the city closes at once: it lands what is open, writes its handoff and exits. With runs going, it asks once: Enter waits for them to finish, `n` stops them now at their next safe point, and Esc keeps the city serving. Stopping now, from the CLI or from a page, waits at most four seconds for that point; a run that has not reached it by then is left open and the city exits without writing its handoff. The next `serve` freezes such runs before it reads any command, so no `sprawling resume` is needed first. A second `/quit` while the city waits turns waiting into stopping. A page can close only a city that listens on loopback; a city served beyond loopback is closed from its own terminal.

Ctrl+C does not close the city: the terminal keeps it for copying, and the CLI only reminds you, once per session, that `/quit` does. When the terminal itself goes away — its window closed, its session hung up — the city stops writing to it, stops its runs at their next safe point and closes within about four seconds, as `SIGTERM` does, because Windows ends a process five seconds after its console window closes and the handoff has to be written before that.

## Which browser the page opens in

`/web` hands the page to whatever your operating system opens links with — the browser you already use, with its profile and its logins. What it opens is a small file in your per-user runtime directory, readable only by your account, that sends the browser on to the address with a one-time open code; the page redeems the code, takes it out of the address bar, and the city deletes the file. The plain address can be copied or opened any number of times. `sprawling serve` opens nothing unless given `--open`. `--no-open`, or `SPRAWLING_OPEN=never` in the environment, keeps the screen alone; a refusal beats a request. When nothing can be opened, or a `file:` page cannot reach the address, as under WSL, open the plain address, then hold Ctrl+G in the quiet host, click the code to copy it, and paste it into that browser. For a service with no console, restart with `sprawling serve --console` and use `/web`.

## Pairing a browser, and forgetting one

Every browser the page runs in holds a device key for this city: a key that browser generated in its own storage for the address it opened and cannot export, with the public half kept in the city's `.sprawling/`. Opening the address signs a challenge with that key, and the city answers with a session token that lives only in the page's memory. Nothing the browser attaches by itself, such as a cookie, admits anything. Restarting the city keeps every paired browser paired.

`/web` opens your default browser and pairs it when the browser can read the private redirect file. Press Enter in the quiet host to reopen it. WSL opens the plain address. For first use in WSL or in a different local browser, open the printed loopback address, hold Ctrl+G in the quiet host, and click the code to copy it. Release either key to hide the code. Paste it into the WebUI pairing form and submit within two minutes. Each code pairs one browser. Hold Ctrl+G again to request a fresh code. On Unix, manual pairing uses a terminal that supports Kitty key release, mouse reporting, and OSC 52 clipboard writes. **settings** lists each paired browser with when it was paired and last seen, and forgets one: its key stops opening anything, every page it has open is closed at once, and that browser pairs again the next time. A browser that cannot make an Ed25519 device key cannot pair, and the page says so and names the browser versions that can.

A script or another program on this machine reads the key file the city writes for its port in the per-user runtime directory — `$XDG_RUNTIME_DIR` on Linux, `%LOCALAPPDATA%` on Windows, `$TMPDIR` on macOS — created readable only by your account and deleted when the city closes in order; a city that was killed leaves it, and the next serve on that port replaces it. `sprawling call`, `dispatch`, `gauge` and `enrol` read it when no `--token` is given and `--at` is a loopback address or `localhost`, and exit with 2 for any other host until `--token` is given; an editor that posts to `/acp` sends the same key as `Authorization: Bearer`, or goes through `sprawling call`.

`SPRAWLING_BROWSER` is a different setting. It names the browser engine this city drives — the one the **browser** tool starts and `sprawling doctor` reports — and it takes precedence over every engine the doctor finds. It has no effect on which browser shows you the page.

## How `exec` is confined

A run's `exec` call runs in a sandbox arm, and the tool's own description tells the model which arm it got and what that arm does not hold, across five guarantees: files, network, process tree, user and resources. The dependencies page shows the same arm. The arm names are the same on every platform; what fills them differs:

| Arm | Windows | macOS | Linux |
|---|---|---|---|
| `none` | the host itself | the host itself | the host itself |
| `copied_tree` | a copy of the worktree | a copy of the worktree | a copy of the worktree |
| `native` | a Job Object with AppContainer | a Seatbelt profile restricting writes and network access | the `bwrap` namespace wrapper |
| `container` | Docker or Podman Desktop, sandboxed Python uses the image’s `python3` | Docker or Podman Desktop, sandboxed Python uses the image’s `python3` | rootless Podman or Docker, sandboxed Python uses the image’s `python3` |
| `python` | Configured host interpreter for non-container calls. Sandboxed container calls use the image’s `python3`. | Configured host interpreter for non-container calls. Sandboxed container calls use the image’s `python3`. | Configured host interpreter for non-container calls. Sandboxed container calls use the image’s `python3`. |

Without an explicit choice, [Confinement::choose](../../Sprawling/runtime/src/tools/exec/confinement.rs) selects `copied_tree` on Windows and macOS, and `native` on Linux when `bwrap` is present, otherwise `copied_tree`. Windows keeps this fallback until the native conformance requirements in [Exec SB1 item 3](../../Sprawling/runtime/spec/Tools/Exec.lean) pass. Set `[sandbox] arm` in the configuration layer's `.sprawling/CONFIG.toml` to select an arm explicitly; a missing requested mechanism refuses instead of silently weakening the choice. The run's tool disclosure describes the configured route, whereas doctor reports detected machine capabilities.

A copied worktree provides a separate working directory. It gives no confidentiality guarantee. The copy can include material from outside the working directory, and `copied_tree` alone does not restrict access to host paths, the network or credentials. Keep sensitive files and credentials out of the execution environment and use confinement that enforces the access limits your workload needs. Linux namespaces expose the host filesystem read-only outside the writable copy; host-file confidentiality is not provided. Explicit macOS `native` permits writes only in the copy and denies network operations, but provides no independent identity, tree termination or aggregate resource ceiling. Its `sandbox-exec` dependency is deprecated; [NativeMacos](../../Sprawling/runtime/spec/Tools/Exec/NativeMacos.lean) records support assumptions and failure behavior. These command boundaries do not contain the whole city or an ACP agent; see [SECURITY.md](../SECURITY.md).

A call to `exec` names a `command` or a `python` script. The shell is off until a building's `CONFIG.toml` sets `[sandbox] shell = true`; until then a `command` runs as one program with its arguments, and a line with pipes, redirects or wildcards outside quotes is refused ([Exec D118](../../Sprawling/runtime/spec/Tools/Exec.lean)). With the shell on, a `command` runs under the interpreter `COMSPEC` names on Windows (`cmd.exe` when it is unset) with `/C`, and the one `SHELL` names on macOS and Linux (`/bin/sh` when it is unset) with `-c`; when no interpreter is found the call is refused. A sandboxed Python call in the `container` arm uses `python3` from the configured image. Non-container calls use the configured host Python interpreter and follow the same execution boundaries as other programs for that placement. Set `[sandbox] interpreter = "pwsh"` to use PowerShell 7 on any supported platform; if it is missing, the tool refuses rather than interpreting its syntax with the system shell. [Exec D30](../../Sprawling/runtime/spec/Tools/Exec.lean) defines interpreter selection and error reporting.

## Privacy

Privacy here means what leaves your machine and what stays in the city's records; it is not the same thing as security. Many of the settings below cost some convenience, and only you can weigh that cost.

**The local port and the programs the city starts.** The port on this machine asks every caller for a credential, as [Pairing a browser, and forgetting one](#pairing-a-browser-and-forgetting-one) describes, and [SECURITY.md](../SECURITY.md) lists the layers in front of it. Every program the city starts — an ACP agent, an MCP server, a resident's browser, a host command, a remote route — starts without the city's `SPRAWLING_SECRET_*` variables and `SPRAWLING_PAIRING_TOKEN`, and on Windows without the city's console window. An ACP agent receives only a short list of the city's environment variables besides its own `env`. One program keeps the city's environment: the city that a supervising parent restarts. The handler that opens your own browser for `/web` starts like the others, with no input or output attached, so the browser it starts does not inherit the city's credentials.

**Keys you type into a conversation.** A provider-shaped key in a message you send to a room goes to the vault before the run sees it, and the message carries its `secret:pasted/<name>` reference instead ([custody](../../Sprawling/accounting/src/worker/dispatching/custody.rs)). The model never reads the key. Only keys that match the provider shape table are taken, because a long random-looking string is as often a commit hash the agent has to read.

**Keys in model replies and tool results.** Before a model reply, a tool call or a tool result is written to the Ledger, every secret-shaped span in it is replaced by a `secret:redacted/<16 hex>` marker ([redact](../../Sprawling/runtime/src/redact.rs)). The marker shows that two occurrences are the same value without being the value. The conversation the model works in keeps the original bytes, so replacing them cannot break a reply's signature or the model's train of thought; the Ledger is permanent and exportable, so that is where the value is removed.

**What reaches the network.** Model calls go only to the providers you connect. The ACP page's catalog ships with the release, and the city does not ask the ACP registry's server for a newer one; an ACP agent started through `npx` or `uvx` fetches its package from npm or PyPI, and then reaches whatever its own vendor reaches. A model server on this machine or on your private network is called directly, never through a proxy named in the environment, so a prompt to a server on your network does not pass a proxy operator in plain text. A building that is not confidential offers its runs `web_search`, which by default sends the search words to Exa's hosted service; `choice = "off"` under `[search]` removes the tool. A confidential building (`/raise vault confidential`) makes no call to a remote provider and starts no MCP server ([getting started](../start/getting-started.md#a-building-of-your-own)).

### Windows privacy controls

On Windows, Settings "privacy" lists 88 optional controls in nine categories, from diagnostic data and speech input to app permissions and Windows AI features ([the control table](../../Sprawling/app/src/privacy/controls.rs)). Each control is one host setting: a machine or user registry value, a user environment variable, or the enabled state of a scheduled task. For each one the page shows the current value, the value it would write, whether it is per user or for the whole machine, what it changes, what may stop working, and which Windows editions Microsoft says honour it. For most controls Microsoft does not say whether Windows Home honours them, and the page then says "not stated".

Nothing is applied for you, and there is no "apply all". You apply or restore one control at a time:

1. The confirmation names the value the page showed. If the value on the machine changed since then, the city refuses the operation.
2. A machine-wide setting asks for administrator rights through a UAC prompt.
3. The city records the original value before the first write, writes, and reads the setting back. A read-back that is not the written value makes it write the original back; if that also fails, the control stays marked as unsettled, and no control can be changed until you check it on the page.
4. Restore writes back the value recorded before your first change. "Restore all" restores the changed controls one at a time, with the same read-back.

The page answers only on the machine that runs the city: a phone or a second computer paired through the remote door is refused. The command line has the same verbs: `sprawling privacy status`, `inspect`, `apply`, `restore`, `restore-all` and `reconcile` ([Privacy.lean](../../Sprawling/app/spec/Privacy.lean)).

## Parts you can replace

This repository bundles nobody's key, pays for nothing, and proxies nothing. Everything that reaches outside is therefore an adapter you can swap, and this section says where each one lives.

### Provider intelligence — followed from upstreams

The city calls a provider with an API key, on the OpenAI-compatible face or the Anthropic-compatible face, and signs in to no subscription (`Sprawling/gateway/Spec.lean` §8-5). Which path a known host's API hangs under, and which face it answers on, is a fact the host table in `gateway::provider::preset` holds, each row citing its source. Where a vendor's own client states such a fact, it is followed from that client rather than copied: [`third-party.md`](../third-party.md) gives each upstream's licence, the path watched, the commit it is tracked to, and how to re-check.

| To do this | Change this |
|---|---|
| add or correct a known host | `gateway::provider::preset`, a table with data and no branches |
| attach a provider | the settings page: base URL, wire API, key |
| speak a third dialect | `gateway::dialect`, a pure two-way translation with the canonical shape in the middle |
| run a local model | the settings page: a loopback or private-network base URL and the chat face; `gateway::reach::proxy` takes such an address off the proxy, and it streams like any other |

**What you cannot move out**: credential custody. Configuration holds a `secret:realm/name` reference; the Vault resolves it only for authentication. Its platform-service probe can fall back to process memory, and credentials are plaintext in memory and at authorized provider or tool sinks. [SECURITY.md](../SECURITY.md) states the trust boundary; [credential custody](../../Sprawling/gateway/spec/Credential.lean) defines each backend and its lifetime.

### Outside applications — MCP, and Composio as one server among many

Mail, GitHub, Figma, Discord: writing an integration for each is a weekly chore unrelated to the problem here, so the whole class is outsourced over **MCP**. [Composio](https://composio.dev) is the first choice, and it is reached the way any other server is.

| To do this | Change this |
|---|---|
| give a building tools from a server | its `CONFIG.toml`: a `command` starts a child process, a `url` reaches a hosted server; the **MCP** page writes the same entries |
| point at a different provider of the same tools | the same URL field. Nothing else changes |
| add a transport | `agent_protocols::mcp::stdio`, `agent_protocols::mcp::http` and `agent_protocols::mcp::sse` are the three adapters behind `agent_protocols::mcp`'s `Outbound` seam |
| drive this city from an editor | `agent_protocols::acp` accepts an outside request as an ordinary dispatch |
| run another agent as a resident | the ACP page: an agent found on this machine, the bundled catalog, or a pasted command; each becomes an `[[agent]]` row in the city's `CONFIG.toml` once you consent ([integrations](../integrate/integrations.md)) |

A confidential building constructs none of them: data may enter and may not leave.

#### Documents as Markdown: `markitdown-mcp`

[MarkItDown](https://github.com/microsoft/markitdown) turns PDF, Word, Excel, PowerPoint, HTML and similar files into Markdown, which a model reads far more cheaply than the original bytes. It joins a building as one more stdio MCP server, so the kernel gains no converter and no dependency on Python: the server is a child process the building's configuration names, and removing the entry removes the tools.

Install it on the machine the city runs on with `pip install markitdown-mcp`, then add one entry to the building's `.sprawling/CONFIG.toml`:

```toml
[[mcp]]
label = "docs"
command = "markitdown-mcp"
```

A `command` entry is stdio by definition, so it carries no `transport` key, and the configuration refuses one. The server offers one tool, `convert_to_markdown(uri)`, which reaches a run as `docs_convert_to_markdown`. Its `uri` may be `file:`, `data:`, `http:` or `https:`, so the same tool that converts a file in the building also fetches a page from the network.

Three limits apply today, and each is a fact about the code rather than a choice this entry can change:

- A call that has not answered within `agent_protocols::mcp::EXTERNAL_CALL_PATIENCE` (60 s) is refused and the child is stopped. The deadline is the same for every server; `[[mcp]]` has no key to lengthen it for a slow conversion.
- One answer is at most `agent_protocols::mcp::MESSAGE_CEILING` (8 MiB), and an answer above it ends the connection.
- An answer whose text exceeds `runtime::CONNECTOR_CAP_BYTES` (16 KiB) goes through `runtime::pipeline::package`, the same step that shapes an `exec` result (`Sprawling/runtime/Spec.lean` §8-27-10). Plain text is stored whole and the model reads a window with the path it pages with `read`. Markdown is the exception, and it is what this server returns: the pipeline shortens a long Markdown document to its section outline and stores nothing, so the text it drops is not reachable from that call. Convert one document, or one part of one, per call.

**A confidential building starts no MCP server at all**, `markitdown-mcp` included, because the city cannot tell a server that only converts local files from one that also fetches URLs, and the tool itself accepts `https:`. Local conversion there goes through `exec` with the command-line converter on a file inside the building (`pip install markitdown`, then `markitdown report.pdf`): that result passes through the same `runtime::pipeline::package`. The same caveat as every `exec` applies: nothing yet stops a host command from reaching the network (`Sprawling/city/Spec.lean` §8-2, the execution points still missing), so this stays safe only while the converter is given local paths.

### The rest

| Part | Seam or surface | Note |
|---|---|---|
| confined exec | `runtime::tools::exec` | host processes under the building's arm (`copied_tree` / `native` / `container`); Python is the host interpreter |
| the client | the `sprawling-wire` crate | the wire is the whole API; a second client writes against it |
| the browser driver | `browser::port` | frames in, replies out; the shipped adapter speaks WebDriver BiDi |
| where views are stored | `accounting::views`, folded on `bin::serving::folding` and held in memory | delete the process and they rebuild from the Ledger, byte-identical |
