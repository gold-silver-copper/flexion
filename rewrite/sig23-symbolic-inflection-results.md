# System B — symbolic inflection campaign

**Decision: keep current B.** The best admitted change fixed three development answers and broke one, all in one condition. It missed the +50 screen by 48 rows. Neither candidate selection nor training alignment passed. Stop after those two failures: no finalist, no reserve evaluation and no shipped change. Full-training B scored **85.359% development**, not a new test record. The per-condition table and reproducibility notes are below.

## Protocol frozen 2026-12-14 UTC before new scores

Baseline `6d2d1420ca97bd7edf065c06bef7e65d03a5b7dc` plus pre-existing dictionary census work, prompts and literature. The old development totals (23,053 vs 23,047) and old validation sizes (26,334 vs 26,354) lack demonstrated matching manifests here; retire them rather than inferring a gain. No B5 recovery. No official test, stored test outputs, sealed data, external lexicon or assisted queries.

**Roster.** Verify the 54 pinned training and development files. Within each condition compute the existing case-sensitive base spelling key before learning. Order distinct training keys by domain-separated hash then key, reserve the first ceiling tenth, and round-robin the rest over five discovery folds. Keep all parts and spellings with the same key together. Freeze identities and order for all conditions before fitting. Development must be disjoint. Never train discovery models on reserved rows. Full-training B is a separate audit. These training rows have prior exposure: this is internal replication, not an external test.

**Measurement.** Match complete ordered rosters. Primary: macro average of the 27 per-condition NFC exact-match rates; gaps are errors. Also report 25 excluding both Hebrew variants. Refit all stages on the complement for each outer fold, with learned selection using only inner excluded-key predictions. Require label-mutation invariance, plain vs captured identity and deterministic ties. Separate pre-repair losses, deployed alternatives, legal but absent paths, proven impossibility and unknown. Score eligibility and abstention as observed, not forced shadow deployment. Inspect a rescue and counterexample privately. Compare correct and wrong predictions by input novelty, support, part, copy and edit structure; labels are diagnostic only.

**Order and stop rules.** A: if even perfect choice would not recover 50 development rows, skip selection. Otherwise compare fixed directional winners plus incumbent then full union; rank consensus, legal forced scores and regularized preference with abstention against unchanged voting and repair. B: count predicted-script mismatches with correct surfaces; compare skipping these, equal-count neutral skips and economical ties. Require at least 1% of updates ambiguous to pursue a dynamic expert. Test paradigm-supported alignment separately. C: if ≥10% of misses involve multiple edit spans and their error rate exceeds single-span by ≥5 points, test region and class features independently, jointly and vs matched local capacity. D/E only if correlated residual losses or search failures warrant, with matched controls and separate multilingual accounting. No adding overlapping rescues. Stop after two consecutive failed mechanisms.

**Decision.** Keep existing per-part gates. Require ≥50 net development fixes, positive reduced-fit macro gain, no condition losing >3 rows. Lock one qualifying finalist before one reserve comparison at identical training budget. Require positive transfer ≥60% of reduced-fit development point gain. No finalist means no reserve opening. Report paired 95% percentile intervals (2,000 deterministic whole-key draws within condition), grouped-Hebrew language sensitivity, largest winner removed, damage and coverage. Target ≥1.5 full-development points with positive reserve lower bound and positive gain excluding largest winner. No production promotion. Record time, peak RSS and size; limits 2× training and 1.25× prediction on matched hardware. Use approved servers only, bounded to under ten minutes per run pending explicit longer-run permission. Private ledger and run details outside Git.

### Fixed selection controls (before reading pilot outcomes)

Keep the deployed vote as abstention, and evaluate the existing repair on each candidate separately. Rank control: sum reciprocal one-based directional ranks (missing contributes zero). Forced control: require legal scores in both directions; center each score at its direction's score for the vote and scale by that direction's full score range (minimum denominator one), then average. Both controls compare the two winners plus pre-transducer incumbent first, then the complete observed union, retaining the vote on ties and missing evidence. These ungated counterfactuals diagnose damage; no deployment or selection from one fold. A learned judge would need complete nested out-of-fold evidence and the same per-part gates before development screening.

## First bounded pilot — not a development or transfer result

[Operator commands](../docs/sig23-research.md). All 54 input checksums passed. The 27 training files contained 269,922 rows and 20,341 condition-local canonical keys; reserved 26,883 rows (2,036 keys), leaving 243,039 discovery rows. The pilot note originally assumed 10,000 per condition; `heb` actually contains 9,922. This corrects prose, not a roster change. No canonical-key overlap with development within condition. The reserve has not been scored.

Use the alphabetically first condition, `afb`, fold 0, for a bounded real-pipeline check. Trained on 7,240 rows / 1,724 keys, scored 1,736 / 432. Ordinary batch and captured singleton answers agreed on every row. Both directional lists were present throughout. B used NFD consensus voting on 960 queries and NFD balanced voting on 776. No gaps. The two directional lists intersected on 1,687 rows. There were 20,607 distinct proposals counted within questions, not globally.

| Decision | First or perfect-choice count | Rate |
|---|---:|---:|
| Deployed reduced-fit B | 1,377 | 79.32% |
| Perfect choice with both firsts, incumbent and abstention | 1,495 | 86.12% |
| Perfect choice with all observed alternatives, including unchanged repair | 1,636 | 94.24% |

Of 359 errors, 259 (72.14%) had a correct alternative; 78 others had a demonstrated legal directional path; 22 remained unresolved. None were proved impossible or lost during repair. Of the 259, 11 had the answer only in the forward list and 34 only in the backward list, excluding flat candidates and incumbent. For the 1,118 queries where the firsts agreed, 158 were wrong (14.13%); when they disagreed, 201/618 were wrong (32.52%). Disagreement signals risk, not which answer to choose.

| Ungated diagnostic vs B | Changed proposals | Fixes | Breaks | Net |
|---|---:|---:|---:|---:|
| Winners + incumbent, rank | 183 | 36 | 100 | −64 |
| Winners + incumbent, constrained | 300 | 46 | 193 | −147 |
| Full union, rank | 183 | 36 | 100 | −64 |
| Full union, constrained | 382 | 48 | 251 | −203 |

Neither approach is a supported replacement. The first legal path is not a best-score path. Of 41,214 directional candidate scores, 37,422 were available; the remaining 3,792 were unknown, not zero. Inspection found both a correct rank override and a damaging override preferring one directional winner over a shared lower proposal. Full forced scoring could even undo agreement between both firsts. Do not retune on this pilot.

Across nested and final training fits 621 of 120,189 updates (0.52%) gave the same surface via a different script. Two or more diagnostic edit spans occurred in 305/359 misses and 947/1,377 successes. Their pooled error rate was 305/1,252 (24.36%) vs 47/430 (10.93%) with one span. These label-derived strata are not predictors, and this one condition cannot decide the global A–C gates.

**Verification at the pilot checkpoint:** workspace tests and doctests, Rust 1.88 locked workspace and research checks, 63 SIGMORPHON tests with research enabled, two Python controls tests, xtask research Clippy (debug and release), formatting, and the external offline consumer comparison passed. Serial clean debug builds of all 12 language packages recorded a maximum child RSS of 1,309,976 KiB using Python `resource`, below 1,536 MiB; not the authoritative GNU time CI job. Reproduction logs and roster kept privately; temporary server files removed.

## Full campaign protocol supplement — before aggregate outcomes

Long runs approved 2026-12-14 UTC. The two static controls are variants of A, not two failed campaigns. Keep the frozen roster and do not tune around the `afb` pilot. Use one worker per fit for parallel screening. For an outer fold i, train the preference judge using each other fold j predicted by B with **both** i and j excluded. The same pair fit can supply the reverse nesting with the labels routed separately. Development uses a judge fitted on all five single-exclusion reports. Gate per part with the transducer's existing fold and lemma requirements; no selection on development labels. Compare two pools (directional firsts plus incumbent, full union), same repair. Use fixed regularized pairwise preferences vs the deployed vote; default to the vote on ties or insufficient evidence. Baseline and challenger outputs must match their roster before calculating deltas. Never reinterpret repeated CV events as independent lemmas.

B: retrain from identical input order with (i) all equivalent scripts skipped, (ii) equal-count deterministic control within each directional fit, and (iii) only equally cheap or cheaper correct scripts skipped. For control counts replay the skip learner on the **same fit**, not a quota taken from another part or fold. Reject a mismatched control. Preserve the averaging clock. Compare a separate within-training-key alignment intervention. The learned judge and B are the first two mechanisms for the stopping rule, regardless of the number of ablations. Diagnostics are not admissions.

The pilot measured 0.52% equivalent updates; the global trigger is the pooled fraction across the 27 reduced development **fits**, not the number of repeats in the five discovery folds. If it reaches 1%, test a separate bounded training expert. Alternate an empty prefix with a deterministic prefix of the predicted script across epochs. Minimize five times target edit distance plus non-copy edits; leave equally good complete predictions alone. Preserve ordinary alignment when the bounded expert cannot certify a valid optimum. This is a structured update, not a replication of neural imitation learning. No exposure of the labels to decoding.

## Full-training baseline audit

`cargo xtask sig23 all --dirty --lanes 10` completed on the pinned 27,000 development questions. The manifest identifies `6d2d1420ca97bd7edf065c06bef7e65d03a5b7dc` with local changes. B scored **23,047/27,000 (85.359%)**, generic B 23,036 (85.319%) and our suffix rules 18,364. On 25 conditions B scored **21,312/25,000 (85.248%)** and generic B 21,301 (85.204%). This reproduces the lower of the two historical B totals, not the provenance of the 23,053 run. No claim about the old validation splits follows. The full vs reduced teaching difference is not an experimental improvement. Neither development score can be compared directly with the papers' test scores.

## Reduced-training development census — all 27 conditions

All 27,000 questions were scored once in their original order, one gap counted wrong. B scored 22,935 (84.944%; 84.956% on 25 without Hebrew). The 4,065 misses partition into 7 correct pre-repair answers lost, 1,855 other correct alternatives, 932 demonstrated reachable edits outside the returned lists, 2 proved impossible in both deployed directions, and 1,269 unknowns. A negative is not proof of impossibility if the model is missing, normalization can admit another representation or the search hit its cap. **Perfect choice with repair unchanged could rescue 1,849/4,065 (45.49%)**, including the option to leave the answer alone. That is 24,784 correct (91.793%). Before holding repair fixed, the full union contained 24,797 (91.841%) vs 23,589 (87.367%) for the directional winners, pre-transducer incumbent or abstention. These ceilings overlap; do not add them. Flat alternatives count only where the deployed path actually reached the flat table. There were 166,032 distinct proposals counted within questions, 268 exclusive forward and 237 exclusive backward rescues. Of the attempted constrained scores, 257,847 succeeded, 24,092 were unknown and 805 were proved impossible.

| Ungated control | Proposed changes | Fixes | Breaks | Net |
|---|---:|---:|---:|---:|
| Winners + incumbent, rank | 1,046 | 172 | 464 | −292 |
| Winners + incumbent, forced | 2,210 | 268 | 1,236 | −968 |
| Union, rank | 1,046 | 174 | 464 | −290 |
| Union, forced | 3,285 | 333 | 2,058 | −1,725 |

Both directional lists existed for 13,126 questions; 12,046 had an intersection. When the two first choices disagreed, B erred on 1,624/4,340 (37.42%) vs 773/8,786 (8.80%) with agreement. This identifies risk but the controls show why overriding the vote is dangerous. Noun, verb and adjective errors were respectively 1,207/7,281, 2,463/15,982 and 395/3,737. Unseen lemma characters: 54/736 vs 4,011/26,264 otherwise. Bundle support in distinct teaching keys: zero 25/373; 1–3 keys 33/373; 4+ keys 4,007/26,254. Conditions with <500 training keys had 2,808/17,000 misses vs 1,257/10,000 with ≥500. The ≥15 training rows/key split produced the same grouping; there is no independent effect estimate here.

**Label-only diagnostics.** Less than half the lemma copied: 330/618 misses vs 3,735/26,382 otherwise. Zero, one and two-or-more changed spans: 59/2,124, 1,444/15,330 and 2,562/9,546. Multi-span forms account for 63.03% of misses and have 26.84% errors vs 9.42% with one span. This clears C's association threshold but not the separate stop rule. Across fit events 36,594/2,347,614 (1.56%) mismatched scripts produced equivalent surfaces. This **triggers** the extra dynamic-expert arm of B. The pilot alone would have led to the opposite decision.

## Excluded-key results and decisions

Five outer folds per condition covered all **243,039** discovery rows. B got 199,851 right; the 43,188 errors comprise 42 repair losses, 17,174 alternatives, 9,162 reachable, 77 impossible and 16,733 unresolved. With repair held fixed, a perfect choice could recover **16,966 (39.28%)**. There were 97 gaps. The following are condition means, not pooled ratios:

| Discovery | B first | Winners + incumbent | All observed | All, repair fixed |
|---|---:|---:|---:|---:|
| 27 | 82.2417 | 84.5753 | 89.3301 | 89.2270 |
| 25 | 82.2303 | 84.3229 | 89.0560 | 88.9447 |

### A — a better judge?

A 21-coefficient logistic preference model compared each alternative to the pre-repair vote. Inputs included reciprocal ranks, relative beam and forced scores within each direction, missingness, agreement, incumbent and flat support, and candidate-only copy/edit structure. Fixed before the nested comparison: row-balanced informative pairs, L2 coefficient 0.01, 80 full-batch steps of 0.5, require a preference logit above 0.25 to change the answer. Each option retained its own counterfactual repair. The outer judge never saw training examples generated using its outer keys. Ten double exclusions per condition supplied both directions of that nesting; the final judge learned from the five single-exclusion reports. Require adequate part sizes, all five folds non-losing, ≥3 and ≥0.5 percentage points pooled gain, at least two winning keys and 2× winning ≥3× losing keys, as in B. All comparisons include noneligible answers unchanged.

| Pool | Outer fixes / breaks, before gate | Development fixes / breaks, before gate | After gate | Unchanged development outputs |
|---|---:|---:|---:|---:|
| Directional winners + incumbent | 482 / 410 | 79 / 58 | 3 / 1 | 26,995 |
| Full union | 2,442 / 3,622 | 332 / 414 | 0 / 0 | 27,000 |

Only `afb` adjectives and `arz` verbs passed for the small pool. All five changed development outputs were in `arz`; one changed from wrong to another wrong answer. Inspection found both a rescue and a regression choosing the forward winner absent from the reverse list. No part passed for the wide pool. A high ceiling did not produce a safe judge; even ignoring the gate would not clear +50. The constrained control lost 1,725 answers net, so a more expensive exact-score replacement or a path-summing probabilistic model is not supported by this experiment.

### B — equivalent scripts and training alignment

We retained the operation inventory and averaging clock. `skip` omitted updates on identical emitted forms; `economical` also required no increase in non-copy edits. `neutral` periodically skipped mismatches irrespective of output, using a shadow `skip` refit for that exact training call. The first Russian control was rejected for a quota deficit of 39: skipping itself changes subsequent training. **Protocol deviation:** after that failure we added one deterministic fallback, replaying a deficient directional fit from scratch with its first N mismatches skipped. One such replay was needed. Reject any remaining mismatch. Quotas match per directional shadow, not globally: learned part admission and early termination change which fits run. The fallback is biased toward early updates. The control is not evidence that a specific number of omitted updates causes a gain.

`Siblings` shifted deletion across repeated equal letters only when other training forms favored preserving the other position (1,984 shifts). This is a narrow alignment tie test, not full paradigm induction. The expert alternated empty and predicted prefixes, completing against the remaining input with a dynamic program for five times edit distance plus non-copy cost. It used a relaxed optimum only with a legal witness; 1,372 cases fell back. Tiny cases including a wrong prefix were checked against exhaustive enumeration. It preserved 1,752,678 predicted paths tied for optimum. Counts are repeated fit events. Inspection showed both corrections and damage even **without** a change of transducer policy: 155/179 for skip, 123/153 economical, 31/52 siblings and 183/207 expert. These tests do not justify calling the existing single-script update a bug.

### Matched reduced-training development effects

Deltas in percentage points. Intervals are paired 95% percentiles from 2,000 resamples, first resampling canonical keys within condition, then separately resampling language blocks with Hebrew together. Neither corrects for exploratory comparisons. Last column removes the condition with largest net gain. No arm clears the threshold; intervals spanning zero do not establish equivalence.

| Arm | Fix / break | Net | Δ27 [keys] | Language interval | Δ25 [keys] | Worst condition Δ rows | Δ27 without best |
|---|---:|---:|---|---|---|---:|---:|
| Winners judge | 3 / 1 | +2 | +0.0074 [−0.0076, 0.0267] | [0, 0.0231] | +0.008 [−0.0082, 0.0289] | 0 | 0 |
| Union judge | 0 / 0 | 0 | 0 [0, 0] | [0, 0] | 0 [0, 0] | 0 | 0 |
| Skip | 269 / 286 | −17 | −0.0630 [−0.3169, 0.2010] | [−0.3692, 0.2423] | −0.056 [−0.3251, 0.2008] | −25 | −0.1500 |
| Neutral control | 285 / 313 | −28 | −0.1037 [−0.3940, 0.1646] | [−0.3483, 0.0769] | −0.132 [−0.4224, 0.1494] | −24 | −0.1462 |
| Economical | 244 / 269 | −25 | −0.0926 [−0.3121, 0.1125] | [−0.2423, 0.0536] | −0.084 [−0.3122, 0.1428] | −12 | −0.1308 |
| Siblings | 70 / 115 | −45 | −0.1667 [−0.3403, 0.0219] | [−0.4077, 0.0037] | −0.180 [−0.3675, 0.0237] | −22 | −0.1769 |
| Expert | 305 / 325 | −20 | −0.0741 [−0.3170, 0.1696] | [−0.2654, 0.0926] | −0.108 [−0.3423, 0.1390] | −11 | −0.1077 |

### Per-condition development results

Each condition has 1,000 questions. Full and reduced are counts correct for B; Alt and Path are disjoint reduced-fit misses with a returned alternative or a demonstrated non-returned path. Remaining columns are **net rows vs reduced B**, not vs full. W = admitted two-winner judge. The admitted wide judge changed no outputs anywhere. Ctrl = neutral.

| Code | Full | Reduced | Alt | Path | W | Skip | Ctrl | Economical | Siblings | Expert |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| afb | 784 | 801 | 137 | 53 | 0 | -2 | -2 | -8 | 0 | 2 |
| amh | 894 | 882 | 90 | 21 | 0 | 3 | 2 | -5 | 0 | 6 |
| arz | 843 | 851 | 91 | 46 | 2 | -4 | -2 | -3 | 0 | -3 |
| bel | 742 | 716 | 168 | 29 | 0 | -3 | 1 | 1 | 0 | -1 |
| dan | 878 | 878 | 59 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| deu | 848 | 849 | 62 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| eng | 974 | 970 | 21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fin | 891 | 891 | 53 | 27 | 0 | -10 | -3 | -5 | -6 | -10 |
| fra | 907 | 900 | 46 | 0 | 0 | 22 | 0 | 0 | 0 | 0 |
| grc | 657 | 657 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| heb | 837 | 820 | 132 | 48 | 0 | 2 | 7 | -2 | 0 | 5 |
| heb_unvoc | 898 | 876 | 85 | 9 | 0 | -5 | -2 | -2 | 0 | 2 |
| hun | 883 | 859 | 33 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| hye | 923 | 913 | 69 | 0 | 0 | 6 | 0 | 0 | 0 | 0 |
| ita | 956 | 952 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| jap | 960 | 960 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kat | 796 | 805 | 81 | 114 | 0 | -25 | 1 | 3 | 0 | 8 |
| klr | 897 | 884 | 103 | 11 | 0 | 7 | -1 | -3 | 0 | -11 |
| mkd | 943 | 938 | 37 | 7 | 0 | 5 | 3 | 7 | 0 | 3 |
| nav | 459 | 458 | 203 | 339 | 0 | -12 | -11 | -12 | -18 | -11 |
| rus | 903 | 898 | 39 | 9 | 0 | 3 | 1 | 1 | 1 | 3 |
| san | 743 | 747 | 104 | 138 | 0 | -5 | 10 | -3 | 0 | -5 |
| sme | 658 | 660 | 145 | 52 | 0 | 8 | -24 | 9 | -22 | 1 |
| spa | 942 | 949 | 22 | 29 | 0 | -7 | -8 | -3 | 0 | -9 |
| sqi | 908 | 907 | 23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| swa | 969 | 969 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tur | 954 | 945 | 36 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

## Cost, verification and handoff

Single-worker `desk` measurements for the fixed `afb` pilot (one run per arm, 1,000 predictions). Times include the complete reduced fit with internal model selection, and separately batch prediction before diagnostic replays. RSS is the high-water mark of child processes, not an allocation delta. No claim about timing on other conditions.

| Arm | Fit seconds | Predict seconds | Cumulative peak KiB |
|---|---:|---:|---:|
| B | 424.567 | 0.987 | 226,748 |
| Skip | 481.359 | 0.996 | 226,748 |
| Neutral (including shadow) | 583.903 | 0.937 | 226,748 |
| Economical | 451.438 | 0.991 | 226,748 |
| Siblings | 423.613 | 0.990 | 227,552 |
| Expert (separate process) | 425.260 | 0.929 | 227,228 |

All five refits were within the 2×/1.25× pilot limits. Each installed directional pair has 2 × 2²¹ eight-byte averaged weights (32 MiB, excluding grammar, operation lists and repair). Counting condition/part pairs observed serving beams gives 28 B, 29 skip, 26 neutral, 28 economical, 27 siblings and 26 expert, **not** simultaneous resident models. Each selector adds 168 bytes of coefficients plus part decisions. These are component sizes, not complete serialized models. No end-to-end speed claim for the offline judge: candidate capture and forced scoring are additional work; no selector qualified for a deployment-speed trial. No ordinary build enables those hooks.

All 54 pins, split exclusion, ordered rosters, capture equivalence and repair identity checked. `afb` fold 0 matched on all 1,736 rows with one and two workers. The `afb` development reports agreed across `desk` and the build server for B, and `desk` and GCP for expert. The real full audit, all 135 outer and 270 inner-pair fits and the reduced development arms completed. The funded Spot VM was deleted after verified download and the leak audit found no remaining campaign resources. No official test or transfer scoring. Workspace tests, Clippy, formatting and Rust 1.88 checks passed. The archived judge and training tests included outer-label mutation, ties, exhaustive small expert completions and control accounting. After removal of failed arms, 119 research-enabled xtask tests passed; the final CLI regenerated the same roster. The pilot's standalone consumer and substitute compiler gate were not a hosted CI run.

Reusable loss census, paired aggregation and rank/forced controls remain [documented](../docs/sig23-research.md). Failed A/B code is not deployed. Private reproduction archive: `~/.cache/flexion-sig23-6d2d-e71/` contains the run ledger, `runs/` for comparison, `cloud/runs/` for nested pairs and `reproduction/` for the experimental sources and original operator instructions. For a fresh historical replay use the archived paths over the recorded working tree in an isolated checkout, not over current working files. Use pinned inputs and distinct output paths. Keep these artifacts private.

## Stop decision

A and B both failed. The best screened result was +0.0074 points on reduced development, **403 net answers short** of the 405-row ambition on that roster. Because there is no finalist this is not an estimate of a full-fit or transfer improvement. Do not spend the reserve on a failed hypothesis. The deployed gain is zero. No threshold rescue, combination, C/D/E, outside-in generator, multilingual pooling or full-fit challenger. The absence of a new record is an experimental result, not an assertion that these other approaches cannot work.

**Next separately authorized test:** among examples with two or more separated changes, measure which *reachable* correct strings disappear during search versus lose even under constrained best-script scoring. Compare an ordered change-region feature against an equal-capacity local context feature on identical candidate lists and cost budgets. Reject if the signal vanishes controlling for input length, bundle and lemma support. Do not use gold span counts as prediction features. This targets the distinction the existing shortest-path control cannot resolve, rather than retraining another vote on the same evidence.
