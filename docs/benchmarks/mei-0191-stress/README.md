# Mei and Pi serial-tool stress benchmark

This round measures P95 with 50, 100 and 200 consecutive tool calls per task at 1, 4 and 8 concurrent tasks. Mei 0.19.1 is built from main at `ef04d6d964304b036a10e5d8c1b0afc4bbf268b1`. Pi 1.8.0 is the npm `latest` release resolved for this run.

[Offline report](report.html) · [Task observations](results.csv) · [Tool round trips (gzip CSV)](tool-round-trips.csv.gz) · [Task exports](exports.json) · [P95 exports](p95.json) · [Manifest](manifest.json) · [Three-call rerun](../mei-0191/README.md)

## Measurement

Each job starts a fresh, headless process against the shared loopback Messages fixture. Each invocation reads the same 64 KiB file and returns a step-specific value derived from one byte. Both agents execute the same Python code. Mei reuses its guest and Pi runs each call through Bash. The fixture checks each result and checks the full transcript on the final request. A 50, 100 or 200-call job must issue exactly 51, 101 or 201 Messages requests and return the expected answer with the input file intact. The task deadline is 180 seconds. The fixture listens with a 128-connection backlog before any client starts.

After one warm-up sweep, 40 retained sweeps shuffle the nine cells with seed 271127 and alternate which agent starts. The machine and CLI settings are recorded with the [three-call rerun](../mei-0191/README.md#measurement). Task wall time includes process startup, tool calls, fixture work and process exit. A tool round trip starts immediately before the fixture writes its tool directive and ends when it has read the next Messages request body. The tool reading includes the client, tool, protocol and loopback costs in that interval.

The manifest identifies the exact measurement runners by revision and SHA-256. The replay runner applies its deadline from before process creation. It records skipped functional checks as missing when a task times out. All archived tasks completed within the declared deadline and passed all checks.

The nearest-rank **task P95** is calculated over completed, verified tasks within a cell. The nearest-rank **tool P95** pools all individual tool round trips from those same tasks, including each task's first call. The 95% percentile sensitivities resample whole interleaved rounds in circular four-round blocks with 10,000 draws. Both agents' cells use the same draws. The report shows the completed and attempted counts. A timed-out task is right-censored, and its spans remain in the raw trace. The results describe the measured configurations on this host. Difference-in-differences is unavailable.

## Reproduce

Build Mei and install the pinned Pi dependencies using the [companion round's commands](../mei-0191/README.md#reproduce). From the repository root, run the stress fixture into an empty directory.

```sh
round=docs/benchmarks/mei-0191-stress
python3 -B "$round/run.py" \
  --mei target/m19/target/release/mei --pi target/mei-pi/node_modules/.bin/pi \
  --revision ef04d6d964304b036a10e5d8c1b0afc4bbf268b1 --pi-version 1.8.0 \
  --out target/mei-pi/stress-rerun
```

The runner checks each tool result and final transcript as it measures. The following commands verify the committed CSV, trace, and reports in the benchmark directory. The fresh observations are under `target/mei-pi/stress-rerun`.

```sh
target/release/benchstat verify "$round"
python3 -B "$round/render.py" --check
```

<!-- benchstat:begin -->
## Generated benchmark analysis

The JSON export is the machine-readable authority for every number below. Unavailable analyses and deferred coverage remain explicit.

### Analysis provenance

- Analysis revision: `b783bfbeb9f6107d7d1192ae13e8704bd9ba0b62`
- Method version: `1`
- Estimator version: `benchstat 0.19.1 + whole-round sensitivity`
- Resamples: 10000
- Confidence: 0.95
- Alpha: 0.05
- Power: 0.8
- Bootstrap unit: `round`
- Seed: `271127`

Reproduce with `benchstat export <round> --write`, `benchstat verify <round>` and `benchstat report <round> --write` at the recorded analysis revision.

### Coverage

| Series | Status | Reason | Reopen when |
| --- | --- | --- | --- |
| startup | deferred | This matrix measures complete serial-tool tasks. | An independent headless startup workload records its readiness endpoint. |
| first_pairing | deferred | Headless clients use a preconfigured loopback endpoint. | An interactive pairing fixture reaches the first successful connection. |
| cold_boot_gui | deferred | The workload calls print mode. | A common interactive readiness endpoint is specified and instrumented. |
| local_tool | measured |  |  |
| request_latency | deferred | The tool trace records round trips without per-request model, tool and queue decomposition. | Both clients expose aligned per-request model, tool and queue endpoints. |
| task_wall | measured |  |  |
| task_requests | measured |  |  |
| task_tokens | deferred | The loopback provider emits synthetic token values. | Both clients use a shared live model with complete usage reporting. |
| task_outcomes | measured |  |  |
| session_memory | deferred | This matrix has no process memory barrier. | Phase-aligned memory is captured at a declared step in independent batches. |
| sustained_memory | deferred | This round samples one active PSS value per cohort. | A sustained fixture defines a common observation window and stores ordered samples. |
| real_model_capacity | deferred | The fixture returns deterministic responses without a live model. | The same live model is configured with matched loads and acceptance checks. |

### Claims

| Claim | Series | Status | Limitation |
| --- | --- | --- | --- |

### Quantitative cells

| Cell | n | Missing / censored | P50 (interval status) | P95 (interval status) | P99 (interval status) | P99 publishable | Drift | Shape (descriptive) |
| --- | ---: | --- | ---: | ---: | ---: | --- | --- | --- |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|8:tools-50\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|8:tools-50\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|8:tools-50\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-100\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-100\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-100\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-200\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-200\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-200\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|8:tools-50\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 62471294 [60736589, 63531161] (round_percentile_sensitivity) | 69938828 [67675955, 80983172] (round_percentile_sensitivity) | 80983172 [69906654, 80983172] (round_percentile_sensitivity) | false | 1 | dip=0.048053; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|8:tools-50\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 142828893 [140798269, 146776366] (round_percentile_sensitivity) | 244499298 [163270849, 521593892] (round_percentile_sensitivity) | 521693830 [203489190, 524044488] (round_percentile_sensitivity) | false | 1 | dip=0.025944; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|8:tools-50\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 270723907 [265227528, 274443872] (round_percentile_sensitivity) | 403630030 [304083108, 608891946] (round_percentile_sensitivity) | 614569731 [397328507, 617280193] (round_percentile_sensitivity) | false | 1 | dip=0.018229; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-100\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 106933956 [103044078, 108955435] (round_percentile_sensitivity) | 165040064 [129380676, 433566969] (round_percentile_sensitivity) | 433566969 [163587318, 433566969] (round_percentile_sensitivity) | false | 1 | dip=0.048033; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-100\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 283116876 [279873514, 290338187] (round_percentile_sensitivity) | 361980815 [306106615, 463910591] (round_percentile_sensitivity) | 470709174 [327577951, 479794189] (round_percentile_sensitivity) | false | 1 | dip=0.026378; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-100\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 575311178 [560555705, 636770734] (round_percentile_sensitivity) | 865349426 [816762390, 877882446] (round_percentile_sensitivity) | 885394076 [854401869, 893557315] (round_percentile_sensitivity) | false | 1 | dip=0.042584; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-200\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 208766659 [202256583, 219755882] (round_percentile_sensitivity) | 429976347 [379290935, 452357917] (round_percentile_sensitivity) | 452357917 [420983213, 452357917] (round_percentile_sensitivity) | false | 1 | dip=0.052891; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-200\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 673962010 [656484267, 739741091] (round_percentile_sensitivity) | 939932732 [899232068, 1086561462] (round_percentile_sensitivity) | 1096279881 [921760369, 1117012940] (round_percentile_sensitivity) | false | 1 | dip=0.062589; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-200\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 1412890617 [1376581380, 1470798380] (round_percentile_sensitivity) | 1786951798 [1674380818, 1831852263] (round_percentile_sensitivity) | 1837848706 [1723619511, 1842513891] (round_percentile_sensitivity) | false | 1 | dip=0.01773; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|8:tools-50\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|8:tools-50\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|8:tools-50\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | 51 [51, 51] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-100\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-100\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-100\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | 101 [101, 101] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-200\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-200\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-200\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | 201 [201, 201] (round_percentile_sensitivity) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|8:tools-50\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 1751345820 [1728799796, 1765409900] (round_percentile_sensitivity) | 2044184167 [1909680975, 2071376606] (round_percentile_sensitivity) | 2071376606 [1995546597, 2071376606] (round_percentile_sensitivity) | false | 1 | dip=0.052783; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|8:tools-50\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 2139177557 [2117784281, 2187829763] (round_percentile_sensitivity) | 2335850049 [2272723926, 2361717105] (round_percentile_sensitivity) | 2373837964 [2341192092, 2389785827] (round_percentile_sensitivity) | false | 1 | dip=0.020294; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|8:tools-50\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 4216253661 [4168729040, 4250662339] (round_percentile_sensitivity) | 4675607555 [4470190498, 4934942891] (round_percentile_sensitivity) | 4967940592 [4597192632, 5044951621] (round_percentile_sensitivity) | false | 1 | dip=0.011758; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-100\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 3257005181 [3085406341, 3376985636] (round_percentile_sensitivity) | 3804402427 [3542571410, 3977814869] (round_percentile_sensitivity) | 3977814869 [3679385386, 3977814869] (round_percentile_sensitivity) | false | 1 | dip=0.041435; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-100\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 3814784969 [3775474228, 3871496268] (round_percentile_sensitivity) | 4167068485 [4062366012, 4402977276] (round_percentile_sensitivity) | 4406569051 [4104812476, 4520361216] (round_percentile_sensitivity) | false | 1 | dip=0.027879; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-100\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 7394013412 [7340673113, 7477203330] (round_percentile_sensitivity) | 7930947631 [7715947584, 8033578154] (round_percentile_sensitivity) | 8059956812 [7891084881, 8070577447] (round_percentile_sensitivity) | false | 1 | dip=0.009551; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-200\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 5935253176 [5848410550, 6052497229] (round_percentile_sensitivity) | 6630390914 [6326469414, 7118767796] (round_percentile_sensitivity) | 7118767796 [6596126668, 7118767796] (round_percentile_sensitivity) | false | 1 | dip=0.047455; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-200\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 7288356216 [7199055703, 7408774011] (round_percentile_sensitivity) | 7962714357 [7515705137, 8280003651] (round_percentile_sensitivity) | 8322904074 [7854529435, 8390651040] (round_percentile_sensitivity) | false | 1 | dip=0.023362; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-200\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 14293972389 [14138259188, 14408070822] (round_percentile_sensitivity) | 15033936792 [14798578394, 15193202212] (round_percentile_sensitivity) | 15307952210 [15046089959, 15392679505] (round_percentile_sensitivity) | false | 1 | dip=0.015238; no pre-registered shape analysis |

### Outcome summaries

| Cell | Successes / eligible | Planned / attempted | Not attempted | Guard | Timeout | Infrastructure excluded | Interval status | Contrast |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|8:tools-50\|0:\|0:\|0:\|10:functional\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|8:tools-50\|0:\|0:\|0:\|17:normal_completion\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|8:tools-50\|0:\|0:\|0:\|8:contract\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|9:tools-100\|0:\|0:\|0:\|10:functional\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|9:tools-100\|0:\|0:\|0:\|17:normal_completion\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|9:tools-100\|0:\|0:\|0:\|8:contract\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|9:tools-200\|0:\|0:\|0:\|10:functional\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|9:tools-200\|0:\|0:\|0:\|17:normal_completion\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_outcomes\|9:tools-200\|0:\|0:\|0:\|8:contract\|5:ratio\|15:CLOCK_MONOTONIC\|17:persistent Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|8:tools-50\|0:\|0:\|0:\|10:functional\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|8:tools-50\|0:\|0:\|0:\|17:normal_completion\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|8:tools-50\|0:\|0:\|0:\|8:contract\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|9:tools-100\|0:\|0:\|0:\|10:functional\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|9:tools-100\|0:\|0:\|0:\|17:normal_completion\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|9:tools-100\|0:\|0:\|0:\|8:contract\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|9:tools-200\|0:\|0:\|0:\|10:functional\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|9:tools-200\|0:\|0:\|0:\|17:normal_completion\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_outcomes\|9:tools-200\|0:\|0:\|0:\|8:contract\|5:ratio\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 520 / 520 | 520 / 520 | 0 | 0 | 0 | 0 | unavailable | unavailable [unavailable, unavailable] (unavailable) |

### Task wall decompositions

3120 attempts have no complete request-span decomposition.

| Attempt | Wall (s) | Covered (s) | Uncovered (s) | Overlap (s) | Status |
| --- | ---: | ---: | ---: | ---: | --- |

### Memory fits

| Cell | Slope | Intercept | R² | Slope interval |
| --- | ---: | ---: | ---: | --- |

Memory sizing (target, achieved half-width and precision status):

<!-- benchstat:end -->
