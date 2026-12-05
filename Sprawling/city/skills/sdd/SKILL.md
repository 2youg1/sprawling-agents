---
name: sdd
description: "Specify behaviour before implementation with Lean contracts, proofs and checks of production conformance."
license: MPL-2.0
---

<provenance>
Translated and adapted by 2youg1 from the author's Chinese-language skill. The original remains AGPL-3.0-or-later and this adaptation is MPL-2.0.
</provenance>

<contract>
Record the behaviour agreed with the User in a `Spec.lean` entry point. Split it by responsibility when needed and import the parts. Formalize behaviour as types, definitions, contracts and proofs. Use Lean comments for rationale, sources and model limits.

Resolve competing interpretations when they would change acceptance. Record implementation discretion and make the assumptions the proof depends on explicit.
</contract>

<sections>
Keep these responsibilities in order. Say why a section does not apply instead of introducing a vacuous declaration.

1. Requirements breakdown. Relate each requirement and its source to an operation or property.
2. Acceptance criteria. Define required outcomes, refusals and the evidence that checks conformance.
3. Assumptions and ambiguity. State proof hypotheses and unresolved alternatives.
4. Current-state analysis. Locate the current behaviour and evidence for discrepancies.
5. Authoritative sources. Cite the records and definitions constraining the contract.
6. Naming. Map the project's vocabulary across Lean and the implementation.
7. Module boundaries. Define responsibilities, dependency directions and external effects.
8. Interfaces first. Specify inputs, outputs, preconditions and errors.
9. Workflow. Specify state transitions and the choices concurrent execution permits.
10. Implementation logic. Provide reference definitions and proofs, and record justified trade-offs.
11. Boundary enumeration. Cover limits, invalid operations, faults and interleavings.
12. Error handling. Define failure, propagation, recovery and the state left behind.
13. Dependency choices. Record purpose, alternatives and assumptions. Refer to manifests for versions.
14. Hard-coding declarations. Explain fixed values and how model and implementation share or compare them.
15. Impact surface. Identify affected callers, data, configuration and properties.
16. Tests and constraints. Name proofs, conformance checks and residual assumptions.
17. Documentation relationships. Record the authoritative sources and when their relationships must be reviewed.
</sections>

<migration>
Migrate one independently governed scope at a time. Map the old specification to the candidate and resolve discrepancies explicitly. Verify the candidate before switching authority, update its active consumers together and keep the previous version in history.
</migration>

<delegation>
Give implementers the specification version, scope and acceptance commands. Resolve contradictions in the specification before continuing work that depends on them.
</delegation>

<verification>
Verify agreement with requirements, proof obligations of the Lean model, and production conformance separately. Prove that required initial and normal states are realizable. Build the specification and dependencies without placeholders or unreviewed axioms. Report the behaviours and assumptions the proof leaves outside its scope.
</verification>

<maintenance>
For a behavioural change, update the contract and rationale before implementation. Update affected proofs and conformance checks together.
</maintenance>
