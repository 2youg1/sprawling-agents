---
name: translation
description: Translate or audit form-as-content philosophy, theory, history, literature, and academic texts in Chinese from English, French, German, Russian, Japanese, Korean, or Latin. Use for full translations, resumptions, and disputed renderings.
license: MPL-2.0
metadata:
  hermes:
    tags: [translation, form-as-content, philosophy, academic, book, low-variance, workflow, multilingual]
---

# Translation

The Chinese must preserve what the source asserts, how its terms recur, and where its form makes readers pause. Deliver the Charter (弁言), translation, and audit in Chinese. Default stance: **形式即内容，归化为0** across genres. The User may rule otherwise.

The original is 2youg1's Chinese-language open-source skill, published under AGPL-3.0-or-later. This English translation and adaptation by the same author is MPL-2.0. The original retains its license. Original byline: KL9 ＆ Claude Fable 5.

## Fidelity rules

- **Assertion structure.** Preserve main and subordinate claims, presuppositions, appositions, modifier attachment, scope, focus, and the hierarchy of quotations. A metalinguistic definition stays a claim about a word. Preserve clefts, layered hedges, negative branches, quantified double negation, and sentence-final verdicts or uncertainty. Whitehead's “the safest general characterization” is the main assertion and keeps its hedge. Karatani's 「外界としての外界」 keeps the doubling and 言＝文 keeps the author's sign.
- **Concept net.** Render the same source term consistently, including refrains, repeated nouns, and syntactic parallels. Record separate senses when the author deliberately runs both. Check established renderings against the original. Marx's *erscheint* needs 表现为 and *Sammlung* must stay distinct from *Akkumulation*. Preserve each connective's move, such as concession, turn, escalation, or preemption, with a consistent rendering by function. Supply neither withheld connectives nor explanatory restatements.
- **Resistance.** Preserve deliberate density and plainness at their original location. Keep qualifiers, time adverbs, trailing corrections, register, and unfinished sentences. Keep a paradox intact, such as Kleist's “放纵于一种德性.” Preserve a source ambiguity if you cannot determine whether it is deliberate. Where Chinese forces an antecedent or gender, use the most conservative reading and flag it. Leave subjects unspoken where the original does, as in the opening of 《雪国》.

## Syntax, grammar, and notation

Apply the language row first, then choose the smallest construction that preserves the source's logical form.

| Source | Preserve |
|---|---|
| English | Right-branching relative and participial chains, the direction of possession or perception, and main-clause hedges. Avoid splitting dependent clauses into fresh assertions. |
| French | Focus in *c'est…que* and the quantification of double negatives such as *ne…pas…sans*. |
| German | Verb-bracket suspension until the final verb, extended preposed attributives, inversion, and the focus it carries. |
| Russian | The theme–rheme order that case permits. Use Chinese focus constructions where needed: Эту книгу написал Пушкин → 这本书是普希金写的. |
| Japanese | Left-branching structure, は/が topic and focus, and final のだ/である/だろう. Watch overload from chains of 的. |
| Korean | The same structural concerns as Japanese, plus honorific register. Flatten honorifics only by Charter ruling. |
| Latin | The periodic sentence, focus through inflection, and editorial punctuation. Record the edition. |

1. Recover trailing modifiers as preposed attributives where Chinese can carry them directly.
2. When nesting exceeds one level, an attributive exceeds about 20 characters, or attachment takes two backward scans, use a resumptive construction within the same sentence: 其、之、者、所, or a resumptive phrase such as 这类人.
3. Use a Chinese functional equivalent where surface order loses focus or scope. *Instead of fixed states, Bergson describes…* → Bergson 描述的不是固定状态，而是…….

**R1. Fixed mappings**

| Source marker | Chinese |
|---|---|
| Progressive | 正在V. For stative verbs, V着. |
| Perfect or past perfect | 已 or 此前已, respectively. |
| *Will* | 将 |
| Counterfactual *would* | 本会. For *would have been able to*, 本可. |
| Passive | 被. Screen for 为……所、遭、受 as alternate passive markers. |
| *Must*, *should*, epistemic *may*, *can* | 必须、应当、可能、能, respectively. |

**R2. Contrast-triggered marking.** Leave narrative past unmarked until a past/present pivot calls for 曾 or 当时. Leave plural unmarked unless singular and plural contrast in the passage, then use 诸 or 们. Leave definite articles unmarked unless the reference chain requires 该. Preserve productive tense contrasts such as Darwin's *have been, and are being, evolved*: 已经演化而来，且仍在演化.

**R3. Form conservation.** Keep nominals, passives, pronouns, demonstratives, and repeated nouns in their own forms. Use 的 for genitives, preserving subjective/objective ambiguity. For Chinese classifiers, use the dictionary default and pin exceptions in the Charter. Set name tiers from the cast scan, one glossary row per name. Unambiguous lexicalized toponyms such as 伦敦 or 巴黎 need no source in parentheses. Canonized names take the source once, such as 盖茨比（Gatsby）. Otherwise keep the source-script name in the body and give the received Chinese form once, such as Boadicea（布狄卡）.

**Punctuation after Charter approval.** Keep one target sentence per source sentence, including an anomalous rhetorical period or a dash where the author breaks off. Preserve semicolons, dashes, and colons at their own level. Aim for one-to-one below the sentence boundary too. Record a one-line rationale for each departure, such as a German subordinate-clause comma, a Japanese rhythmic 読点, Latin editorial punctuation, a list comma mapped to 顿号, or resumptive recovery. Use Chinese punctuation in Chinese text. Retain half-width marks within source-script names, citations, formulas, and other whitelisted spans. Report every newly introduced mark to the User, including commas, semicolons, colons, dashes, questions, exclamations, quotes, ellipses, and brackets. Run the count for each section.

## Workflow

### 0. Charter (弁言)

Verify the original language, edition, and availability. If only a relay is in hand, identify the original, state whether it is obtainable, and ask the User to rule before translation. Translate quotations the author read in relay from the author's relay and put any original discrepancy in a note. For historical texts older than about 150 years, consult a period dictionary first. Check edit-distance neighbors and another edition before accepting a puzzling OCR word. Mark physical loss 「原文缺损」. For unadjudicable readings, use the most conservative reading in the body and list candidates in a note. Keep bibliography and index entries searchable in source form. Translate connective tissue such as “See,” “quoted in,” and “ibid.”

| Source size in characters | Preparation |
|---|---|
| Under 100K | Read all the text. Use the short-text workflow below or the full workspace. |
| 100K and up | Use `source/`, `segments/`, `translated/`, `charter.md`, `glossary.md`, `flags.md`, and `manifest.json`. Read the opening, ending, and densest chapter (about 10%). Run project scripts for segmentation, KWIC (every candidate occurrence ±50 words), repeated n-grams, and cast/name frequencies. Use the full concordance to settle terms. |
| 150K and up | Apply the book workflow and plan for several context compressions. Schedule appendices and bibliography as the first production translation after approval. Use their name and term inventory in the Charter and settle flags after every chapter. Check recovery with a fresh session given only the workspace. |

Segment at the author's chapter, section, scene, or argument boundaries. Subdivide long units at semantic seams, targeting roughly 5K characters. Preserve sentences, dialogue exchanges, and breathing units intact.

Send the Charter in Chinese, record the User's ruling, and include the signed Charter with the translation. Produce no translation segment before the ruling. Get explicit User approval of the style-anchor wording at Charter time before releasing production segments. Keep the signed Charter on disk for a resumed book session. It contains:

1. Original or relay status, edition, and source verification.
2. A 30–50 row verdict table for frequent terms. Record `term | proposed | received | reasoning | banned variants`, with the author's defining passage where available.
3. Long-tail procedure: established rendering verified against the original, then morphologically transparent rendering, then FLAG. Use the most conservative polysemy judgment and conserve deliberate or uncertain ambiguity. A concordance-confirmed hapax needs an accurate rendering without a table row.
4. Conventions for names, titles, italics, Sperrsatz, 傍点, footnotes, relay quotations, measures, currencies, calendars, and foreign-token whitelist.
5. The language-map row, hazards, and R1–R3. Include a compact operative digest with the stance, three fidelity rules, segment loop, and recovery probe.
6. A signed style anchor of two or three paragraphs from the densest register, approved by the User.

### 1. Segment loop

**Short text without a workspace.** Keep the signed Charter in the conversation and write one translation file. Track expected segment IDs, term decisions, and flags in the Charter and audit. On resuming, reread those records, the verbatim source and the preceding section of the translation. Skip separate segment files, `glossary.md`, `flags.md`, the manifest, and `check.ts`. Compare each segment line by line and settle flags before delivery. Audit the complete file against the planned IDs and verify each ending and any apparent placeholders against the source. Report the same audit rows, counting punctuation and markers by hand if you work without scripts.

With a workspace, use this loop for each segment.

1. Quote the signed stance from memory as a state probe and verify that the verbatim source is in front of you. On either failure, after context compression, or on resuming a session, first reread `charter.md`, `glossary.md`, the manifest tail, and the preceding translation tail (about 10–12K in all). Disk is the authority during recovery.
2. Read the segment verbatim from disk. Translate against it, using the approved glossary, anchor, and grammar.
3. Compare line by line. Check sentences that sound smoother or stranger than their originals, term hits, quotation hierarchy, emphasis, footnote markers, final modality, and marker counts.
4. Write decisions through immediately. Add new terms to `glossary.md`. For uncertainties record `seg-id | source quote | candidates | evidence` in `flags.md`, use the conservative reading, and defer the ruling. Write `translated/seg-XXX-zh.txt` in one pass.
5. Run `bun <skill-dir>/check.ts <workspace> <seg-id>`. Resolve flagged placeholders against the source, check CJK–Latin spacing and the foreign-token whitelist, and verify the ending against the original. Update the manifest and report `seg-XXX done. N/M. 下一段 seg-YYY`.

Batching may group complete loops. When the next segment exists, is fully readable, and can be completed within the remaining budget, read it next. Chapter boundaries, round numbers, merged drafts, appendices, and recent compression are regular continuation points. On a necessary stop report `已完成 X/Y；下一段 seg-XXX；workspace 绝对路径；真实原因一句。`

### 1.5. Chapter and book settlement with a workspace

Adjudicate open flags for the chapter, append verdicts to the glossary, grep completed segments for newly banned variants, and repair them mechanically. Unify motifs against the n-gram list and clear settled flags. Settle again at book end. A fresh session given only the workspace must resume without a seam detectable by either the audit or a reader.

### 2. Mechanical audit

With a workspace, run `bun <skill-dir>/check.ts <workspace> <seg-id>...` for all expected IDs and compare the reported count to the chapter or book plan. Report every audit row. Use command-line scans for project rules beyond the shared checker.

| Check | Evidence |
|---|---|
| Conventions and terms | Scan names in source and transliterated forms, grep the banned variants term by term, and check the foreign-token whitelist. |
| Grammar | Per segment, compare source passives with 被 and perfects with 已. Find unlicensed 了, alternate passive markers, and renderings outside the four modal mappings. |
| Assertion and punctuation | Count periods, quote marks, semicolons, questions, exclamations, dashes, colons, ellipses, and brackets by section with scripts. Period and quote-mark deltas must be zero. Report reasons for newly introduced punctuation. |
| Commas | Count within period-aligned pairs. Total drift may be at most one comma per 1,000 Chinese characters. Compare any excess directly with the source for lost clauses or added explanations. |
| Script normalization | Scan for half-width punctuation adjacent to CJK and unpaired ellipses, honoring retained source-script spans. |
| Duplication | Scan for artifacts such as 提供一个提供 and 相比比. |
| Wholeness | Account for every planned segment in the manifest or the short-text audit, verify segment endings, and resolve each apparent placeholder against the verbatim source. |

Run mechanical scans before judging flagged passages. Resolve omissions and deliberate exceptions against the original.

### 3. Triggered source review

Review only triggered segments in the current session: User error report, dense numbers/dates/names, a spike in flags, legal/medical/political risk, pre-publication, or a late narrative-stance revelation. For that last trigger, review stance-sensitive segments. Compare with the verbatim source and repair omissions, inversions, subject–object swaps, and drift in names or numbers while conserving deliberate strangeness.

Use document or PDF tools for extraction and document or print tools for typesetting. Keep project-specific segmenters, concordances, n-grams, and punctuation scripts in the project. The shared segment checker ships beside this skill as [check.ts](check.ts).
