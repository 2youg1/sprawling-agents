Start from the change a user should observe. Ask the maintainer when two intended behaviours conflict.

Apply the maintainer's ruling first, then [architecture](docs/ARCHITECTURE.md) for structure, the owning crate's SPEC for interfaces and decisions, then code and tests.

Install needed tools in a gitignored repository directory. Get explicit user approval for installations elsewhere. Commit or push only at the user's request. Publishing requires an explicit request or approval.

Use [ub-mode](Sprawling/city/skills/ub-mode/SKILL.md) when repair scope is unclear or fixes keep failing, [blast-radius](Sprawling/city/skills/blast-radius/SKILL.md) when changes may affect consumers outside the diff, and [authority-review](Sprawling/city/skills/authority-review/SKILL.md) when governing records imply conflicting behaviour.
