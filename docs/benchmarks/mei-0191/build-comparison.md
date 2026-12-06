# Mei startup diagnosis and long-task control

Mei 0.18.3 at `5123332fca7aa8a64703c4339e2890a64470dfb3` and Mei 0.19.1 at `ef04d6d964304b036a10e5d8c1b0afc4bbf268b1` ran on the same host. Both were built using Rust 1.100.0, locked dependencies and the release profile. The same loopback fixture used an explicit HTTP keep-alive header for both builds because the historical parser waits for EOF when it receives a length-delimited persistent HTTP/1.1 response without that header. After a warm-up sweep, 40 rounds alternated build order within each workload and shuffled workload cells with seed 271127. The fixture listens with a 128-connection backlog. Each build passed 1,720 tasks.

[Build comparison CSV](build-comparison.csv) · [Version probe CSV](version-probe.csv) · [Full Mei–Pi long-task report](../mei-0191-stress/report.html)

<!-- comparison:build-rows:begin -->
| Workload | Parallel | Tasks per build | First request P95, 0.18.3 (ms) | First request P95, main (ms) | Task P95, 0.18.3 (ms) | Task P95, main (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Short answer, automatic model | 1 | 40 | 1.90 | 9.58 | 2.93 | 10.00 |
| Short answer, automatic model | 8 | 320 | 7.25 | 18.22 | 8.41 | 19.21 |
| Short answer, explicit model | 1 | 40 | 1.80 | 7.81 | 2.27 | 8.19 |
| Short answer, explicit model | 8 | 320 | 6.13 | 16.36 | 6.86 | 17.22 |
| Short answer, explicit model and fixed system text | 1 | 40 | 1.83 | 1.79 | 2.14 | 2.19 |
| 1 MiB saved history | 8 | 320 | 42.34 | 51.35 | 52.82 | 65.60 |
| Three tools | 8 | 320 | 13.13 | 24.43 | 77.49 | 87.21 |
| 200 serial tools | 8 | 320 | 14.46 | 22.98 | 1,464.42 | 1,439.05 |
<!-- comparison:build-rows:end -->

<!-- comparison:catalog:begin -->
The short-answer median from launch to catalog request was 1.16 ms on 0.18.3 and 1.17 ms on main. From catalog request to the first Messages request it was 0.42 and 5.09 ms.
<!-- comparison:catalog:end -->

The explicit-model setting removed catalog discovery and retained the gap. The fixed system text setting eliminated it.

## Tool version probes

The default system template expands tool version placeholders before sending the first Messages request. Mei starts the corresponding executable with `--version` and waits for it. This host supplied uv on the benchmark PATH, with Bun and Cargo unavailable. The trace showed the uv subprocess finishing before the Messages connection. [Default template](../../../Mei/src/MEI.md) · [Template expansion](../../../Mei/src/system_prompt.rs#L67) · [Version command](../../../Mei/src/doctor/toolchain.rs#L459)

The following comparison used main, an explicit model, the same template loaded from a file, and 40 interleaved short-answer pairs after warm-up. Replacing only version placeholders with the literal values kept the system prompt bytes identical at the fixture.

<!-- comparison:system-hash:begin -->
Both variants emitted SHA-256 `795742a12b875ad7e55c0624af032ba3fd392ce01dfcc70bf840b4d71d0f94b7`.
<!-- comparison:system-hash:end -->

<!-- comparison:probe-rows:begin -->
| Template | Tasks | First request P50 (ms) | First request P95 (ms) |
| --- | ---: | ---: | ---: |
| version-literals | 40 | 1.37 | 1.63 |
| version-slots | 40 | 5.93 | 6.83 |
<!-- comparison:probe-rows:end -->

<!-- comparison:tools:begin -->
In the controlled 200-call workload at eight-way concurrency, the single-tool P95 was 9.64 ms on 0.18.3 (64,000 round trips) and 9.28 ms on main (64,000 round trips).
<!-- comparison:tools:end -->

These readings describe serial local tool use with a scripted model. The 1 MiB resume fixture uses a history without a saved system snapshot, so it exercises prompt assembly before the first request.

## Reproduce

Build both revisions with the pinned Rust toolchain and `cargo build --locked --release -p sprawling-mei --bin mei`. Put the release checkout in an ignored directory and keep its binary separate from the main build. Run from the current repository root with the same Python and uv versions as the [companion benchmark](README.md#reproduce).

```sh
round=docs/benchmarks/mei-0191
old=target/m18
main=target/m19
git worktree add --detach "$old" 5123332fca7aa8a64703c4339e2890a64470dfb3
git worktree add --detach "$main" ef04d6d964304b036a10e5d8c1b0afc4bbf268b1
(cd "$old" && cargo build --locked --release -p sprawling-mei)
(cd "$main" && cargo build --locked --release -p sprawling-mei)
python3 -B "$round/compare_builds.py" \
  --release "$old"/target/release/mei --main "$main"/target/release/mei \
  --out target/build-comparison-rerun.csv
python3 -B "$round/probe_template.py" --mei "$main"/target/release/mei \
  --template "$main"/Mei/src/MEI.md \
  --out target/version-probe-rerun.csv --trace-dir target/version-trace
```

Recompute the published statistics and check the report against the archived CSVs. Omit `--check` to regenerate the derived sections.

```sh
python3 -B docs/benchmarks/mei-0191/render_comparison.py --check
```

Nearest-rank percentile estimates use one-based rank `ceil(p × n)`. The probe script checks that the system prompt hashes match. The process trace uses `strace` and is collected separately from the timed pairs.

| Input or artifact | SHA-256 |
| --- | --- |
| 0.18.3 release build | `062cde07945befc2f19208a46d6be116cccf64a5b8dfaf9442312815aa4129db` |
| Main release build | `2ef1fd0070410f70764e1decd2d30a62660bce4a62ead1b912f1a336f24d7406` |

<!-- comparison:csv-hashes:begin -->
| Artifact | SHA-256 |
| --- | --- |
| Build comparison CSV | `4d35e28c78fb2209ce77d1c38bb32f1f1b3537654ba95469443ff773c4e31afa` |
| Version probe CSV | `2aa7de60f6a01866a082fbd8230bbb68d7faa4136f81efb11fde1f91c8aebe78` |
<!-- comparison:csv-hashes:end -->
