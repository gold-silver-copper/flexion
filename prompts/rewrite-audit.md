# Panel audit of `prompts/rewrite.md` (flexion @ 8e27e62)

Five read-only seats, each with its own lens, all five returned complete reports: Opus (algebraic
core), Sol (failure modes), Astra (learner as search), Fable (data model, build graph, types), Neon
(shipped artifact). Their full reports are in `~/.cache/flexion-rewrite-panel/`. Facts the verdicts
lean on were checked against the code: `bits.rs` is used by 3 learner files while 84 tuned constants
sit outside it; the SIGMORPHON harness already calls the shared learner (`xtask/src/sig23.rs:2085`);
the generated crates are about 290,000 lines; `Grammar` is already serializable.

## Verdict per change

| # | Change | Opus | Sol | Astra | Fable | Neon | Outcome |
|---|---|---|---|---|---|---|---|
| 1 | One calculus | revise | revise | revise | revise | revise | **Revise (5/5): false unification as written** |
| 2 | One objective | revise | revise | revise | revise | revise | **Revise (5/5)** |
| 3 | Tiers, not folding | kill | revise | revise | revise | revise | **Revise: keep only the boundary codec** |
| 4 | Integers in decisions | keep | revise | revise | keep | keep | **Keep, narrowed to decisions** |
| 5 | Data + interpreter | — | revise | revise | revise | keep | **Revise: it is mostly true already** |
| 6 | Build graph | — | revise | revise | revise | keep | **Revise: a short chain of artifacts, no framework** |
| 7 | Leakage by types | — | keep | keep | keep | revise | **Keep** |
| 8 | One learner for both | — | kill | revise | revise | revise | **Revise: share libraries, keep two protocols** |

(— : not reached in the part of the report read for this table.)

## What the proposal gets wrong

1. **"One rewrite language" is a false unification.** The mechanisms are different kinds of thing
   running in different directions: paradigms are parsed backwards from the lemma to stem pieces,
   sound laws only run forwards, choice rules are a longest-suffix lookup, Greek accent is a per-cell
   placement plus a syllable-counting law. Sound laws already are one engine and one notation. The
   accidental complexity is elsewhere: **how readings are combined** (probabilities multiplied and
   added by hand in `grammar.rs`, three separate cut-offs, a merge of equal forms, sharpening and
   trust applied afterwards). The real core is one weighting algebra: a small distribution type with
   `pure`, `bind`, `merge` and `top(k)` over four stages (read → analyze → realize → write).
2. **"One objective fixes `Haus` → `Häen` outright" is false.** `Häen` has probability 0.0064; a
   dictionary code saves about 0.009 bits by removing it, or nothing if only wrong first answers are
   charged, while the law saves the listing of about 74 words. Any global description-length score
   keeps the law. The fix is structural: a law applies to the stem shapes or paradigms it was learned
   on, with damage counted on every word it would rewrite. And description length is not one
   objective today: laws are kept by fixed thresholds, and 84 tuned constants live outside the bit
   costs. Turning those into prior costs in one currency is the real unification, which the proposal
   never names.
3. **A global search cannot run.** Finnish already takes half an hour and 18 GB. Every move needs a
   local cost delta, checked against full rescoring.
4. **`read` and `fold` cannot be deleted.** Users type words without marks; mapping many spellings to
   one key is the boundary parse. Accent and vowel length already are separate layers. What is worth
   doing is one lossless `Surface ⇄ Word` codec at the boundary, shared by both worlds, with the
   Devanagari and Ethiopic codecs moved out of the SIGMORPHON harness behind it. Independent
   per-tier predictors are wrong for Greek, where accent depends on the realised syllables.
5. **The crates already are data over a generic interpreter.** The runtime is about 6,600 lines and a
   language crate is a static grammar literal. The win available is storage (compile time, size), not
   a new architecture; "the crate is the grammar" can be kept.
6. **SIGMORPHON is not just another dataset.** Sparse labelled triples with unseen feature
   combinations need imputation and fold-local validation; it already uses the shared learner. Share
   the codecs, realisation and fold preparation; keep its search and validation policy until ablation
   shows what can go.
7. **In-sample description length is not a substitute for held-out validation.** Replacing the
   cross-validated gates is a change of criterion that needs evidence.

## What is essential and stays

Lexical allomorphy, productive alternations, context-sensitive prosody, multi-word forms, competing
analyses, input typed without marks, and sparse-data validation. What is accidental: hand-combined
probabilities, in-band sentinel characters in pattern strings, thresholds outside one cost currency,
ad-hoc caches, splits made in several places, and numbers copied by hand.

## Suggestions, ranked

1. **Freeze the evidence first.** Pin extracts, editions, split, scorer and toolchain; write a
   capability ledger; seal a family-disjoint accuracy set and a set of public-API consumer tasks.
   Changing split, scorer and engine together makes any delta unreadable.
2. **A `Dist` type for how readings combine** (replaces change 1). Under 300 lines; makes
   probabilities sum to at most one by construction; top-1 of a merged sum is not the best single
   derivation, so the existing shortcut must be proved once inside the type.
3. **One cost currency for every keep-or-drop decision** (replaces change 2): the 84 constants become
   priors in bits, each move priced by a local delta with a brute-force scorer as its test.
4. **Law scope and full-impact damage** for the `Haus` class.
5. **`Corpus` → `Split` → `Train` / `Dev` / `Sealed` with language-wide families** (change 7), plus one
   outcomes record per build from which every table is a query.
6. **Storage only for the shipped crates** (change 5 narrowed): a validated, versioned grammar artifact
   embedded in a thin typed crate, plus a generated grammar book. Benchmark compact static arrays
   against embedded indexed data before adding any decoder.
7. **Reproducible decisions** (change 4 narrowed): find the first diverging Macedonian comparison on
   two architectures, then exact counts or a specified deterministic logarithm, with stable tie keys.
   Probabilities become floats only at the consumer edge.
8. **A short chain of identified artifacts** (change 6 narrowed): extract, split, fit, score, render,
   each naming its inputs, producer and settings, published atomically. No build-system framework.

## The first spike: the seats disagree, and that is informative

| Seat | Slice | Decides |
|---|---|---|
| Opus | Runtime composition only, German and Latin, as `Dist` stages | top-1 within ±0.1 point; 0 candidate lists summing above 1 |
| Sol | Frozen grammars re-expressed as a typed cell plan + ordered realisation, on Greek verbs, Finnish nouns, Turkish verbs | zero lost correct cells; at least 15% fewer handwritten lines in the slice; a storage-only control branch |
| Astra | German noun law selection under a full dictionary code | `Häen` gone, `Virus → Viren` kept, no fewer correct answers, at most 2× learning time |
| Fable | Latin: families, typed split, outcomes record | every published Latin number re-derived by query |
| Neon | Ancient Greek crate as a binary artifact + thin typed crate + grammar book | 0 diffs; at least 5× faster clean build; under 1,200 new lines |

These are five different spikes because the proposal is five different projects. They are nearly
independent, so the honest reading is: **there is no single rewrite; there are five separable cuts.**

## Recommended order (replaces the proposal's)

1. Freeze evidence and seal the sets (suggestion 1).
2. Families, typed split and the outcomes record (Fable's spike): useful even if everything else dies,
   and it changes what every later number means.
3. The `Dist` runtime (Opus's spike) with Sol's capability and size gates.
4. Law scope and one cost currency (Astra's spike).
5. Storage of the shipped crates and the grammar book (Neon's spike).
6. Reproducible decisions on two architectures.

## Not recommended

- One flat rewrite language for every mechanism.
- A whole-grammar weighted transducer (context blow-up on Finnish gradation).
- Independent per-tier predictors; deleting `read`/`fold`.
- A global search that rescoring the whole dictionary per move.
- Replacing cross-validated SIGMORPHON gates with in-sample description length without ablation.
- A build-graph framework.
- Winning source lines by moving cost into a second interpreter or start-up parsing.
