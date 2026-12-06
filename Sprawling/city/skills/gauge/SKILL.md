---
name: gauge
description: "Measure commands, process trees and live cities with sprawling gauge and compare reproducible performance readings."
license: MPL-2.0
---

<measure>
Pin the input digest, command, machine class and build configuration. Measure comparable builds and change one thing per comparison. Use the installed CLI's `sprawling help gauge` for options.

```sh
sprawling gauge --samples 20 -- <program> [args] > before.jsonl
```

Keep the first sample and alternate before and after runs. Compare the same summary across builds, using `floor_us` for the best observed time and `p50_us` for the median. Read command exit codes and failed samples before interpreting the spread. Gauge can complete a measurement of a failing command.

For a running process use `sprawling gauge --pid <pid>`. For a live city use `sprawling gauge --at <addr>`. Sampled process-tree peaks are lower bounds. A Windows direct-child peak has separate coverage. Inspect the sampling cost before using frequent readings. Keep missing readings distinct from measured zero.
</measure>

<regression>
On shared runners, gate on a work count such as bytes, rows or file operations, measured at two input sizes. Record wall time beside the count. Report the build, machine class, input digest, sample count, floor and p50. Omit machine identifiers and local paths when sharing results.
</regression>
