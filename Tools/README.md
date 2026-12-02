# Tools

[简体中文](README.zh-CN.md) · [Project home](../README.md)

A maintainer’s workbench: list the gates CI uses, replay a deterministic scenario, read benchmark evidence, or package a release without shipping the development tools themselves.

These directories under `Tools/` hold what checks, simulates, fuzzes, attacks and analyzes the product. None of it enters a release build: no tool is a dependency of the `sprawling` binary, and the release archive carries only the entries the table `ARCHIVE` in `Tools/xtask/src/package/contents.rs` names. The `artifact` gate holds the first half, by refusing test scaffolding inside the binary.

A tool useful across tasks lives in the crate that owns the operation, with the tests and documentation of that crate; a one-off experiment stays out of the shipped tree, and no crate exists only to share a helper.

| Directory | What it is |
|---|---|
| [`Tools/xtask/`](./xtask/) | The machine gates and the build and release commands, run as `cargo xtask <command>`. `cargo xtask gates --list` prints every gate; [`Spec.lean`](./xtask/Spec.lean) says what each one judges. |
| [`Tools/citysim/`](./citysim/) | Fixed scenario scripts on a counted clock, with no random source, so a failure replays byte for byte from its scenario; and the benches that time the product. |
| [`Tools/benchstat/`](./benchstat/) | The benchmark analyzer for the rounds under [`docs/benchmarks/`](../docs/benchmarks/README.md): it validates a round's manifest and observations, publishes the canonical `exports.json`, renders the report's generated section from it, and verifies both byte for byte. The Cargo package is published as `sprawling-benchstat`, but depends on no product crate and enters neither the product binary nor its release archive. |
| [`Tools/fuzz/`](./fuzz/) | The cargo-fuzz targets for address, locator, Ledger tail, wire frame, configuration and MCP output parsers. The source graph checks the target files. The nightly workflow builds and runs this standalone workspace. |
| [`Tools/adversary/`](./adversary/) | A black-box checker in Lean that starts the built binary and attacks it through the wire from outside; it is never a gate. What a Rust module must hold is specified under its crate's `spec/` and proved by `just models`. The checker is two targets of the Lean package at the repository root, whose `lean-toolchain` the product binary also embeds, which is why the pin lives at the repository root. |
| [`Tools/fixtures/`](./fixtures/) | Data whose bytes are the assertion: `address.jsonl`, the address spellings with their verdicts, read by the kernel's tests and the client's; `golden-p0` and `golden-s1`, ledgers that citysim rebuilds byte for byte; `ledger-ahead`, a ledger from a newer version that storage must refuse; `remote-handshake`, the vectors and the one-way fixture the browser's remote door must reproduce, written by the `remote_access` tests and read by them and the client's (section 8-12 of `Sprawling/remote_access/Spec.lean`). Regenerate a golden ledger by running its citysim test with `GOLDEN_WRITE=1`, and `remote-handshake` by running the `remote_access` tests named `vector` or `fixture` the same way, not by editing either. |

## Quick start

From the repository root:

```sh
cargo xtask gates --list
cargo test --locked -p xtask
just --list
```

The [verification guide](../docs/maintain/verification.md) explains how to choose checks for a change. The [machine gate reference](../docs/gates.md) describes the guarantees the gates enforce. For each tool's interface and fixtures, start with the README linked above.

Most of the commands that run these tools are recipes in the root `justfile`, and `just --list` prints them with what each one does. `benchstat` has no recipe of its own: [`Tools/benchstat/README.md`](./benchstat/README.md) names its build and analysis commands.

## Check, replay and package

| Task | Command or guide |
|---|---|
| Judge a change | Run `just verify-sources --base <base>` from the repository root to select affected source checks. A complete source run uses `just verify-sources --full --scope-base <base>`. [Verification tiers](../docs/maintain/verification.md) |
| Replay a scenario | Use the `citysim` scenario or fixture named by the test. For throughput, choose a `TP1` workload explicitly and read the recorded outputs. [Scenario and load commands](./citysim/README.md) |
| Verify a benchmark round | Build `sprawling-benchstat` and run `benchstat verify docs/benchmarks/<round>`. [Round layout and commands](./benchstat/README.md) |
| Build release candidates | `just package` builds and archives Sprawling. `just dist-mei` builds the Mei and Calyx binaries. The [release workflow](../.github/workflows/release.yml) publishes the verified artifacts from a dated release tag. [Kasanagi candidate and registry checks](../docs/maintain/kasanagi-release.md) |
