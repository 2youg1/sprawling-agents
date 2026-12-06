---
name: why
description: "Reconstruct the rationale for a design, regression or threshold from reachable evidence, with citations and calibrated confidence."
license: MIT
---

<provenance>
Adapted from Lauren Tan's pstack `why` in [cursor/plugins](https://github.com/cursor/plugins) (MIT). Modified by 2youg1, 2026.
</provenance>

<investigation>
Name the decision and the alternative in question. Anchor it in the affected code and trace the commits, reviews and tests that introduced or revised it. Code establishes behaviour. To establish intent, look for the reasons recorded when that behaviour was chosen.

Search the evidence that could distinguish the competing explanations. Consult available decision records, tickets, project discussion, release records, observability, error reports and product analytics where they bear on the question. For a measured threshold, find the original reading and the condition that would invalidate it. Record the sources consulted and the gaps that limit the conclusion.
</investigation>

<result>
Use `references/epistemics.md` to calibrate each claim. Cite direct evidence, identify indirect inferences and explain what would settle any meaningful uncertainty. When the investigation precedes a change, explain which assumptions or guarantees the change must preserve.
</result>
