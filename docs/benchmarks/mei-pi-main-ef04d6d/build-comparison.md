# Mei startup diagnosis and long-task control

Mei 0.18.3 at `5123332fca7aa8a64703c4339e2890a64470dfb3` and Mei 0.19.1 at `ef04d6d964304b036a10e5d8c1b0afc4bbf268b1` ran on the same host. Both were built using Rust 1.100.0, locked dependencies and the release profile. The same loopback fixture used an explicit HTTP keep-alive header for both builds because the historical parser waits for EOF when it receives a length-delimited persistent HTTP/1.1 response without that header. After a warm-up sweep, 40 rounds alternated build order within each workload and shuffled workload cells with seed 271127. Each build passed 1,720 tasks.

[Build comparison CSV](build-comparison.csv) · [Version probe CSV](version-probe.csv) · [Full Mei–Pi long-task report](../mei-pi-main-ef04d6d-stress/report.html)

| Workload | Parallel | Tasks per build | First request P95, 0.18.3 (ms) | First request P95, main (ms) | Task P95, 0.18.3 (ms) | Task P95, main (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Short answer, automatic model | 1 | 40 | 2.07 | 8.69 | 2.49 | 9.14 |
| Short answer, automatic model | 8 | 320 | 8.07 | 23.27 | 10.38 | 29.50 |
| Short answer, explicit model | 1 | 40 | 1.74 | 7.77 | 2.06 | 8.31 |
| Short answer, explicit model | 8 | 320 | 8.15 | 18.29 | 10.10 | 19.87 |
| Short answer, explicit model and fixed system text | 1 | 40 | 1.89 | 1.81 | 3.17 | 2.11 |
| 1 MiB saved history | 8 | 320 | 47.25 | 59.76 | 56.89 | 82.43 |
| Three tools | 8 | 320 | 23.63 | 25.35 | 111.36 | 99.90 |
| 200 serial tools | 8 | 320 | 17.18 | 29.54 | 1,489.96 | 1,500.54 |

The short-answer median from launch to catalog request was 1.20 ms on 0.18.3 and 1.28 ms on main. From catalog request to the first Messages request it was 0.39 and 5.17 ms. The explicit-model setting removed catalog discovery and retained the gap. The fixed system text setting eliminated it.

## Tool version probes

The default system template expands tool version placeholders before sending the first Messages request. Mei starts the corresponding executable with `--version` and waits for it. This host supplied uv on the benchmark PATH, with Bun and Cargo unavailable. The trace showed the uv subprocess finishing before the Messages connection. [Default template](../../../Mei/src/MEI.md) · [Template expansion](../../../Mei/src/system_prompt.rs#L67) · [Version command](../../../Mei/src/doctor/toolchain.rs#L459)

The following comparison used main, an explicit model, the same template loaded from a file, and 40 interleaved short-answer pairs after warm-up. Replacing only version placeholders with the literal values kept the system prompt bytes identical at the fixture. Both variants emitted SHA-256 `795742a12b875ad7e55c0624af032ba3fd392ce01dfcc70bf840b4d71d0f94b7`.

| Template | Tasks | First request P50 (ms) | First request P95 (ms) |
| --- | ---: | ---: | ---: |
| version-literals | 40 | 1.50 | 2.23 |
| version-slots | 40 | 6.58 | 8.29 |

In the controlled 200-call workload at eight-way concurrency, the single-tool P95 pooled 64,000 tool round trips per build. It was 7.09 ms on 0.18.3 and 7.06 ms on main. These readings describe serial local tool use with a scripted model. The 1 MiB resume fixture uses a history without a saved system snapshot, so it exercises prompt assembly before the first request.

## Reproduce

Build both revisions with the pinned Rust toolchain and `cargo build --locked --release -p sprawling-mei --bin mei`. Put the release checkout in an ignored directory and keep its binary separate from the main build. Run from the current repository root with the same Python and uv versions as the [companion benchmark](README.md#reproduce).

```sh
round=docs/benchmarks/mei-pi-main-ef04d6d
git worktree add --detach target/mei-0183 5123332fca7aa8a64703c4339e2890a64470dfb3
cargo build --locked --release -p sprawling-mei --bin mei --manifest-path target/mei-0183/Cargo.toml
cargo build --locked --release -p sprawling-mei --bin mei
python3 -B "$round/compare_builds.py" \
  --release target/mei-0183/target/release/mei --main target/release/mei \
  --out target/build-comparison-rerun.csv
python3 -B "$round/probe_template.py" --mei target/release/mei \
  --out target/version-probe-rerun.csv --trace-dir target/version-trace
```

Nearest-rank percentile estimates use one-based rank `ceil(p × n)`. The probe script checks that the system prompt hashes match. The process trace uses `strace` and is collected separately from the timed pairs.

| Input or artifact | SHA-256 |
| --- | --- |
| 0.18.3 release build | `062cde07945befc2f19208a46d6be116cccf64a5b8dfaf9442312815aa4129db` |
| Main release build | `2ef1fd0070410f70764e1decd2d30a62660bce4a62ead1b912f1a336f24d7406` |
| Build comparison CSV | `0660aec3d5b729f25a770cc3fcfdce74ff00c77d21e870ccb93dcc68e6e9a778` |
| Version probe CSV | `ba8b2a9468ad212681abde9a849d5c54e2558aad9146b6af36991c53410a6316` |
