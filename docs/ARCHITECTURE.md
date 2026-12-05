# Sprawling architecture

<a name="architecture--sprawling"></a>

## 1 What runs

The city serves RefRain from assets embedded in the Sprawling binary. The assembly root connects storage, accounting, runtime and wire. The generated crate table maps a responsibility to its package and specification. [Assembly](../Sprawling/app/src/assembly.rs) · [RefRain](../RefRain/README.md) · [Crate table](../Sprawling/README.md#the-packages)

## 2 The stack, and what each choice costs

Mei can run independently as a headless worker. Calyx provides the terminal interface. Kasanagi coordinates project collaborators across devices. Their release and integration surfaces are documented in their own guides. [Mei](../Mei/README.md) · [Calyx](../Calyx/README.md) · [Kasanagi](../Kasanagi/README.md)

Safe Rust owns the domain rules. A Zig performance leaf needs a measured production hot spot, a tuned safe Rust baseline on the same harness, and a margin after the FFI call on every release target. A platform leaf is eligible when the alternative requires unsafe Rust. In either case, pass whole buffers across the boundary, pin and check the toolchain, and exercise the leaf in ReleaseSafe with fuzzing and property-based equivalence against a Rust reference. A platform leaf also names its extern calls and proves its boundary properties in Lean. The Calyx renderer and shell have separate design decisions. [Desktop FFI](../Sprawling/desktop/ffi/Spec.lean) · [Calyx renderer](../Calyx/ffi/Spec.lean) · [Calyx shell](../Calyx/Spec.lean)

## 3 The units and the dependency law

`[topology.crates]` lists the allowed product-crate dependencies. The dependency gate checks normal and build dependencies against that list, and the specification gate uses it for cross-crate Lean imports. `[topology.directions]` records which paths selected production modules may not name. [Topology and module ownership](../architecture.toml)

The [crate graph](#131-the-crates) is generated from that topology. The [assembly root](../Sprawling/app/src/assembly.rs) chooses the concrete ports for the binary. The [simulator](../Tools/citysim/Spec.lean) drives the same turn machine with scripted ports from outside the product graph.

## 4 Seams

The `seams` array under `[topology]` identifies the files that may expose a public trait. Registering a seam is a design decision. Identify the two implementations and the behaviour both must provide. A crate can also keep an internal seam, such as storage's crate-private `Vfs`. [Seam registry](../architecture.toml) · [Dependency gate](../Tools/xtask/src/depmap.rs) · [Storage Vfs](../Sprawling/storage/spec/Vfs.lean)

## 5 One dispatch, end to end

1. The client sends `Command::Dispatch` to the [wire server](../Sprawling/wire/spec/Server.lean).
2. The server applies [reception rules](../Sprawling/wire/spec/Reception.lean) before admitting the command.
3. Accounting [agrees to work](../Sprawling/accounting/src/worker/dispatching.rs) before opening the dispatch's room, its first write.
4. The [worker](../Sprawling/accounting/src/worker/driving.rs) records `run_started` before driving the run. External effects under the city's control have a durable intent first. Pure reads may execute before their intent is durable. [Turn durability](../Sprawling/runtime/spec/Turn/Durability.lean)

The client's queries read [projections](../Sprawling/accounting/src/views.rs) of that history.

### When it does not go through

Recovery depends on which effects were recorded when the turn stopped. The recovery contract describes the restart boundary. [Turn recovery](../Sprawling/runtime/spec/Turn/Recovery.lean)

## 6 On disk

City configuration and working documents live alongside the durable ledger. Use the storage specification for persistence guarantees and the operating guide for moving an existing city. [Storage](../Sprawling/storage/Spec.lean) · [Operating guide](operate/operating.md)

## 7 The wire

The wire is the boundary for an independently implemented client. The wire reference describes protocol frames, client entry points and where to look up CLI exit codes. Consult the owning server or remote-access contract before changing bind, credential or pairing behaviour. [Wire reference](wire.md) · [Server contract](../Sprawling/wire/spec/Server.lean) · [Remote access](../Sprawling/remote_access/Spec.lean) · [Threat model](../threat-model.md)

## 8 Where to change what

Search the module map by module name to find its owner, file and specification anchor. Use the generated crate table when starting from a package or responsibility. [Crate table](../Sprawling/README.md#the-packages) [Module map](../architecture.toml)

## 9 Seven shapes

Use the module's shape to find its design constraint.

- **Decision** takes explicit inputs and returns an exhaustive outcome without I/O, time reads or global state.
- **Value** enforces invariants at construction, with private fields and no setters.
- **Port** declares a seam and its conformance contract.
- **Adapter** implements a port without owning policy.
- **Typestate** enforces phase changes through types and prevents returning to a previous phase.
- **Data** has no branches. Editing it changes behaviour.
- **Projection** folds recorded events into a reproducible view.

### Making illegal states unrepresentable

For an interface change, identify where an unchecked input becomes a value that the domain can trust. [Kernel specification](../Sprawling/kernel/Spec.lean)

### LLM First: mechanism from the city, method from the model

The city owns permissions, scheduling and durable evidence. A resident chooses how to do the work within those limits. [Runtime specification](../Sprawling/runtime/Spec.lean)

## 10 Determinism and hardening

The simulator runs the turn machine with a virtual clock, scripted inputs and no random source. Replay reads recorded external outcomes. To change an input, trace it from its production source through the replay consumer. [Runtime](../Sprawling/runtime/Spec.lean) · [Accounting](../Sprawling/accounting/Spec.lean)

1. Decision paths use explicit iteration order. A benchmarked alternative to ordered collections needs explicit sorting and a decision in the owning specification.
2. Pass time as an input from the assembly boundary.
3. Keep thread starts and lifetimes at their owning boundary. See [Thread ownership](#thread-ownership).
4. Keep random sources out of decision paths. Use OS entropy for values that must be unpredictable and for client command keys.
5. Parallel work is accounted serially in sequence order.
6. Ledger payloads use integers, timestamps are integer milliseconds, and fields use declaration order.
7. Derive a run's outward-action key from its run, sequence and normalised action. A client mints a command key once and reuses it on retry. [Idempotency keys](../Sprawling/kernel/spec/Idem.lean)

### Thread ownership

Library threads are bounded by the work they serve. Owner paths are [gateway stream](../Sprawling/gateway/src/endpoint/stream.rs), [MCP and harness stdio](../Sprawling/agent_protocols/src/mcp/reading.rs), [MCP SSE](../Sprawling/agent_protocols/src/mcp/sse.rs), [tool waves](../Sprawling/runtime/src/turn/wave/reorder.rs), [speculative reads](../Sprawling/runtime/src/turn/speculation.rs), [run lanes](../Sprawling/accounting/src/worker/pool.rs), [provider errands](../Sprawling/accounting/src/worker/errand.rs), [chain audit](../Sprawling/storage/src/chain_audit/wave.rs) and [Windows recording](../Sprawling/desktop/src/platform/windows/record/sink.rs). A run lane can outlive its delivered result to replenish the spare worktree. [Run lane lifetime](../Sprawling/app/spec/Supervising.lean)

Application owners include [accounting and endpoint warm-ups](../Sprawling/app/src/assembly/attending.rs), [view folding](../Sprawling/app/src/serving/folding.rs), [background chain audit](../Sprawling/app/src/assembly/chain_watch.rs), [public listener tasks](../Sprawling/app/src/outside/listener.rs) and [privacy operations](../Sprawling/app/spec/Privacy/Service.lean).

### Names, aliases and pins

A path selects a location. A pin identifies what an approval or evidence applies to. Verify it at the boundary that owns it and report drift before advancing approval. A document version covers the file bytes, an agent's launch digest covers its program spelling, arguments and environment, and pairing retains the verified public key for later signature checks. A derived evidence record can be rebuilt without changing the scope of the approval. [Document versions](../Sprawling/documents/Spec.lean) · [Agent protocols](../Sprawling/agent_protocols/Spec.lean) · [Remote pairing](../Sprawling/remote_access/Spec.lean)

Each filesystem operation owns its alias handling. Workspace document access and storage write targets refuse symbolic links, junctions and hard links. Model-chosen reads judge the resolved address and check the opened file. A confinement copy can follow a source link to copy bytes into its own tree. Consult the owning contract before adding a door or changing its alias handling. [Workspace access](../Sprawling/app/spec/Assembly/Workspace.lean) · [Storage write targets](../Sprawling/storage/spec/Alias.lean) · [Chosen reads](../Sprawling/runtime/spec/Tools/ChosenPath.lean) · [Confinement copies](../Sprawling/runtime/spec/Tools/Exec.lean)

### CPU placement

Timing measurements depend on the machine class. Performance records include the measurement recipe and the conditions under which a reading applies. [Performance guide](maintain/performance.md)

## 11 How this is verified, and what it costs

Run `cargo xtask proof --list` to list the runnable Kani harnesses. The proof gate checks harness identities against the [coverage registry](../Tools/xtask/proofs.toml). [Verification](maintain/verification.md)

Use conformance tests to compare adapters through their shared port. The [browser specification](../Sprawling/browser/Spec.lean) D1 records the evidence gap for BiDi transport. The [citysim specification](../Tools/citysim/Spec.lean) §16 lists byte-replay scenarios and D22 identifies the production dispatch scenario and its current assertions. The [fuzz targets](../Tools/fuzz/README.md) exercise parsers. The [Lean adversary](../Tools/adversary/README.md) drives the built binary on its own workflow.

### Specifications in Lean

A crate's `Spec.lean` is its entry. Its `spec/` parts are named after the modules they describe, using UpperCamelCase path components. For example, `storage::jsonl::barrier` lives in [Jsonl/Barrier.lean](../Sprawling/storage/spec/Jsonl/Barrier.lean). Model files and the source they govern cite each other. The [specification skill](../Sprawling/city/skills/sdd/SKILL.md) defines the section skeleton. A decision opens a module documentation comment with `D<n>` next to what it governs and records the evidence that would reopen it.

The root [Lake configuration](../lakefile.toml) loads each entry into `Spec` with `<dir>.Spec` and adds `<dir>.spec.+` when it has parts. `just models` builds that library, including the client's and the adversary's specifications. The adversary implementation has separate Lake targets. Its sources import the checker library and the toolchain, and its specification imports the toolchain and its own parts.

The source gates read Lean as text. They recognise import lines, constructor declarations and equation arms, with one constructor or arm per line where a Rust correspondence is checked. Keep the same name on each side of a checked correspondence. The [xtask specification](../Tools/xtask/Spec.lean) §§8-42–8-43 explains the accepted forms, import rules and the one-effective-specification check.

### The performance register

The register stores budgets, machine classes, measurements and the status of each reading. [Performance register](../Tools/xtask/budgets.toml)

## 12 Changing this document

Edit topology, module ownership and specification anchors in the module map. The architecture guide gives readers an entry point for decisions that cross those boundaries.

## 13 Diagrams

### 13.1 The crates

<!-- xtask:begin crate_graph -->
```mermaid
flowchart TD
    accounting --> agent_protocols
    accounting --> city
    accounting --> collab
    accounting --> documents
    accounting --> gateway
    accounting --> kernel
    accounting --> runtime
    accounting --> storage
    accounting --> wire
    agent_protocols --> child
    agent_protocols --> gateway
    agent_protocols --> kernel
    browser --> kernel
    calyx --> accounting
    calyx --> child
    calyx --> console_ffi
    calyx --> kernel
    calyx --> wire
    child
    city --> kernel
    collab --> kernel
    collab --> storage
    console_ffi
    desktop --> agent_protocols
    desktop --> child
    desktop --> desktop_ffi
    desktop --> kernel
    desktop_ffi --> child
    documents --> kernel
    gateway --> child
    gateway --> kernel
    kasanagi
    kernel
    mei
    remote_access --> kernel
    runtime --> child
    runtime --> desktop_ffi
    runtime --> gateway
    runtime --> kernel
    runtime --> storage
    sprawling --> accounting
    sprawling --> agent_protocols
    sprawling --> browser
    sprawling --> calyx
    sprawling --> child
    sprawling --> city
    sprawling --> collab
    sprawling --> desktop
    sprawling --> desktop_ffi
    sprawling --> gateway
    sprawling --> kernel
    sprawling --> remote_access
    sprawling --> runtime
    sprawling --> storage
    sprawling --> wire
    storage --> child
    storage --> kernel
    wire --> documents
    wire --> kernel
```
<!-- xtask:end -->


### 13.2 One dispatch, end to end

[Dispatch flow](#5-one-dispatch-end-to-end) · [Worker assembly](../Sprawling/app/spec/Accounting/Worker.lean)

### 13.3 A turn, and where a cancel is heard

[Turn and cancellation contract](../Sprawling/runtime/spec/Turn.lean) · [Watchdog](../Sprawling/runtime/spec/Watchdog.lean)

### 13.4 The accounting thread

[Accounting worker](../Sprawling/accounting/spec/Worker.lean) · [Event attendance](../Sprawling/accounting/spec/Worker/Attend.lean)

### 13.5 Opening a city

[Assembly and startup](../Sprawling/app/spec/Assembly.lean) · [Listening and opening the writer](../Sprawling/app/spec/Assembly/Listening.lean)

### 13.6 A streaming turn

[Model protocol](../Sprawling/kernel/spec/Model.lean) · [Turn contract](../Sprawling/runtime/spec/Turn.lean)

### 13.7 A run's life

[Run contract](../Sprawling/runtime/spec/Run.lean) · [Turn recovery](../Sprawling/runtime/spec/Turn/Recovery.lean)

### 13.8 The client's fold

[Client projection](../RefRain/src/core/belief/fold.ts) · [Client specification](../RefRain/Spec.lean)
