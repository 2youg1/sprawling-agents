<!--
  A pull request is judged by one question: does this change hold?
  The checklist below is the evidence a reviewer needs; the diff shows
  what you did, so the description should say what you found and why.
  Follow the Languages section of docs/CONTRIBUTING.md. If the description
  is written in another language, include a Chinese version. Share literal
  diagnostics and attachments once.
-->

**What this is** — one sentence: the problem it closes or the capability it adds.

**What I found** — the finding worth writing down: a gate that changed the design, a red-to-green that exposed a real defect, a choice between two approaches whose reason is not visible from the result (CONTRIBUTING §5).

## Checklist

- [ ] **Affected local checks green on the final diff** — select them by impact under [verification.md](https://github.com/2youg1/sprawling-agents/blob/main/docs/maintain/verification.md#tier-1--while-iterating), starting with the affected tests and gates and adding the behaviour checks they do not cover; list each command and its result. `just check` is required only when that policy selects it:
- [ ] **Branch CI passes on the final revision** — for a branch in this repository, the PR starts CI. For a fork, link the green run on the same revision before opening the PR. [Tier 2 verification](https://github.com/2youg1/sprawling-agents/blob/main/docs/maintain/verification.md#tier-2--the-branchs-ci)
- [ ] **Gate machinery is separate** — a path classified by [gates.md](https://github.com/2youg1/sprawling-agents/blob/main/docs/gates.md) sits in a commit apart from the source it judges. A red gate is resolved by fixing the code, narrowing its precise scope, or deleting the gate; no exception was added.
- [ ] **Touched gate debt is cleared** — every file changed here satisfies `length`, `comments` and `unsafe`; untouched legacy violations remain listed rather than becoming exemptions:
- [ ] **SPEC in step with the code** — the crate's SPEC (`Spec.lean` and its parts, or `<crate>-SPEC.md` until it migrates) updated in the same change-set as any interface change it describes.
- [ ] **Module map in step** — a new production module registered in `architecture.toml` before or with it (`xtask modmap`); a test module needs no entry.
- [ ] **Regression evidence recorded** — for a defect fix, name the production-entry check and show its failure before the fix and its pass after the fix.
- [ ] **Nothing private in this description or in the commit bodies** — no credential, no absolute home path, no pasted terminal dump, no conversation or tool-call log, no personal or machine name, no uncropped screenshot. Reread once before opening: **no gate scans these** (CONTRIBUTING *Public content and privacy*), and a later force-push does not remove what was already fetched.

## Notes

- Use `CS<stage>.<index>: <what>` for the commit subject and PR title. [Commit messages](https://github.com/2youg1/sprawling-agents/blob/main/docs/CONTRIBUTING.md#6-commit-messages)
- A gate that must move needs a precise scope and positive and negative fixtures here, or evidence for deleting it. A waiver is not a scope.
