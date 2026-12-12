# Flexion: supplied evidence and remaining construction errors

Reference: `2a57deee` (regeneration after #133). The production change is an **evaluation** change. The experiments below used a separate instrumented copy on Google Cloud, not a different runtime in the shipped crates. All development figures are strict top-1 on fold 2 with `try --quick`, without fitting confidence on the confirmation fold. A percentage point (pp) is a difference between percentages. Intervals below resample word families, not individual forms (2,000 paired draws). The same family can contribute many cells.

## B. Measure the same question

The old evaluator sorted raw FNV-1a hashes of the word and decimal cell number. Adjacent numbers often went together. `mixed-fnv1a-v2` mixes those bits before sorting; neither the split hash nor the grammar changes. On 500 synthetic words, neighboring pairs went from 487 to 6 on dense tables and from 411 to 21 on sparse tables. The checked-in test rejects gross clustering without prescribing a sequence.

After regenerating all 12 languages, I compared 75 part-of-speech records against the #134 artifacts. All non-`given` fields and all supplied-form denominators matched, and all 645 files outside the READMEs and measurement files were unchanged. The supplied-form statistics changed for 58 records. The differences below are changes in the questions, not improvements to the runtime.

| Clues | All scored forms | Correct before | Correct after |
|---|---:|---:|---:|
| 1 | 3,507,479 | 3,448,642 | 3,448,968 |
| 2 | 3,435,935 | 3,381,931 | 3,388,545 |
| 3 | 3,371,846 | 3,323,116 | 3,330,344 |

### Same grammar, different clues

For Latin nouns I replayed both orders against one fitted grammar, giving the fully spelled lemma in both cases. I excluded the lemma cell and each policy's supplied cells. The last columns further restrict both policies to the same target cells, excluding the union of their clues. This deliberate intersection is a diagnostic, **not** an acceptance comparison. Standard reports may also score a lemma cell when its target differs from the input.

| Clues | Targets per policy | Correct old → new | Common targets | Correct on common targets | Paired change, 95% interval (pp) |
|---|---:|---:|---:|---:|---:|
| 1 | 15,974 | 15,551 → 15,675 | 14,507 | 14,126 → 14,236 | +0.76 [+0.20, +1.35] |
| 2 | 14,343 | 14,179 → 14,175 | 11,704 | 11,574 → 11,571 | −0.03 [−0.27, +0.21] |
| 3 | 12,712 | 12,584 → 12,570 | 9,199 | 9,107 → 9,102 | −0.05 [−0.25, +0.14] |

There were 1,631 eligible entries per policy. Eleven had no remaining shared target at three clues. Even on common targets a different clue changes the task. Do not count the first row as a model improvement.

For acceptance, use `cargo xtask compare before.gz after.gz --strict` on the build machine. The trainer source fingerprint and settings are recorded to identify the competing fits; they may differ. The test fold, allowed inputs, actual teaching and calibration examples, resolved held cells, sampler, per-part schema and rosters (including family, homograph content, subgroup and supplied cells) must agree. The same scored entry/cell must have the same gold in each scope. `Given(k)` means full spelling plus the first k stored supplied cells. Old bundles remain useful for exploration, not strict acceptance. Exploratory comparisons skip `Given` when the sampler versions differ.

On two independent runs of `xtask try latin --pos noun --fold 2 --quick --given --save <file>`, `xtask compare <a> <b> --strict` paired all 77,677 observations across scopes with zero exclusions or score change. I also exercised the command on modified copies. Changes to fold, sampler, homograph fingerprint, family, clue, training mask, cell name or gold failed strict comparison, as did missing and repeated observations, an empty run, a missing language bundle, an omitted language on **both** sides, and malformed or missing summaries. A complete sweep passed; exploratory comparison reported the missing observation on the correct side in either order.

## C. Should the runtime discard spellings after receiving a form?

**No.** In the Latin noun probe the same 1,631 entries (1,200 families) contributed the same 15,974 non-lemma targets throughout. The extra form was the dictionary's first answer in the first mixed-order cell. It was never scored.

| Input | Correct | Accuracy |
|---|---:|---:|
| Bare headword | 11,514 | 72.08% |
| Full spelling | 14,768 | 92.45% |
| Bare headword + one supplied form | 14,850 | 92.96% |
| Full spelling + that same form | 15,675 | 98.13% |

Adding one form to the bare headword gained 20.88 pp [18.76, 23.13]; equal-entry gain 21.05 pp, 404 entries improved and two worsened. This is the benefit of **existing** behavior with added information.

For each restored spelling, I checked agreement of the grammatical readings with the given letters before fallback, then asked whether any candidate or listed alternative could produce those letters after normal realization, including stem repair. This is a diagnostic of the entire fallback path, not proof that repair alone caused the difference.

| Branches explaining the clue | Before | After |
|---|---:|---:|
| All | 404 | 1,621 |
| Some | 1,121 | 6 |
| None | 106 | 4 |

Only the six mixed entries can benefit from preferring a matching branch **while retaining repaired answers and keeping the no-match fallback**. They had 31 wrong cells: even perfect correction gives at most 0.194 pp, below the one-point bar. Counting all 654 errors on the pre-repair mixed entries would give a misleading upper bound for this policy. No runtime branch was added.

The held entries did not exercise a listed override or compound-head path. As a separate caller check, the generated `latin` crate returned `rēgem` for `Noun::new("rex").given((Genitive, Singular), "rēgis")` asked for accusative singular. Contradictory `!!!` as genitive left the accusative unchanged for `rex`, `rosa`, `rosa-rosa` and `thesaurus`. That checks fallback, not the linguistic quality of the hyphenated output.

The one frozen replication on fold 3 used 1,636 entries (1,200 families), 16,059 common cells. The four accuracies in the order above were 72.13%, 93.00%, 93.32% and 98.69%. Bare plus one vs bare: +21.20 pp [19.30, 23.18], equal-entry +21.27, 401 improved / 2 worse. Only nine entries still had mixed support, with 24 errors in all. This is replication on a previously used fold, not a fresh test.

### If you can ask one question

**Recommendation for this Latin noun task:** if a source has the fully marked vocative plural, supply it via `.given((Case::Vocative, Number::Plural), form)`. Do not require it, or invent it from the same grammar. A different dictionary or available set of questions may favor a different form.

I partitioned the non-lemma cell indices before looking at answers. Indices with odd `eval::hash(decimal_index)` were eligible questions (genitive singular, dative singular, accusative singular, ablative singular, vocative plural, locative plural); all remaining non-lemma cells were potential targets. Each policy got one attempt. It chose before consulting the entry's available answers; missing answers cost the attempt and fell back to the bare headword. This experiment uses fewer targets than the four-way comparison above.

- **Fixed:** exclude family tenth 4 from the fold-2 training pool, relearn marks and grammar, and try each question on that inner holdout. Keep the question with most correct target cells across entries. Freeze it for both evaluation folds. The vocative plural won (8,785 correct, runner-up 8,508).
- **Mixed:** take the minimum mixed priority over the entire question pool, not just the attested cells.
- **Adaptive:** choose the cell that maximizes the probability that two independently sampled candidates disagree (`1 − Σp²`, normalizing each candidate list first). This measures disagreement, not the number of errors asking will fix.

| Policy | Fold 2: right / 9,642 | Answered / 1,631 | Fold 3: right / 9,666 | Answered / 1,636 |
|---|---:|---:|---:|---:|
| No question | 6,924 (71.81%) | — | 6,976 (72.17%) | — |
| Mixed | 8,624 (89.44%) | 1,334 | 8,698 (89.99%) | 1,333 |
| Adaptive | 8,974 (93.07%) | 1,586 | 9,065 (93.78%) | 1,581 |
| Fixed | **9,079 (94.16%)** | 1,611 | **9,120 (94.35%)** | 1,612 |

Fixed vs adaptive: +1.09 pp [+0.63, +1.60] on fold 2, +0.57 [+0.21, +0.97] on fold 3. Equal-entry differences +1.14 and +0.60; 29/3 and 16/8 entries better/worse. Availability is part of this outcome. The fixed question beats this adaptive policy, not necessarily every possible adaptive policy. Keep the existing caller API; no language switch or new runtime model.

## D. Ancient Greek verbs without assistance

With the #133 grammar, 49,254 of 72,689 headword cells were right (67.76%, 275 entries, 239 families). The table asks whether a fully marked lemma fixes the same target. A lemma already supplied as its own answer is excluded from that comparison, not treated as a success.

| Headword result | Full correct | Full wrong | Full input itself | Total |
|---|---:|---:|---:|---:|
| First | 48,617 | 565 | 72 | 49,254 |
| Ranked lower | 5,325 | 4,388 | 22 | 9,735 |
| Absent | 3,233 | 10,455 | 12 | 13,700 |

To attribute the 13,700 absences I first tried removing prefixes and then sound laws, one subsystem at a time on the frozen grammar. If neither brought the target into the list, I checked accent against every candidate, then used `measure::kind` on the top form. The stem boundary is the prefix shared by at least half the word's attested forms. Those last labels describe **where strings diverge**, not a proven internal cause.

| First diagnostic match | Cells | Entries | Families |
|---|---:|---:|---:|
| Prefix removal recovers target | 0 | 0 | 0 |
| Sound-law removal recovers target | 152 | 3 | 3 |
| Same letters, wrong accent | 243 | 30 | 27 |
| Marks | 4,149 | 32 | 29 |
| Stem | 4,247 | 72 | 61 |
| Ending | 4,909 | 78 | 71 |

All 3,233 absences fixed by providing the spelling fell in the marks group. The largest stem concentration was the perfect (1,908); the largest ending concentration was the aorist (1,269). Those are leads, not headword-only decision rules.

Removing prefix analysis made 838 first answers correct but broke 8,577 (−10.65 pp [−13.74, −7.73], mean per entry −9.33, 9/78 better/worse). Even a selector that knew which version won for every whole entry could gain only 670 cells, below the 727 needed for one point. Disabling all sound laws fixed 132 and broke 5,665 (−7.61 pp [−9.79, −5.63], mean −5.93, 1/62).

### One compiled rule at a time

I removed each rule from a copy of the learned program and recomputed the final ranked forms on the same cells without retraining. Only the following six rule indices changed any target rank. The order is specific to this fold, not a stable name for a rule across fits.

| Disabled rule | Newly first | Lost first | Absent → present at any rank | Families with a new first |
|---|---:|---:|---:|---:|
| 0 | 96 | 1,984 | 56 | 1 |
| 1 | 132 | 3,138 | 96 | 2 |
| 2 | 0 | 406 | 0 | 0 |
| 3 | 0 | 36 | 0 | 0 |
| 4 | 0 | 18 | 0 | 0 |
| 5 | 0 | 83 | 0 | 0 |

The fixes overlap. Even choosing the best single-rule omission separately for every cell with knowledge of the answer could recover only **132 distinct first answers in two families**. None of the 152 absent forms recovered by a single omission reached first place. The narrow rule-suppression and whole-entry prefix choices both miss the one-point bar before trying to learn a selector. The larger stem and ending counts do not by themselves supply a usable headword cue. **Stop here**: no speculative generator, no further Greek confirmation run, and no claim of a bare-headword gain. A future proposal needs to demonstrate a new cue for the residual stem or ending failures.

## E. Benchmark work

B5 remains parked. The Sanskrit regression, incomplete matched roster and missing split provenance have not been resolved. No benchmark tuning or additional blinded evaluation is warranted for a change to the supplied-form sampler.
