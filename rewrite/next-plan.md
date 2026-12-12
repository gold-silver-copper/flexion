# Flexion after #132: what evidence changes an answer?

**Outcome:** #133 and #134 landed. Phase B changed the sampler and experiment comparisons. The assisted Latin and unassisted Greek diagnostics in C and D reached their stop conditions without a runtime change. B5 is parked. See [results and limitations](next-results.md) for the evidence; the plan below records the original decision criteria.

Decision memo and execution plan. Audited `main` at `6af79245`, PR #133 at `6fa66362`, the A3/A9/A10 reports, the unfinished B5 worktree and two archived A9 fold-2 bundles. No new training. The recommendations and time limits below are proposals, not completed work.

**Decision:** finish the Greek improvement. Fix how the experiment chooses evidence before building a system to choose evidence. Then try one small change to how the runtime uses a supplied form. Keep the original bare-headword objective separate. Do not spend the remaining campaign budget by default.

## 1. What changed the recommendation

### The first two “random” forms are usually neighbors

`crates/flexion-learn/src/eval.rs::given_cells` orders eligible cells by raw FNV-1a of `key + U+001F + decimal cell index` and takes the first *k*. For strings differing only in the final digit, the last XOR changes few bits and the outputs after multiplication often remain close in numeric order. Sorting those values gives clusters. Deterministic does not mean uniformly shuffled. `crates/flexion-train/src/report.rs` describes these forms as chosen at random.

I recovered the first, second and third supplied cells from the archived outcomes. Replaying the current hash reproduced all three sets for **6,428 of 6,428 entries**. The table counts entries where the first two supplied cells differ by exactly one index. Adjacent indices need not express the same linguistic information; this diagnoses the sampling policy, not the size or direction of any accuracy bias.

| A9 fold 2 | Entries | Observed | Expected if uniform | With existing final mixing step¹ |
|---|---:|---:|---:|---:|
| Latin noun | 1,631 | 1,491 | 284.85 | 299 |
| Latin adjective | 2,654 | 2,585 | 151.47 | 152 |
| Latin verb | 609 | 522 | 10.73 | 11 |
| Ancient Greek noun | 829 | 567 | 111.17 | 121 |
| Ancient Greek adjective | 430 | 404 | 18.45 | 13 |
| Ancient Greek verb | 275 | 220 | 2.83 | 1 |

¹ Offline index replay only: apply the bit mixing in `crates/flexion-learn/src/lib.rs::Fnv::finish` to the existing raw hash before sorting. No new forms were predicted. This does **not** show an accuracy gain. The issue concerns `Given(k)`, not `Headword`, principal parts, the blinded headword results or SIGMORPHON. Do not change `eval::hash` globally: it also defines experiment partitions.

### Supplying a spelling and supplying a form are different interventions

I matched the same entry and grammatical cell across every column below, excluding the lemma, all three supplied cells and any principal parts withheld from scoring. These are strict top-1 percentages on the **historical A9 runs**, not current production estimates. `+1` and `+3` already include the full spelling. Principal parts vary in number and availability; that column is not an equal-cost competitor.

| A9 fold 2 | Common cells | Headword | Full spelling | Full +1 | Full +3 | Full + principal parts |
|---|---:|---:|---:|---:|---:|---:|
| Latin noun | 11,400 | 71.93 | 92.47 | 97.38 | 98.94 | 98.28 |
| Latin adjective | 80,481 | 83.89 | 99.63 | 99.76 | 99.80 | 99.71 |
| Latin verb | 70,133 | 74.47 | 84.86 | 96.43 | 96.54 | 98.70 |
| Ancient Greek noun | 7,932 | 76.10 | 90.70 | 95.90 | 97.16 | 97.18 |
| Ancient Greek adjective | 17,919 | 81.47 | 94.78 | 96.61 | 97.85 | 98.48 |
| Ancient Greek verb | 70,838 | 61.93 | 72.78 | 74.96 | 75.56 | 80.17 |

For Latin nouns, the spelling alone accounts for 20.54 points on this subset. For Latin verbs, one supplied form adds 11.57 points **after** spelling. For Greek verbs, three supplied forms still trail the principal parts. None of these columns answers the common caller's question: *I know the unmarked headword and one inflected form. What can Flexion do?*

`languages/latin/src/noun/mod.rs` defaults `full` to false and `.given()` does not set it. By contrast, `eval::outcomes` uses `l.full` and `full: true` for `Input::Given`. Measure the actual public call before designing a new API.

### A rank gap is not evidence that a reranker will work

A3 already jointly scored spelling and paradigm. Its best target gain was +0.43 percentage points on fold 2, +0.19 on fold 3; it missed the +1 bar. In A9, of 3,231 Latin noun cells where the answer ranked second or third and was also scored in Full, **2,600** became correct when given the spelling. That is information the user supplied, not information a scorer necessarily has. For Greek verbs, **15,836 of 27,715** headword errors had no correct candidate in A9. Recount after #133 before selecting any construction work.

I also replayed a naive decision: take the simple baseline wherever the grammar's top probability is below 0.5. Net correct **letters** on A9 fold 2: Latin verb +854, Latin noun −144, Greek verb −2,442, Greek noun −271. This is a diagnostic using stored correctness flags, not a deployable policy. Reject a universal confidence cutoff. Do not search these outcomes for a better cutoff.

`crates/flexion-learn/src/measure.rs::kind` calls a remaining mismatch `Paradigm` if the gold occurs among candidates, after accent/marks checks. It does not trace the actual cause. Do not use that label to prove paradigm selection is wrong. Likewise `laws.rs::Tried::kept` already charges for broken forms and checks a held-out half. The narrower question at `laws.rs:2593–2603` is whether counting damage on the assigned reading or an inner change misses damage on other readings eventually emitted. Trace a real case before adding a second penalty.

## 2. Execution order and stop conditions

### A. Protect work and close the current round (up to 2 hours of attention)

- Both saved B5 patches omit the untracked 493-line `xtask/src/sig23/rerank.rs`. Preserve the entire diff including new files, record its base, and verify recovery in an isolated copy before removing any worktree. Preserve A13, record the flat partial result and stop it. Keep the owner's existing log edit and untracked summary intact.
- #133 was open, mergeable and green on all three checks. Complete the review process on that head, then squash if still green. Its strict Greek verb headword gain was +2.66 points on fold 2 (37 entries better, 11 worse) and +1.23 on fold 3 (19 better, 24 worse; interval −0.15 to +2.81). The second fold supports the direction **by forms**, not a claim that more words improved. Do not reopen fold 3 to optimize the patch.
- Freeze the post-merge reference. Schedule regeneration, `xtask gate`, and one blinded milestone per the handoff. Keep the sampler change in a separate PR so its effect on reported Given scores is attributable. Do not hold up shipping #133 for B5.

### B. Make the measurement trustworthy (up to 6 hours; first new engineering PR)

1. Add a versioned supplied-cell order using a fixed, well-mixed per-key/per-cell priority with an explicit tie break. Keep `k=1,2,3` nested, distinct, present, non-lemma and leave a target to score. A fixed `Fnv::default()` with explicit byte writes and `finish()` is a small candidate; do not change global hashing or use a mutable map seed. Demonstrate the adjacency distribution on synthetic dense and sparse tables and report, rather than freeze, diagnostic counts. Compare old and new policies on the **same frozen grammar**. Report changed denominators and results as a methodology change, never a model gain.
2. Record selected cell IDs, policy version, input spelling mode, family group ID, scoring scope, training revision/configuration and data fingerprints in the experiment output. Keep normal exploration possible. For acceptance, require a strict comparison: fail on missing languages, unreadable summaries, duplicate entry/cell keys, changed cell names or gold, unexpected roster differences and empty runs. `xtask/src/outcomes.rs::{read,both,sweeps}` currently skips or overwrites some of these. `bundle.rs::roster` uses `key#ordinal`; verify homograph identity rather than trusting order alone. Intentional intersections must report exclusions on both sides.
3. Fix the root README and shared `report.rs` wording: family-based split, separate scored and shipped fits, precise supplied-input policy. Explain the pinned-list requirement in `xtask/src/main.rs::measured_build` without exposing the lists. Keep build and usage instructions separate.

**Exit:** same inputs give the same choices; a deliberately omitted language or renamed cell fails strict comparison; Headword predictions are unchanged by sampler-only work. Keep a short note explaining the break in historical Given scores. If these tasks exceed the cap, finish the sampler and scope identity before adding any research features.

**B1 checkpoint (post-#133, `c596ed87` + sampler changes).** The new policy is `mixed-fnv1a-v2`; do not compare Given scores with unversioned results as a model delta. On Google Cloud, 500 synthetic 120-cell entries per condition gave 487 → 6 neighboring pairs on dense tables and 411 → 21 on tables with every third cell present (neighbors among eligible cells). A temporary fold-2 probe on repository fixtures used one fitted grammar per part for both orders. Latin noun correct/scored stayed 20/20, 18/18, 16/16. Ancient Greek verb changed 520→447/908, 517→445/905, 515→443/902. These are only three Greek verbs; the question and target identities changed even where target counts did not. No inference about corpus-level accuracy. The probe verified that `Given(k)` matched explicitly supplying the selected cells, and headword ranks and top probabilities were unchanged before and after the probe. Full scope identity, strict comparisons and corpus-level verification remain outstanding.

### C. One controlled runtime experiment (up to 8 hours; no new public API yet)

**Hypothesis:** a known form can disambiguate a missing length mark, but the runtime sometimes keeps alternatives that cannot explain the supplied form.

At `grammar.rs::unsharpened_cased`, spelling alternatives are considered separately. When `inflections(..., known)` is empty, that spelling retries without forms. Later `fixed` can still use given stems. `readings()` takes the primary spelling and does not perform the same retry. Thus a failed match is **not** proof that a branch is invalid. Measure it before changing it.

- Start on post-#133 fold 2. Cross `Headword` vs `Full` with zero vs one supplied form, keeping supplied form spelling and cell identical. Score the same remaining non-lemma cells in all four conditions. Run a caller example through a generated crate as well. Log by entry whether all, some or no spelling branches explain the supplied form, before and after stem repair. Include listed forms, compounds and contradictions.
- First compute an optimistic bound: with perfect decisions only on the implicated entries, could at least one point of strict top-1 be recovered? If not, stop before implementing. Otherwise try **one** policy: prefer branches that can produce the given form when at least one can; retain the existing fallback when none can. Preserve listed overrides, stem repair and probability accounting. Do not introduce a language switch.
- Primary target: Latin noun, **unmarked headword + one supplied form**. Proposed keep bar: ≥1 point on fold 2, positive form-weighted and equal-entry gains on the single frozen fold-3 confirmation, no change to unassisted answers and no material regression in other assisted categories. Report unexpected changes individually. Test contradictory evidence, agreement with a non-primary spelling, and no-evidence equivalence. Do not count the supplied cell as a win.
- Only then consider which question to ask. Compare the best fixed cell learned on training entries, the mixed random policy, and a cell that separates plausible readings. Choose before looking at held answers or availability. Charge an unanswered question as a query with fallback to the original prediction. Use a common preselected target set disjoint from all allowed queries and report query coverage. If a fixed cell is as good, ship that simpler recommendation.

### D. Separate unassisted research from assisted performance (up to 6 hours)

For the original bare-headword target, first refresh **Greek verb** fold-2 counts after #133. On the same target cells, divide errors into absent from candidate set, present but below first, and correct only with additional evidence. Cross-tabulate these properties; they can overlap. For absent forms, group by the first failed construction step (prefix, stem, transformation, ending or accent). Trace the affected entries and compare how many distinct families support each proposed change. Reuse the existing A6 diagnostic approach, not its pre-A10 counts.

Select at most one mechanism whose recoverable mass exceeds the agreed bar and whose decision needs only training data and a headword. For a sound-law hypothesis, replay the same grammar with that law disabled and count both fixes and breaks on final candidates, including multi-piece alternatives. Require a replicated +1 point on the declared target, report effects on full spelling, coverage, exceptions, compile cost and runtime. If no mechanism qualifies, stop. An assisted gain is never a bare-headword gain.

### E. Park B5 unless benchmark research is the next priority

The five languages with both results in the saved VM snapshot give +79 development / +76 validation rows, not +79 / +110 on a common roster. Sanskrit −12 already fails the guardrail. The incomplete test log is not a diagnosis. No more threshold tuning.

If resumed: recover the exact split or label a new one and rerun both sides. Group by the normalized lemma key; `xtask/src/sig23.rs::run` already rejects overlap. Resolve 26,334 vs 26,354 and 23,053 vs 23,047 with manifests, not assumptions. Isolate syllable features first. Only test reranking if still justified: exclude the outer fold from **every** inner candidate generator and the incumbent selection, not just `CrossFit::of`'s final scorer. Mutate an outer fold's answers and recompute the complete pipeline; its own predictions must not change. Compare with the deployed incumbent. Require passing tests, all 27 development sets, ≥50 net rows, ≥60% transfer on the same declared roster and no development drop over three rows. Leave the official test consumed.

## 3. Evidence discipline and reproduction

Keep mechanisms general, symbolic and pure Rust. No edits to extraction-pin inputs. No tuning on tenth 0, `--final`, sealed data or official test results. Fold 2 for development, fold 3 once per frozen decision. `dev_of(2)` in `crates/flexion-train/src/corpus.rs` returns 3; use an explicitly separate calibration partition for any development comparison requiring fitted trust, or quick mode with no calibration for both sides. Previously inspected folds are replication evidence, not pristine tests. Report paired form gain, mean per-entry gain, better/worse entries and uncertainty resampled by family. Use the approved remote workflow for builds; do not launch a long run without the required approval.

Audit data: `~/.cache/flexion-80plus/bundles/a9/` (local historical artifacts, not shipped). SHA-256:

- `new-latin-f2.bundle`: `e5328f1949095c581bbca1c8088501e47174f41a5157c398a46d8b51b12ed4ca`
- `new-grc-f2.bundle`: `1b1cef65a8f8b239ade13b1050b50345aba977bf37dc55d8e618caf80ede148c`

To reproduce the sampler audit, stream the gzip JSON lines by `Part`. For each entry with `Given(3)`, let `S` be the Full scored cell IDs minus lemma cell 0 for these six groups. Recover each supplied set as `S − scored(Given(k))`; check the sizes 1, 2, 3 and nesting. Recompute the three minima from the roster ID with its last `#ordinal` removed. The expected number of adjacent first pairs is the sum over entries of `2 × count(i in S where i+1 in S) / (|S| × (|S|−1))`. For matched accuracy use strict `rank == 0` on the intersection of all five reported scopes, additionally intersected with `Given(2)` and excluding the lemma. For the fallback replay use `Floor.right − Headword.letters` where `Headword.top < 0.5` on the full two-way intersection. Do not compare these archived rates directly with current main or use them as release thresholds.
