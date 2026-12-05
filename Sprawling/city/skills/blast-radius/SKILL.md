---
name: blast-radius
description: "Identify where a proposed change can break callers or consumers outside its diff, and run evidence for the decisive claim."
license: MIT
---

<provenance>
Adapted from Lauren Tan's pstack `blast-radius` in [cursor/plugins](https://github.com/cursor/plugins) (MIT). Modified by 2youg1, 2026.
</provenance>

<investigation>
Trace the changed input, state or output beyond direct callers. Follow the actual consumers and failure paths. Check persisted inputs, generated artifacts, platform-dependent paths and downstream versions when the diff reaches them.

Find the one or two assumptions that decide whether existing consumers remain safe. Turn each assumption into a check through the real entry point. Use an input that would expose the suspected breakage and record the result. For a wide change, corroborate the result independently with a replay, property test or another production entry point.
</investigation>

<delivery>
Report the behaviour change, affected consumers, concrete risk and the evidence for the decisive claim. Mark any remaining assumption unverified and name the cheapest check that would settle it.
</delivery>
