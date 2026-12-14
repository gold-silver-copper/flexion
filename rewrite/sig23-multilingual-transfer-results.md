# Multilingual transfer — abstract shape pilot

Protocol, 2026-12-14 UTC, before new scores. Baseline `6d2d1420` plus the uncommitted research tree. Use the original frozen split and archived `afb` reduced-development candidates. `amh`, `arz`, `bel` donate only nonreserved training examples, dropping target development and reserved key collisions. No donor predictions. One hour on box2. No reserve scoring.

Use counts of (copy fraction in quarters, changed spans capped at three) conditioned on part of speech. Compare ordinary B, local counts, local plus all donor counts, and local plus donor counts with parts deterministically permuted within donor (hash order, cyclic shift by one). Same table dimensions; each training row votes once. Hold candidate union and counterfactual repair fixed. Switch from the pre-repair vote only for a unique best candidate with more than twice the vote's count after add-one smoothing; abstain on missing shapes, absent votes or ties. No threshold search. Count changes, fixes and breaks on all 1,000 rows and disagreement against local. A positive net gain over B and both controls would motivate further testing, not establish transfer. No per-part admission or production change.

## Pilot result — reject this override

The Rust pilot checked the pinned data and ordered manifest for each source and matched every archived target lemma, bundle, part and answer key against the development roster. Used 8,976 local rows and 26,875 donor rows (`amh` 8,925, `arz` 8,920 after excluding 79 key collisions, `bel` 9,030). The permutation changed 3,813 donor part assignments, preserving each donor's part totals. Most assignments remained the same, so this is a weak negative control.

| Arm | Changes vs B | Fixes | Breaks | Correct / 1,000 | Disagreements vs local |
|---|---:|---:|---:|---:|---:|
| B | 0 | 0 | 0 | 801 | — |
| Local | 154 | 2 | 124 | 679 | 0 |
| Pooled | 278 | 0 | 222 | 579 | 330 |
| Shuffled donors | 256 | 0 | 201 | 600 | 308 |

The pooled override lost 100 correct answers against local and 21 against shuffled. Even without donors the override was destructive. A frequent edit shape for a part of speech need not be correct for a particular grammatical bundle. This does **not** test whether multilingual features help a trained conditional model. Do not expand this rule or retune its threshold. For the next independent trial, compare a learned local feature with its shared counterpart while keeping the original vote available and measuring abstention. No full sweep, speed or deployment claim.

Private reproduction: `~/.cache/sig23-pilot-6d2d/` holds the experimental `study.rs` overlay, `study/transfer.rs` (archived as `transfer.rs`), invocation `run-transfer` and `transfer.log`. Use an isolated research checkout and the original manifest and `afb.dev.json`. No rejected predictor is installed.

## Learned transfer protocol — frozen 2026-12-14 UTC before fitting

Use the original roster, previously archived outer and double exclusions, and only pinned training pairs for donor statistics. No donor models or literal donor realizations. Remove reserves before constructing profiles. Conservatively exclude donor keys involved in cross-condition collisions (canonical keys or raw lemma, case-folded to lowercase and stripped of combining marks), including development and reserve identities. Disallow donation across Hebrew variants, even if not matched. Exclusion uses identities only. Recompute local profiles on each fit complement: two excluded folds when generating selector training features, one for outer scoring. Similarity comes only from the corresponding teaching distribution. Use outer predictions to train the final selector only for qualifying arms. No external, official test or reserve evaluation.

**Two mechanisms.** For each candidate align the raw surface against its lemma with the same initial edit costs as the structural study. (1) Abstract events: copy fraction, insertion/deletion/substitution frequencies, boundary placement and repetition. (2) Ordered structure: coarse changed-run types with boundary roles, neighbors and intervening copy distance. Estimate conditional event frequencies by grammatical atom versus marginal frequency with smoothing. Bin the resulting log association and let the target's local averaged perceptron learn its weight, rather than overriding the vote. Preserve the local-character baseline's 2¹⁸ weights, three passes, margin, fixed proposals, counterfactual repairs, tie handling and fallback. Use the full roster, without the separate common-mask diagnostic. No labels at inference.

For each mechanism compare local-only profiles, local bootstrap with the same number of additional rows as uniform donors, all donors, within-donor permutation of grammar assignments preserving marginals, four nearest donors by L1 distance on normalized abstract event histograms, four deterministic random donors and permutation within the nearest four. Freeze donor sources by identity rules only. Primary claim: uniform sharing beats B, local, resampled and shuffled; nearest must also beat random, nearest permutation and uniform. Require ≥50 net outer fixes over B, positive Δ27 over all required controls and positive vs B without the largest winner. Treat the original unaugmented local model as an additional comparator. Report the 25-condition sensitivity separately. Only passes advance to hierarchical ablations and one reduced development check. Require ≥50 development net fixes, positive 95% paired key lower bound vs B, positive without best and continued superiority to controls. Report strict per-part criteria separately. Stop on two failed mechanisms, no tuning, no promotion. Development has previous exposure; paired 2,000-draw whole-key and grouped-language resampling is descriptive. Budget: box2, six concurrent target jobs, ≤1 hour each and two hours overall; no new base fits, spend or reserve access.

### Implementation and audit

The abstract profile uses copy fraction in quarters, operation counts capped at three, any adjacent output repetition and changed boundary flags. The ordered profile uses change count capped at four, run index capped at three, four change types (insert, delete, equal length replacement, other), two edge flags and adjacent pairs with copied distance capped at three. Events are binary per training pair. No literal edit, context or donor identity enters the transferred counts. Literal local features still belong to the target selector.

For an event with `f` occurrences in `N` rows let `p=(f+1)/(N+2)`. For each requested grammatical atom taught by `n` rows with `k` occurrences, use `log2((k+16p)/((n+16)p))`. Average over atoms and events, round to quarter bits, clip to ±2 bits, and fire the bin alone and crossed with the requested bundle. The selector learns these weights on inner predictions. Nearest donors use L1 on smoothed event rates, computed separately by profile. Shuffles rotate complete atom sets by one after deterministic hash ordering within source. The bootstrap uses as many additional row draws as all donors; multiplicities are accumulated, so evidence counts, not wall time, match. The four-source controls match source count, not necessarily row count.

Of 243,039 discovery rows, 11,379 were excluded from donation by the global collision screen. An independent identity check found no partially excluded canonical key. Target-local training still used the normal complement. Each target had 26 potential donors (25 for either Hebrew condition). All 432 baseline evidence files passed their archived hashes. The Rust experiment checked pinned rosters, shuffled marginal equality, excluded-label mutation, abstract renaming, and parallel Hebrew exclusion. Every unaugmented local prediction reproduced its archived counterpart. The `afb` report repeated identically with `FLEXION_THREADS=1` and `2` (selector loops themselves are serial).

## Transfer results — stop after two failed mechanisms

On 243,039 outer questions, every pooled arm improved over B but **none beat the same feature trained locally**. The correct comparison for the transfer claim is not pooled vs B: that changes both representation and data. All profiles below use the same target selector. The original unaugmented local selector gained 130 rows over B (+0.0541 points).

| Source | Abstract fixes / breaks | Net | Δ27 | Ordered fixes / breaks | Net | Δ27 |
|---|---:|---:|---:|---:|---:|---:|
| Local | 2,220 / 1,861 | +359 | +0.1482 | 2,445 / 1,921 | +524 | +0.2160 |
| Local bootstrap | 2,199 / 1,895 | +304 | +0.1255 | 2,502 / 1,961 | +541 | +0.2232 |
| Uniform | 2,161 / 1,865 | +296 | +0.1223 | 2,334 / 1,879 | +455 | +0.1877 |
| Uniform shuffled | 2,182 / 1,877 | +305 | +0.1259 | 2,329 / 1,883 | +446 | +0.1839 |
| Random four | 2,189 / 1,903 | +286 | +0.1181 | 2,306 / 1,958 | +348 | +0.1436 |
| Nearest four | 2,145 / 1,880 | +265 | +0.1097 | 2,295 / 1,914 | +381 | +0.1573 |
| Nearest shuffled | 2,166 / 1,834 | +332 | +0.1369 | 2,283 / 1,822 | +461 | +0.1900 |

Uniform minus local lost 63 net abstract and 69 net ordered answers, regressing in 14 and 13 conditions respectively. Nearest lost 94 and 143, each regressing in 17 conditions. Even where nearest beat random (ordered, +33), it lost to its own permutation (−80). Uniform vs local on questions with 0, 1, 2, 3 and ≥4 distinct teaching keys for the requested bundle: abstract −3, −3, −1, +5, −61; ordered 0, +2, +1, +3, −75. Just 9,402 rows had support below four. These small subgroup counts do not establish useful transfer to rare bundles.

### Per-condition fixes / breaks relative to the matched local profile

Positive transfer means the first number exceeds the second, not simply that the model improves over B. All conditions, not just the winners, are included.

| Code | Abstract uniform | Abstract nearest | Ordered uniform | Ordered nearest |
|---|---:|---:|---:|---:|
| afb | 121 / 111 | 112 / 130 | 141 / 146 | 130 / 140 |
| amh | 64 / 55 | 65 / 47 | 49 / 49 | 48 / 56 |
| arz | 72 / 69 | 60 / 54 | 81 / 84 | 94 / 75 |
| bel | 56 / 66 | 50 / 64 | 66 / 66 | 59 / 79 |
| dan | 43 / 36 | 57 / 47 | 71 / 60 | 58 / 46 |
| deu | 20 / 23 | 15 / 19 | 26 / 26 | 30 / 29 |
| eng | 7 / 5 | 7 / 5 | 9 / 14 | 10 / 10 |
| fin | 36 / 41 | 44 / 30 | 49 / 41 | 54 / 43 |
| fra | 25 / 18 | 18 / 15 | 18 / 18 | 19 / 20 |
| grc | 3 / 4 | 0 / 5 | 4 / 5 | 2 / 7 |
| heb | 83 / 72 | 77 / 86 | 94 / 79 | 76 / 82 |
| heb_unvoc | 37 / 51 | 46 / 55 | 48 / 64 | 52 / 65 |
| hun | 10 / 17 | 15 / 18 | 16 / 7 | 16 / 20 |
| hye | 13 / 11 | 15 / 18 | 8 / 13 | 9 / 16 |
| ita | 8 / 10 | 6 / 8 | 4 / 16 | 0 / 9 |
| jap | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| kat | 22 / 20 | 24 / 26 | 23 / 38 | 21 / 31 |
| klr | 86 / 91 | 82 / 83 | 83 / 101 | 77 / 86 |
| mkd | 19 / 33 | 12 / 29 | 24 / 26 | 28 / 26 |
| nav | 110 / 127 | 123 / 124 | 135 / 173 | 122 / 171 |
| rus | 27 / 23 | 19 / 22 | 26 / 28 | 17 / 23 |
| san | 78 / 87 | 70 / 78 | 90 / 83 | 91 / 92 |
| sme | 93 / 97 | 104 / 154 | 143 / 131 | 113 / 147 |
| spa | 13 / 17 | 15 / 13 | 21 / 20 | 21 / 19 |
| sqi | 9 / 34 | 15 / 23 | 12 / 23 | 13 / 19 |
| swa | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| tur | 23 / 23 | 37 / 29 | 27 / 26 | 30 / 22 |

### Paired uncertainty and decision

Macro percentage points, 2,000 paired draws of whole keys within conditions and separate language-block draws grouping Hebrew. Δ25 omits both Hebrew variants. “Without best” omits the largest positive condition for that contrast. No multiple-comparison correction.

| Profile and source | Against | Δ27 | 95% keys | 95% languages | Δ25 | Without best |
|---|---|---:|---|---|---:|---:|
| Abstract uniform | B | 0.1223 | [0.0347, 0.2075] | [-0.0729, 0.311] | 0.0945 | 0.0651 |
| Abstract nearest | B | 0.1097 | [0.0183, 0.1956] | [-0.1235, 0.3269] | 0.0875 | 0.0502 |
| Ordered uniform | B | 0.1877 | [0.0956, 0.2726] | [0.0146, 0.3721] | 0.1312 | 0.1376 |
| Ordered nearest | B | 0.1573 | [0.0639, 0.2424] | [-0.0387, 0.3514] | 0.1064 | 0.1022 |
| Abstract uniform | local | -0.0258 | [-0.0695, 0.0166] | [-0.0594, 0.0058] | -0.0266 | -0.0315 |
| Abstract uniform | matched shuffle | -0.0036 | [-0.0465, 0.0377] | [-0.0428, 0.0325] | -0.0003 | -0.0088 |
| Abstract nearest | local | -0.0385 | [-0.0842, 0.0061] | [-0.0921, 0.0092] | -0.0336 | -0.0477 |
| Abstract nearest | matched shuffle | -0.0273 | [-0.0729, 0.0186] | [-0.1232, 0.0433] | -0.0264 | -0.0352 |
| Ordered uniform | local | -0.0283 | [-0.0786, 0.0172] | [-0.076, 0.0089] | -0.0302 | -0.0359 |
| Ordered uniform | matched shuffle | 0.0037 | [-0.0388, 0.0488] | [-0.0475, 0.0592] | -0.0169 | -0.0086 |
| Ordered nearest | local | -0.0587 | [-0.1083, -0.0132] | [-0.1157, -0.0072] | -0.055 | -0.0691 |
| Ordered nearest | matched shuffle | -0.0328 | [-0.0782, 0.012] | [-0.0922, 0.0145] | -0.0421 | -0.0392 |

Only the nearest ordered profile showed a negative difference against local with both intervals entirely below zero. The other negative point estimates do not prove that sharing is harmful. The experiment rejects these pooling rules for advancement, not multilingual learning in general.

**Stop:** no hierarchical ablations, development confirmation, deployment benchmark or reserve comparison. The strict admission and cost gates were not reached. Neither local profile nor the bootstrap was a selectable challenger. Future work should isolate whether the ordered local profile adds anything over the earlier linked model on the same eligible parts before returning to pooling.

**Reproduction:** `~/.cache/sig23-share-6d2d/ledger.md` records the private Rust overlay, scripts, source snapshot, commands, hash lists, inputs and 27 verified reports. Each selector uses 2 MiB for weights plus 2 MiB for averaging, excluding profile tables and cached evidence. The 27 bundled selector jobs logged 106.7 seconds summed across conditions for the in-process experiment (excluding input setup before the timer and output serialization). This is neither end-to-end training cost nor a quiet-machine speed comparison. The serial compiler check peaked at 1,324,380 KiB across 12 generated crates using Python child RSS, not hosted CI. Workspace tests, 121 research-enabled xtask tests, four Python tests, formatting, Clippy, Rust 1.88 locked checks and plain vs research offline consumer equivalence passed. The experimental overlay was tested separately; no deployed code or generated grammar changed.
