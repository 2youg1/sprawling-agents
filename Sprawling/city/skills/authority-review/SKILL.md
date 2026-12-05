---
name: authority-review
description: "Resolve a changed contract or conflicting records using the project's authority order and executable evidence."
license: MIT
---

<provenance>
Adapted from the Thermos plugin in [cursor/plugins](https://github.com/cursor/plugins) (MIT). Modified by 2youg1, 2026.
</provenance>

<resolution>
Identify the behaviour or contract the records disagree on. Read the complete diff and the governing records. Apply the project's authority order. Sprawling defines its order in the [root AGENTS.md](https://github.com/2youg1/sprawling-agents/blob/main/AGENTS.md). Ask for a ruling when equally authoritative records conflict.

Keep one source of truth. Move its readers and writers onto that authority and bring conflicting records into agreement. When the conflict can recur mechanically, encode the decision in the owning type, generator, or check.

Run the smallest check that distinguishes the conflicting contracts through their real entry point. For migration or concurrent writes, include an old input or interrupted update when that is the disputed case. Evaluate each still-relevant reviewer finding against the same authority and evidence.
</resolution>

<delivery>
Report the governing record, what changed, the evidence and its limits. For wider effects outside the conflicting contract, apply `blast-radius`.
</delivery>
