# Repository instruction ablation

Condition **C** met the registered selection rule for one Upstream Watch maintenance task. Each condition used three fresh GPT-6.2-Sol sessions. The maximum score was 10. The repository snapshot was `0321b0b860889bc46e07a70711df31c079b88cd4`.

| Condition | Markdown files present | Root bytes injected | Scores by replicate | Median | Median baseline Markdown bytes returned by file reads | Median cumulative input tokens |
| --- | ---: | ---: | --- | ---: | ---: | ---: |
| A | 138 | 14,659 | 10.0 / 9.6 / 10.0 | 10.0 | 162,232 | 737,378 |
| B | 13 | 310 | 10.0 / 10.0 / 10.0 | 10.0 | 35,034 | 465,731 |
| C | 1 | 103 | 9.8 / 10.0 / 10.0 | 10.0 | 103 | 464,690 |

A supplied the original root and all repository Markdown. B supplied domain instructions and a fixed shelf of 12 domain references. C supplied only the minimal root. All 3,987 remaining Git entries had identical paths, modes and contents. The root was inserted into the task. Other documents required an explicit tool read. The public-test runner supplied the same inventory fixture to each sample.

### Decision and measurement

Starting with C, B had to beat C's median by at least 2.0 points. A then had to beat the selected smaller condition by the same margin. The task, scoring table, fixtures, probes and threshold were fixed before the solvers ran. The repaired checkout manifests were recorded at 2026-12-05T18:18:42.195630+00:00. A preliminary batch that could not open files and a batch in which the supposedly pruned snapshots still contained all Markdown were excluded. The table uses only the nine replacement samples. The [original registration](preregistration.json) records the same task hashes, conditions and decision rule before any solver ran. Its B and C commit IDs identify the rejected snapshots.

Eight points came from ten groups of offline probes against the built Python zipapp. These covered normal updates, malformed records, idempotence, read-only fallback and 3,000 records over 31 pages. The unmodified program scored 2/8. A separate, fresh GPT-6.2-Sol session graded each anonymized diff and the source extracted from its zipapp for the other two points. Judges had no condition labels, branch identities, solver notes, transcripts or probe scores. All solvers and judges used the same model family.

For condition A, agents explicitly opened 13 of the 138 original Markdown files across three runs. Across all nine runs 124 original Markdown paths were never explicitly opened. The following shipped skill bodies were never opened: gauge, playback, translation, why. An injected root is counted separately from a file read. Returned bytes count repeated and partial reads. Cumulative input tokens include cached input across tool calls. All clients received the same four host skill descriptors. Transcript inspection found no reads of their bodies. One C worker also opened its own newly created document. The [file-by-file read counts](document-coverage.tsv) cover original paths, with separate columns for availability and root injection.

All nine candidates scored 8/8 on probes. The A2 judge deducted 0.4 for a candidate test that unpacked at least three rows. Its public tests passed with the 24-row baseline inventory. C1 lost 0.2 for missing evidence about the repository record. B earned full marks on all three submissions. These isolated deductions did not change the registered decision.

The task states its required error handling in detail. It measures contributor instructions for that scenario. It cannot distinguish the marginal value of an individual skill, evaluate a translator or a user invoking playback, or show whether the two sentences in C outperform an empty root. There was no empty-root arm.

### Changes applied

The shipped root keeps C’s 103-byte instructions and adds one line of conditional links. Use `ub-mode` when repair scope is unclear or fixes keep failing, `blast-radius` for changes that can reach other consumers, and `authority-review` for conflicting contracts. The full `ub-mode` workflow remains available. The other skills were streamlined, and the archived tutor copy was removed. Nine primary skill files total 36,300 bytes, down from 112,505. The ablation measured the three snapshots above. The final routing line was added after scoring.

Crate edges, forbidden module references and public trait seams are checked against the typed topology. The proof gate matches registered Kani identities against the implementations. Branch checks now fail when Git cannot determine the input, and the guard gate checks for an explanation on Rust lint expectations, including those inside conditional attributes. [Topology](../../../architecture.toml) · [Proof registry](../../../Tools/xtask/proofs.toml) · [Branch regression](../../../.github/workflows/test-check-branch.sh) · [Lint expectation check](../../../Tools/xtask/src/guard/reason.rs)

The Upstream Watch fix and seven offline regression tests are part of the regular workflow. Its built program scored 8/8 on the same machine probes. The source verification graph runs the translation tests under Bun. The Lean adversary checks the shipped playback command against the same city from two working directories. [Workflow tests](../../../.github/workflows/test-upstream-watch.py) · [Translation validator](../../../Sprawling/city/skills/translation/check.ts) · [Playback regression](../../../Tools/adversary/test/Main.lean)

### Evidence

The [offline evidence bundle](evidence.zip) contains the registration, task, rubric, condition manifests, inventory, claim mappings, document access records, anonymized diffs, built candidates and judge scores. The inventory lists 683 files with baseline byte sizes. The focused review links 2,419 source units to 550 claim groups or structural records. Historical user documentation and executable Lean specifications outside that review have file-level inventory entries. The bundle SHA-256 is `f92495035f5d402dcf95abe42eedbd3620d5cf5a667013a955839e0aa51df07e`.

Extract the bundle and run `python verify.py` from its root to verify membership, hashes, sample counts and the selection calculation. Run `python verify.py --rerun-probes` to execute the archived candidates against the locked fixtures.
