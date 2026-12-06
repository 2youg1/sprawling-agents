---
name: how
description: "Explain how a subsystem works, where a responsibility belongs, or how data and control move through the code."
license: MIT
---

<provenance>
Adapted from Lauren Tan's pstack `how` in [cursor/plugins](https://github.com/cursor/plugins) (MIT). Modified by 2youg1, 2026.
</provenance>

<explanation>
Fix the scope around the reader's question. Start at a real entry point and trace inputs, decisions, state changes and outputs. Read the types and callers that determine ownership. For a cross-cutting question, trace each distinct path and reconcile any disagreement against the code.

Explain the concepts needed to follow the flow, the ownership boundaries and the failure paths the reader is likely to encounter. Cite the files and lines that establish each important behaviour.
</explanation>

<critique>
If the User asks for architectural critique, establish the explanation first. Apply `references/critique-rubric.md` separately to the material risks. For each finding, name the evidence, the consequence and the action it warrants. Identify parts of the subsystem that the investigation did not cover.
</critique>
