# Structural generalization — 27-condition study

**Decision: retain B.** Linked edits gained 65 net answers on reduced development, but the paired interval included zero. The local control gained 86 after part gating; it was not eligible for confirmation as a finalist. Wider and more diverse search both regressed. No reserve evaluation, full-fit challenger or production change. See [structural results](#structural-comparison--results) and [search audit](#complete-search-audit).

Protocol, 2026-12-14 UTC, before new scores. Baseline `6d2d1420` plus the uncommitted research tree. Replay `afb` reduced development once on box2 with the original frozen manifest. Verify identical questions, candidates and first answers against the private baseline. No reserve scoring. One hour maximum. This is a diagnostic, not a challenger or a generalization estimate.

For errors absent before repair and from all observed alternatives, maximize each active direction's score on the oriented encoded target, including End. Cap at 65,536 distinct live-prefix states cumulatively per target and direction; discard partial results on exhaustion. Compare against the best returned score within that direction. Report strict wins, ties, deficits, unavailable competitors, impossible and unknown separately. A strict win is a witness of pruning, not proof of a final rescue. Other scalar sequences may normalize to the same surface, so a deficit need not rule out search loss. Count distinct rows as well as directions. No widening decision from a single condition.

## Pilot result — search losses exist but do not explain most misses

B got 801/1,000 right. Removing only the new `maximum` field reproduced every archived row exactly, including ordered candidates, scores, repair and answers. Of 199 errors, 137 already had an alternative and 62 were absent. Of those 62:

- **8** had a legal target derivation strictly above the best returned score in at least one direction (three in both). These are missed paths, not eight guaranteed fixes.
- **45** had at least one legal target derivation but no directional win. For the tested encoding, simply finding that target path would not outscore the current directional winner.
- **9** had no path in either direction for the oriented scalar sequence. All remain unknown at surface level; none was proven impossible.

Across 124 direction comparisons: 11 strict wins, 83 deficits, 30 without a path, zero ties, missing competitors or cap hits. The eight winning rows are 15.1% of the 53 reachable misses and 4.0% of all misses. Do not extrapolate this one condition to the other 26. Before widening search, measure the same split across conditions and trace when winning paths disappear. Prioritize scoring evidence over a blanket beam increase.

[Operator commands](../docs/sig23-research.md#diagnose-absent-targets). The maximum uses separate step layers; target prefix fixes emitted history, but insertion run and both prior action tags must survive merging. Replayed paths matched their scores. Tiny exhaustive tests cover ties, repeated letters, insertions and combining marks. The pilot used two workers. The shared legality helper was factored out after launching the replay; the final implementation passed the exhaustive and exclusion tests. Private evidence: `~/.cache/sig23-pilot-6d2d/`.

## Expansion protocol — 2026-12-14 UTC, before the 27-condition replay

Use the same pilot rules and original private split. Refit once per condition, match every nondiagnostic row field against the archived reduced-development report, and replay the actual width-six beam on each maximum witness. Record first dropped transition (one-based, including eviction after End). Report wins in first half, second half through End and after End. One selected maximizing path per direction, not all ties. The pilot is included, not independent. Gate a separate equal-budget width/diversity diagnostic at 50 distinct strict winning questions. Never infer final fixes from witness counts.

Budget: box2 only, ≤16 simultaneous single-thread fits, two hours per fit, four hours for this wave. Reuse verified 135 outer and 270 double-exclusion reports for structural discovery; no new partition. Freeze selector details before scoring. Test ordered regions vs equally sized local context, then cross-region links vs regions alone. Apply the assignment's discovery, confirmation, stopping and shared finalist gates unchanged. No threshold retries or reserve access.

### Fixed structural comparison (before selector fitting)

Use all observed candidates with a decodable repair, preserving the original vote first for ties. Abstain on a missing vote, gap, failed alignment or any candidate with more than four separated change runs. Align each proposal to the lemma with B's ordinary initial alignment (copy 0, insertion/deletion 1, substitution 1.15), not a gold alignment. Use the maximum over strictly ordered assignments of change runs to four slots (skips allowed; copy runs implied). This is latent placement of fixed runs, not latent alignment. No probabilities.

Compare three averaged structured perceptrons per condition, with identical 2¹⁸ hashed weights, three passes in frozen report order, one update per incorrect top decision when a correct repaired option exists, averaging after each row. No development tuning. Common features: incumbent, vote, directional ranks and bundle-conditioned edit identities. Local control uses adjacent character context; regions replace context with ordered slots; links replace a second region-only template with preceding change identity. Match template counts per span; count actual placement work separately. Use the same fixed unit margin over the incumbent vote for all three at inference. Count distinct training keys supporting linked correct edit pairs. Learn from double exclusions only, hold out each outer key completely. Score ungated discovery first; only qualifying approaches can advance to per-part and development checks. Require links also beat unlinked regions. Limit selector jobs to six concurrent conditions, one hour each, two hours overall.

### Conditional extension freeze after discovery, before development

Region and link discovery gains were +233 and +382 rows. Train each final selector on the five single exclusions in fold order and score once, reporting ungated confirmation and separately `CvEvidence::passes(2,3)` with ≥20 held and ≥100 teaching rows per part per fold. The local arm is a comparator only.

Because both passed discovery, test one additional class family on the linked model with the same splits, weights budget and training rule. Enumerate four latent alternatives per placement: one shared four-way class vs two binary classes for nonterminal and right-edge edits. Compare independent factors and factors with a learned joint term. Match with a single-state context control. Add four hashed terms per span (class by edit, by bundle and edit, by neighboring characters, and joint by bundle for compatibility or individual by bundle otherwise). Context control uses boundary status instead of a latent class. Require gain over B, original local, linked and context controls; compatibility must also beat independent factors. One discovery pass, no marginalization of raw scores. Count these as one family. No additional hyperparameter search.


## Structural comparison — results

**The linked model beat the local control in discovery and on ungated development, but did not confirm against B.** Its paired development lower bound was −0.0100 points, not positive. Do not switch to gated outcomes as the primary metric or nominate the local control after seeing the results. No reserve evaluation.

All 432 common reports matched their archived hashes; every training tuple was checked against the corresponding pinned roster. For each of five outer folds, selector examples came from the other sides of the four relevant double exclusions. Both outer and inner keys were absent from each generating fit. The selector abstained on 1,931 outer questions. Raw comparisons include every fallback. Intervals below are 95% percentiles over 2,000 paired draws of whole keys within conditions, with a separate language resampling grouping Hebrew. Δ is macro percentage points vs matched B. Δ25 excludes both Hebrew variants. Last column removes the largest winning condition from Δ27.

| Fit / arm | Fix / break | Net | Δ27 [keys] | Language interval | Δ25 | Without best |
|---|---:|---:|---|---|---:|---:|
| Outer local | 2,042 / 1,912 | +130 | 0.0541 [−0.0337, 0.1393] | [−0.1730, 0.2619] | 0.0222 | −0.0092 |
| Outer regions | 2,028 / 1,795 | +233 | 0.0962 [0.0111, 0.1786] | [−0.0666, 0.2793] | 0.0535 | 0.0431 |
| Outer links | 2,153 / 1,771 | +382 | 0.1578 [0.0748, 0.2368] | [−0.0677, 0.4006] | 0.0788 | 0.0899 |
| Dev local | 252 / 239 | +13 | 0.0481 [−0.2373, 0.3079] | [−0.3148, 0.4654] | 0.0280 | −0.0923 |
| Dev regions | 242 / 216 | +26 | 0.0963 [−0.1674, 0.3181] | [−0.1962, 0.4778] | 0.1080 | −0.0462 |
| Dev links | 254 / 189 | +65 | 0.2407 [−0.0100, 0.4705] | [−0.0963, 0.6552] | 0.1960 | 0.1192 |
| Gated local | 115 / 29 | +86 | 0.3185 [0.2172, 0.4269] | [0.0269, 0.6679] | 0.2800 | 0.1885 |
| Gated regions | 43 / 5 | +38 | 0.1407 [0.0779, 0.2073] | [0, 0.4385] | 0.1520 | 0 |
| Gated links | 75 / 23 | +52 | 0.1926 [0.1074, 0.2813] | [−0.0154, 0.5036] | 0.1240 | 0.0731 |

Both structural arms passed discovery. Links beat local by 252 outer rows and 52 development rows (development Δ +0.1926 [0.0033, 0.3781]). Relative to regions alone, links gained 149 outer and 39 development rows (development Δ +0.1444 [−0.0007, 0.2750]). The interventions replace features, so this does not isolate a pure additive effect. The ungated link model lost six rows each in `afb` and `dan`. The gated link model passed the old +50/−3 accuracy screen but lost 34 net to gated local. Only verbs in `fin`, `heb`, `heb_unvoc` and `klr` were admitted for links. Gated local also passed the old screen, but local failed discovery without `klr` and was a comparator only.

**What changed?** On outer multi-change questions links fixed 1,544 and broke 1,083. Single-change forms lost 67 net and unchanged forms lost 12. Development multi-change forms gained 57 net (183/126), single-change gained 6 and unchanged gained 2. Verbs gained 73 net, nouns lost 7 and adjectives lost 1. Across lengths 0–4, 5–9, 10–14 and ≥15 scalars the development nets were +25, +32, +10 and −2. Bundles taught by ≥4 keys accounted for 64 of 65 net gains. For the selected outer proposal, the weakest adjacent edit pair had support from zero, one, two or ≥3 distinct teaching keys on 17,487, 6,620, 5,662 and 49,376 questions (nets −18, +143, +47, +217). Remaining choices had no pair or abstained (−7). This is post-selection evidence, not a prospective rule. Counts use correct repaired training candidates, not gold spans as features.

**Class family:** the context control gained 398 rows (+0.1645 points); shared class 362 (+0.1495), independent factors 392 (+0.1620), joint compatibility 194 (+0.0806). Relative to context the three deltas were −0.0150 [−0.0705, 0.0395], −0.0025 [−0.0505, 0.0455] and −0.0838 [−0.1418, −0.0305]. None advanced. Do not treat the context control as a new winner. Stop selector experiments; no class development trials, retries or combinations.

Each selector uses 2 MiB of i64 weights, plus another 2 MiB while averaging. Local scores one placement per candidate, ordered slots up to six, latent classes up to 24. Matching parameters and active templates does not match total work. No deployment timing claim: the offline scoring times exclude feature construction, B fitting and report loading.

### Per-condition net answers vs B

O = discovery, D = reduced development, G = gated development. L = local, R = region, P = linked pair. The last four are discovery only. Never compare counts between different rosters as paired effects.

| Code | O-L | O-R | O-P | D-L | D-R | D-P | G-L | G-R | G-P | Context | Class | Factors | Joint |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| afb | -44 | 14 | 16 | -7 | 5 | -6 | 2 | 0 | 0 | 3 | 15 | 14 | 4 |
| amh | -17 | -31 | -13 | -5 | -6 | -4 | 0 | 0 | 0 | -17 | -39 | -14 | -33 |
| arz | -10 | 19 | 29 | -12 | -4 | 0 | 0 | 0 | 0 | -2 | -9 | 5 | 1 |
| bel | 31 | -8 | -28 | -9 | 4 | 1 | 0 | 0 | 0 | 5 | -8 | 8 | 11 |
| dan | 24 | 1 | -31 | -6 | -6 | -6 | 0 | 0 | 0 | 60 | 43 | 44 | 30 |
| deu | 3 | -5 | 10 | -3 | -3 | 0 | 0 | 0 | 0 | 14 | -2 | 10 | 6 |
| eng | -2 | -7 | -5 | 0 | -1 | -1 | 0 | 0 | 0 | -5 | -5 | -2 | -13 |
| fin | 22 | 37 | 36 | 2 | 0 | -4 | 3 | 0 | -2 | 34 | 34 | 35 | 36 |
| fra | 11 | -1 | -9 | -2 | -2 | -2 | 0 | 0 | 0 | 2 | -1 | 11 | -1 |
| grc | 5 | 15 | 14 | 3 | 5 | 6 | 0 | 0 | 0 | 6 | 13 | 7 | 11 |
| heb | 75 | 71 | 148 | 10 | -3 | 12 | 16 | 0 | 17 | 139 | 130 | 139 | 134 |
| heb_unvoc | 6 | 42 | 57 | -4 | 2 | 4 | 0 | 0 | 4 | 61 | 63 | 52 | 60 |
| hun | 12 | -16 | -6 | 2 | -2 | 0 | 0 | 0 | 0 | -6 | -5 | -5 | -13 |
| hye | -29 | -9 | -31 | 2 | 0 | 0 | 0 | 0 | 0 | -29 | -39 | -42 | -34 |
| ita | 11 | 6 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | -3 | -1 | -7 |
| jap | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| kat | -5 | 2 | 17 | -17 | -10 | -5 | 0 | 0 | 0 | 21 | 21 | 19 | 19 |
| klr | 153 | 133 | 173 | 37 | 38 | 33 | 37 | 38 | 33 | 177 | 173 | 171 | 167 |
| mkd | -42 | -35 | -28 | 1 | 2 | 5 | 0 | 0 | 0 | -55 | -36 | -52 | -62 |
| nav | 54 | 40 | 67 | 28 | 20 | 34 | 28 | 0 | 0 | 80 | 56 | 71 | 26 |
| rus | -8 | -15 | -24 | 2 | 1 | 1 | 0 | 0 | 0 | -24 | -8 | -8 | -15 |
| san | 46 | 58 | 65 | 0 | -4 | 4 | 0 | 0 | 0 | 60 | 44 | 31 | 45 |
| sme | -183 | -89 | -77 | -8 | -10 | -5 | 0 | 0 | 0 | -121 | -107 | -127 | -208 |
| spa | -3 | 4 | 4 | 2 | 1 | 0 | 0 | 0 | 0 | 6 | 17 | 7 | 8 |
| sqi | 0 | 16 | 12 | -3 | 0 | 0 | 0 | 0 | 0 | 4 | 8 | 9 | 10 |
| swa | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tur | 20 | -9 | -18 | 0 | -1 | -2 | 0 | 0 | 0 | -16 | 7 | 10 | 12 |

## Conditional search diagnostic — frozen before shadow decoding

The first 16 verified reports already contained 72 distinct winning questions, exceeding the predeclared 50. This triggers the diagnostic regardless of the remaining reports. Compare width 12 against width 12 favoring parent diversity: prefer up to two children per parent, then fill spare places by ordinary score; restore score order. Both score every legal action for at most twelve live states per step, use the same step cap, stable ties, unchanged training, vote and repair. Count actual scored actions separately; equal expansion ceilings need not mean equal realized work. Rerun the 15 conditions with a fitted directional model in the frozen baseline once, including both shadows in that fit. The other 12 cannot use this intervention and retain every B prediction. Verify ordinary answers and candidate identity before counting fixes, breaks, candidate recovery and effect after voting and repair. Same box2 limits as the first wave, no tuning or finalist selection from these development diagnostics.

Verification on box2 passed: workspace tests and Clippy, release research Clippy and all 121 research-enabled xtask tests, four Python tests, formatting, Rust 1.88 locked workspace and research checks, and identical offline consumer answers with and without research. Clean serial debug builds of all twelve language crates passed the substitute memory check (maximum child RSS 1,304,464 KiB under the 1,536 MiB ceiling, Python `resource`, not hosted CI).

### Search outcomes on the 15 active conditions

Every baseline field matched on all 15,000 replayed questions, including the directional lists and final decisions. The transducer was active for 13,129. The two shadows used identical expansion ceilings, not equal realized work. A returned target means at least one direction proposed the reference; the vote and final repair can still discard it.

| Search | Actions scored | New / lost reference in beams | Vote fixes / breaks | Final fixes / breaks | Net |
|---|---:|---:|---:|---:|---:|
| Width 12 | 39,819,902 | 153 / 68 | 134 / 294 | 134 / 293 | −159 |
| Parent diversity | 38,698,427 | 216 / 241 | 209 / 428 | 210 / 427 | −217 |

On the **191** questions with a higher-scoring absent path, width 12 brought 42 references back into a beam, but only four won the vote and remained correct after repair. Diversity brought 46 back and only one won and survived. Width therefore improved directional coverage while hurting final accuracy. A wider list also changes the rank-weighted vote; this is not a test of widening with a newly trained selector. Reject both inference changes.

## Complete search audit

Across all 27,000 reduced-development rows, every nondiagnostic field matched the archived baseline. The `afb` two-worker pilot and one-worker expansion also matched on all maxima. Of 4,065 errors, 7 were lost during repair, 1,855 already had an alternative and 2,203 were absent. There were 1,182 absent questions with no directional comparison. Among the other 1,021, 89 had no path in either direction for the tested representation (only two provably impossible at surface level), leaving **932** with a legal path. On **191** of those (20.49% of reachable misses, 4.70% of all errors) at least one maximum strictly beat its directional winner. The other 741 had no observed strict win. This is not an upper bound on possible search gains.

The 2,042 directional results comprised 227 wins, 1,552 deficits, 261 with no path and two without a returned competitor. No ties or cap hits. Of 227 winning witnesses, 149 disappeared in the first half of the script and 78 later through End. None was lost after End. `nav` and `san` contributed 126 of 191 winning questions. On all 27 conditions, width Δ was −0.5889 points (key interval [−0.7551, −0.4241], language [−0.9692, −0.2385], Δ25 −0.496); diversity Δ was −0.8037 (keys [−1.0357, −0.5859], languages [−1.2926, −0.3741], Δ25 −0.776).

| Active condition | Winning questions | Width net | Diversity net |
|---|---:|---:|---:|
| afb | 8 | 2 | −3 |
| amh | 1 | −9 | −17 |
| arz | 1 | 1 | −3 |
| bel | 0 | −4 | −7 |
| fin | 7 | −12 | −14 |
| heb | 6 | −21 | −9 |
| heb_unvoc | 1 | −14 | −14 |
| kat | 21 | −9 | −6 |
| klr | 4 | −34 | −26 |
| mkd | 0 | 1 | −1 |
| nav | 83 | −26 | −34 |
| rus | 2 | −1 | −2 |
| san | 43 | −16 | −40 |
| sme | 5 | −15 | −37 |
| spa | 9 | −2 | −4 |

All other conditions had zero wins and zero changes. No production cost claim: the challengers did not qualify for a deployment benchmark. The 87% goal remains 443 net answers above full-fit B. Do not add reduced-fit gains to the full-fit score.

### Handoff

Use the [operator guide](../docs/sig23-research.md) for live diagnostics. Private reproduction archive `~/.cache/sig23-struct-6d2d/` holds the ledger, source snapshot, experimental overlays, commands, input hashes and 123 verified output reports. Use the recorded revision in an isolated checkout, not over current work. Failed arms remain private. No official test data or reserved outcomes were used.

For a new study, test whether local context or linked edits help **on the same admitted parts**. Freeze eligibility independently of both feature sets on inner training folds and compare both to B on fresh excluded keys. The current gated arms admit different parts, so their ranking cannot isolate representation from selection. Do not use this development comparison to relabel the control a finalist.

## Common admission follow-up — frozen 2026-12-14 UTC before comparison

Compare the frozen local and linked decisions, without retraining or changing thresholds. One mask per condition, part and outer fold: require ≥20 questions for that part on **each** of the four inner held folds, with both directional lists present on at least half of that part's questions in each. Compute this only from the other side of each double exclusion. Apply the same rule across all five single exclusions for development. It measures availability of directional evidence, not either selector's performance. Retain B outside the mask. Decompose the original development gate difference into shared, local-only and link-only parts as a separate descriptive check.

Primary: linked minus local macro points across 27 on the complete outer roster. Require a positive paired key lower bound, positive gain without the best condition, and the same signs on development for a stable advantage. Also report both vs B, 25-condition sensitivity and 2,000 paired resamples as before. These keys were excluded during learning but their outcomes have been analyzed before. No new independent keys are available without spending the reserve; keep it closed. No candidate selection or promotion from this reanalysis.

### Common-mask results

The mask admitted 82,423 of 243,039 outer questions and 9,062 of 27,000 development questions. Everyone else kept B. The two selectors had identical opportunities. All effects below use the **whole** roster, not just admitted rows. Δ and intervals are macro percentage points.

| Comparison | Fix / break | Net | Δ27 [keys] | Language interval | Δ25 | Without best |
|---|---:|---:|---|---|---:|---:|
| Outer local vs B | 1,270 / 966 | +304 | 0.1253 [0.0687, 0.1830] | [−0.0047, 0.2786] | 0.1017 | 0.0647 |
| Outer links vs B | 1,505 / 957 | +548 | 0.2259 [0.1630, 0.2898] | [0.0514, 0.4274] | 0.1613 | 0.1606 |
| Outer links vs local | 1,235 / 991 | +244 | 0.1006 [0.0513, 0.1534] | [0.0095, 0.2096] | 0.0596 | 0.0773 |
| Dev local vs B | 156 / 89 | +67 | 0.2481 [0.1098, 0.3913] | [−0.0538, 0.6269] | 0.2200 | 0.1154 |
| Dev links vs B | 175 / 81 | +94 | 0.3481 [0.2203, 0.4800] | [0.0385, 0.7296] | 0.2920 | 0.2308 |
| Dev links vs local | 124 / 97 | +27 | 0.1000 [−0.0237, 0.2211] | [−0.0231, 0.2407] | 0.0720 | 0.0538 |

**Interpretation:** the point estimate favors links by about 0.10 points on both rosters, but development does not rule out zero advantage over local. Both beat B under this mask. This does not establish that the new mask would transfer to fresh data. Under the old, separate gates, local gained 56 vs links' 48 on the 2,379 jointly admitted questions. Local-only eligibility added 30 on 1,200 questions, link-only added four on 780. Thus 26 of the old 34-row gap came from different eligibility, and eight from different choices on common parts. The new mask covers a much larger population than that intersection.

Private reproduction: `~/.cache/sig23-share-6d2d/common.py` and `common.log`; use the verified archived single/double exclusions and structural choices. No part gate depended on a held label.

The common mask is not a substitute for the original strict gate. Linked edits lost four development answers in `amh`, exceeding the three-row guardrail. The development result is 23,029/27,000 vs 22,935/27,000 on reduced training only. Do not compare this as a gain against full-fit B.

| Code | Outer eligible | Outer local net | Outer links net | Dev eligible | Dev local net | Dev links net |
|---|---:|---:|---:|---:|---:|---:|
| afb | 8976 | -44 | 16 | 477 | 2 | 0 |
| amh | 1999 | -4 | -3 | 565 | -5 | -4 |
| arz | 8999 | -10 | 29 | 658 | -11 | 2 |
| bel | 1415 | 8 | -8 | 556 | -4 | 1 |
| dan | 0 | 0 | 0 | 0 | 0 | 0 |
| deu | 1020 | 13 | 6 | 0 | 0 | 0 |
| eng | 0 | 0 | 0 | 0 | 0 | 0 |
| fin | 2460 | 15 | 19 | 459 | 3 | -2 |
| fra | 0 | 0 | 0 | 0 | 0 | 0 |
| grc | 0 | 0 | 0 | 0 | 0 | 0 |
| heb | 8107 | 71 | 134 | 920 | 16 | 17 |
| heb_unvoc | 6442 | 4 | 51 | 780 | -4 | 4 |
| hun | 0 | 0 | 0 | 0 | 0 | 0 |
| hye | 0 | 0 | 0 | 0 | 0 | 0 |
| ita | 3600 | 3 | 4 | 0 | 0 | 0 |
| jap | 0 | 0 | 0 | 0 | 0 | 0 |
| kat | 0 | 0 | 0 | 0 | 0 | 0 |
| klr | 9000 | 153 | 173 | 1000 | 37 | 33 |
| mkd | 3220 | -2 | -2 | 300 | 2 | 4 |
| nav | 9005 | 54 | 67 | 1000 | 28 | 34 |
| rus | 4924 | -3 | -4 | 347 | 1 | 1 |
| san | 2749 | 51 | 35 | 1000 | 0 | 4 |
| sme | 1509 | -2 | 27 | 0 | 0 | 0 |
| spa | 8998 | -3 | 4 | 1000 | 2 | 0 |
| sqi | 0 | 0 | 0 | 0 | 0 | 0 |
| swa | 0 | 0 | 0 | 0 | 0 | 0 |
| tur | 0 | 0 | 0 | 0 | 0 | 0 |
