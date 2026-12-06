# Mei and Pi serial-tool stress benchmark

This round measures P95 with 50, 100 and 200 consecutive tool calls per task at 1, 4 and 8 concurrent tasks. Mei 0.19.1 is built from main at `ef04d6d964304b036a10e5d8c1b0afc4bbf268b1`. Pi 1.8.0 is the npm `latest` release resolved for this run.

[Offline report](report.html) · [Task observations](results.csv) · [Tool round trips (gzip CSV)](tool-round-trips.csv.gz) · [Task exports](exports.json) · [P95 exports](p95.json) · [Manifest](manifest.json) · [Three-call rerun](../mei-pi-main-ef04d6d/README.md)

## Measurement

Each job starts a fresh, headless process against the shared loopback Messages fixture. Each invocation reads the same 64 KiB file and returns a step-specific value derived from one byte. Both agents execute the same Python code. Mei reuses its guest and Pi runs each call through Bash. The fixture checks each result and checks the full transcript on the final request. A 50, 100 or 200-call job must issue exactly 51, 101 or 201 Messages requests and return the expected answer with the input file intact. The task deadline is 180 seconds.

After one warm-up sweep, 40 retained sweeps shuffle the nine cells with seed 271127 and alternate which agent starts. The machine and CLI settings are recorded with the [three-call rerun](../mei-pi-main-ef04d6d/README.md#measurement). Task wall time includes process startup, tool calls, fixture work and process exit. A tool round trip starts immediately before the fixture writes its tool directive and ends when it has read the next Messages request body. The tool reading includes the client, tool, protocol and loopback costs in that interval.

The nearest-rank **task P95** is calculated over completed, verified tasks within a cell. The nearest-rank **tool P95** pools all individual tool round trips from those same tasks, including each task's first call. The 95% percentile sensitivities resample whole interleaved rounds in circular four-round blocks with 10,000 draws. Both agents' cells use the same draws. The report shows the completed and attempted counts. A timed-out task is right-censored, and its spans remain in the raw trace. The results describe the measured configurations on this host. Difference-in-differences is unavailable.

## Reproduce

Build Mei and install the pinned Pi dependencies using the [companion round's commands](../mei-pi-main-ef04d6d/README.md#reproduce). From the repository root, run the stress fixture into an empty directory.

```sh
round=docs/benchmarks/mei-pi-main-ef04d6d-stress
python3 -B "$round/run.py" \
  --mei target/release/mei --pi target/mei-pi/node_modules/.bin/pi \
  --revision ef04d6d964304b036a10e5d8c1b0afc4bbf268b1 --pi-version 1.8.0 \
  --out target/mei-pi/stress-rerun

target/release/benchstat verify "$round"
python3 -B "$round/render.py" --check
```

<!-- benchstat:begin -->
## Generated benchmark analysis

The JSON export is the machine-readable authority for every number below. Unavailable analyses and deferred coverage remain explicit.

### Analysis provenance

- Analysis revision: `ef04d6d964304b036a10e5d8c1b0afc4bbf268b1`
- Method version: `1`
- Estimator version: `benchstat 0.19.1`
- Resamples: 10000
- Confidence: 0.95
- Alpha: 0.05
- Power: 0.8
- Bootstrap unit: `cohort`
- Seed: `271127`

Reproduce with `benchstat export <round> --write`, `benchstat verify <round>` and `benchstat report <round> --write` at the recorded analysis revision.

### Coverage

| Series | Status | Reason | Reopen when |
| --- | --- | --- | --- |
| startup | deferred | This matrix measures complete serial-tool tasks. | An independent headless startup workload records its readiness endpoint. |
| first_pairing | deferred | Headless clients use a preconfigured loopback endpoint. | An interactive pairing fixture reaches the first successful connection. |
| cold_boot_gui | deferred | The workload calls print mode. | A common interactive readiness endpoint is specified and instrumented. |
| local_tool | measured |  |  |
| request_latency | measured |  |  |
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
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|8:tools-50\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 51 (percentile_fallback) | 51 (percentile_fallback) | 51 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|8:tools-50\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 51 (percentile_fallback) | 51 (percentile_fallback) | 51 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|8:tools-50\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 51 (percentile_fallback) | 51 (percentile_fallback) | 51 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-100\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 101 (percentile_fallback) | 101 (percentile_fallback) | 101 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-100\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 101 (percentile_fallback) | 101 (percentile_fallback) | 101 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-100\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 101 (percentile_fallback) | 101 (percentile_fallback) | 101 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-200\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 201 (percentile_fallback) | 201 (percentile_fallback) | 201 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-200\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 201 (percentile_fallback) | 201 (percentile_fallback) | 201 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|13:task_requests\|9:tools-200\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 201 (percentile_fallback) | 201 (percentile_fallback) | 201 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|8:tools-50\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 66644146 [66644146, 66644146] (bca) | 154659477 [154659477, 154659477] (bca) | 287893298 [287893298, 287893298] (bca) | false | 1 | dip=0.044141; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|8:tools-50\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 142494398 [141155725, 143582341] (bca) | 175330136 [172795191, 175330136] (bca) | 316527063 [312577121, 318804506] (bca) | false | 1 | dip=0.025119; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|8:tools-50\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 235400897 [231462684, 239327425] (bca) | 1172269451 [1167658312, 1185415619] (bca) | 1217523204 [1201344901, 1282012235] (bca) | true | 1 | dip=0.088634; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-100\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 102584257 [102584257, 102584257] (bca) | 119978522 [119978522, 119978522] (bca) | 132735325 [132735325, 132735325] (bca) | false | 1 | dip=0.034479; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-100\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 292148844 [289847079, 293621557] (bca) | 452967271 [442392561, 454056267] (bca) | 502919933 [486897032, 504558611] (bca) | false | 1 | dip=0.016155; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-100\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 476282987 [467372221, 482868843] (bca) | 1273154634 [1253318619, 1290978199] (bca) | 1365316588 [1310145833, 1444645791] (bca) | true | 1 | dip=0.078375; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-200\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 40 | none | 209577495 [209577495, 209577495] (bca) | 380061465 [380061465, 380061465] (bca) | 459588400 [459588400, 459588400] (bca) | false | 1 | dip=0.038425; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-200\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 160 | none | 678146291 [675999740, 680043628] (bca) | 934070186 [928983790, 939680130] (bca) | 946680504 [940871090, 1011065110] (bca) | false | 1 | dip=0.023016; no pre-registered shape analysis |
| 40:ef04d6d964304b036a10e5d8c1b0afc4bbf268b1\|8:observed\|3:Mei\|9:task_wall\|9:tools-200\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|17:persistent Python | 320 | none | 1137978603 [1115227512, 1157593968] (bca) | 1779942114 [1731174140, 2218799189] (bca) | 2415736605 [2397070414, 2458081509] (bca) | true | 1 | dip=0.025404; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|8:tools-50\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 51 (percentile_fallback) | 51 (percentile_fallback) | 51 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|8:tools-50\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 51 (percentile_fallback) | 51 (percentile_fallback) | 51 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|8:tools-50\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 51 (percentile_fallback) | 51 (percentile_fallback) | 51 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-100\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 101 (percentile_fallback) | 101 (percentile_fallback) | 101 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-100\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 101 (percentile_fallback) | 101 (percentile_fallback) | 101 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-100\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 101 (percentile_fallback) | 101 (percentile_fallback) | 101 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-200\|10:parallel-1\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 201 (percentile_fallback) | 201 (percentile_fallback) | 201 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-200\|10:parallel-4\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 201 (percentile_fallback) | 201 (percentile_fallback) | 201 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|13:task_requests\|9:tools-200\|10:parallel-8\|0:\|0:\|8:requests\|8:requests\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 201 (percentile_fallback) | 201 (percentile_fallback) | 201 (percentile_fallback) | false | 1 | dip=0; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|8:tools-50\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 1723026278 [1723026278, 1723026278] (bca) | 1943626492 [1943626492, 1943626492] (bca) | 2115411080 [2115411080, 2115411080] (bca) | false | 1 | dip=0.042625; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|8:tools-50\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 2173723762 [2167686839, 2180108493] (bca) | 2442950017 [2430557302, 2451679069] (bca) | 2596184697 [2539693464, 2632127976] (bca) | false | 1 | dip=0.017722; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|8:tools-50\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 4276116524 [4260768139, 4291386897] (bca) | 4650455381 [4618564490, 4682917628] (bca) | 4836066101 [4788596169, 4875777379] (bca) | true | 1 | dip=0.01016; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-100\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 3170131426 [3170131426, 3170131426] (bca) | 3560890779 [3560890779, 3560890779] (bca) | 3689039205 [3689039205, 3689039205] (bca) | false | 1 | dip=0.040564; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-100\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 3868822344 [3848644614, 3883989068] (bca) | 4126562128 [4083336339, 4167680771] (bca) | 4309099559 [4182129512, 4311035656] (bca) | false | 1 | dip=0.035818; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-100\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 7543871201 [7527299211, 7564209954] (bca) | 8186952006 [8148509086, 8247779446] (bca) | 8352619230 [8314539877, 8375910607] (bca) | true | 1 | dip=0.01444; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-200\|10:parallel-1\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 40 | none | 6088449305 [6088449305, 6088449305] (bca) | 6989979967 [6989979967, 6989979967] (bca) | 7285517430 [7285517430, 7285517430] (bca) | false | 1 | dip=0.034546; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-200\|10:parallel-4\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 160 | none | 7410142622 [7383434171, 7419000728] (bca) | 8109627229 [8021624008, 8121797972] (bca) | 8581266275 [8495572180, 8622093262] (bca) | false | 1 | dip=0.025848; no pre-registered shape analysis |
| 5:1.8.0\|8:observed\|2:Pi\|9:task_wall\|9:tools-200\|10:parallel-8\|0:\|0:\|4:wall\|2:ns\|15:CLOCK_MONOTONIC\|20:Bash launches Python | 320 | none | 14398776795 [14363242020, 14434467690] (bca) | 15816769512 [15752554059, 15821156059] (bca) | 16723777555 [16352166969, 17247914098] (bca) | true | 1 | dip=0.020966; no pre-registered shape analysis |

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
