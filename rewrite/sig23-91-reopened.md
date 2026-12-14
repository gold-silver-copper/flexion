# Reopened symbolic inflection study

**Execution change:** The five-fit stability evaluation was stopped before completion when Stephen switched Flexion to GitHub-hosted CI only. No partial results count. The retained model is still the two-witness ensemble (23,686/27,000). The [GitHub Actions procedure](../docs/sig23-research.md#run-on-github-actions) reruns both fits from scratch, including the train-only check. Older machine references below are historical, not instructions to resume those jobs.

## Protocol before prototype results

Target: 24,570 exact NFC answers on the 27,000 development questions. Keep existing [joint](sig23-91.md) 23,493, live ranked 23,401 and B 23,047 separate. Do not tune on development. Only the 54 pinned trn/dev inputs and verified derivatives. No test, sealed or external data. No scoring the reserve, no unrequested paradigm evidence, language overrides, production or spending changes. Full fitting may use all teaching rows only after freeze. These development measurements are descriptive, not independent confirmation.

Discovery: same 243,039 questions, 135 single and 270 double exclusions, no reserve. Three independent Rust generators: variable wiring by analogy, compositional paradigm induction, discriminative edit programs. Test alone with abstention retaining B. Measure fixes, breaks and correct answers absent from the earlier inventory (repaired B alternatives plus prior three outputs). For each family compare B with 3/5 vs 4/5 nonreserve training on the same held questions, averaging four omissions. Test data sensitivity, not an extrapolated asymptote. Budget up to 16 single-thread conditions concurrently, 2 hours per condition on box2. No speed claims.

Test the prior three sources as control and each new family and their union via common nested selection. Keep the model with highest 27-condition macro gain over prior joint meeting +50 net and positive after removing the best condition; prefer fewer sources within 0.01 points. Reassess using coverage, transfer and error overlap, not a two-failure rule. Keep discovery and full-fit evaluation separate. Report paired whole-key intervals (2,000 draws), Hebrew-grouped sensitivity, 25-condition macro, removal of best and condition safeguards. No production change without per-part, −3 rows per condition, 2× fit and 1.25× prediction checks. Deliver a reproducible opt-in research implementation even if the new families fail. A ceiling over particular proposals is not an information bound.

## Second wave before channel scores

Six-source union won wave one (+946 vs prior joint; +0.3886 points, +0.2915 excluding best), but `hye` lost 94. Compare a seventh source: graphone decoding with skipped-copy trigram links. Also test factorizing the source-agreement features: learn independent contributions of each source, plus vote and beam interactions, instead of relying only on exact agreement patterns. Run 2×2 (six/seven sources, original/factorized); require +50 vs wave-one winner, positive macro without best, and no worse worst net against prior joint. Break near ties as before. Keep six otherwise. Freeze before dev. An architecture that wins discovery can still fail production safeguards.

## Third wave: joint inference, before results

Reconsider the candidate boundary. Test whether the aligned output columns of independently generated forms can repair one another. On the wave-two winner, compare learned evidence of subword agreement (per-source mismatch counts and weakest local support) with the same evidence plus up to four new mosaics per question. Mosaics reassemble compatible columns using a bounded dynamic program over proposed emissions at each lemma character and gap, rewarding observed adjacent pairs. Measure exact agreement versus local agreement, not just best-case coverage. Retain only a +50 gain over the preceding winner with positive macro without best and no worse worst condition vs original joint. Favor the smaller model within 0.01 points. No test-time access to other questions.

## Locked before development

Mask 191 (six plus factorized agreement) won wave two. Mask 703, adding local agreement and four possible mosaics, won wave three (+369 over 191; +1,434 over the prior joint). Lock that model. Integrated CLI fits the six generators in discovery fold order, or original input order for full teaching; it reuses original System B proposal reports. Check full and reduced development against corresponding previous joint and ranked outputs. Verify the full program on unlabeled `afb` requests in a train-only home, two workers, with stored fold reference fields mutated. No selection or retuning from development. The output is research only.

## Discovery findings

The original joint control reproduced its archived answers and margins across all 243,039 held training rows. Columns below use B as the standalone comparison. “New” means correct on one of 22,625 questions where the old repaired inventory and all three earlier external proposals missed. “Unique” counts the subset no other new family recovered. “More data” is the change in correct count when teaching on four rather than three of five folds, averaging the four smaller fits on identical questions. B gained 3,853 by the same measure. These are contrasts in training size, not estimates of a limiting accuracy.

| New generator | Fix | Break | New | Unique | More data |
|---|---:|---:|---:|---:|---:|
| Paired-donor letter wiring | 6,178 | 27,396 | 469 | 276 | +3,046 |
| Discriminative left/right programs | 8,200 | 22,772 | 840 | 356 | +4,762.25 |
| Per-site paradigm forest | 8,500 | 24,574 | 1,004 | 623 | +4,834.75 |
| Graphone channel | 6,972 | 31,379 | 778 | 403 | +3,307.75 |

Combined, the four found 2,274 new answers, but none worked well as a replacement for B. The first three added +293, +475 and +648 net respectively when each joined the original selector. Together they added +946 (2,569 fixes, 1,623 breaks). Source agreement was then decomposed into individual votes and interactions with B. This added +119 (341 fixes, 222 breaks). Adding the channel instead lost 395, and adding both gained 71 but lost macro accuracy without the largest winner. The seven-source challenger also needed a different feature-ID range for agreement patterns; this comparison is between setups, not an isolated channel effect.

The final experiment aligns all proposals to the same lemma. A gap can emit an insertion; each letter can be copied, replaced or deleted. Every source votes on individual emissions, with extra weight for adjacent pairs it actually produced. A ten-path beam proposes up to four unseen combinations. A separate selector learns how to use local agreement. Local evidence alone added 104 net; evidence plus recombination added 369 (1,079 fixes and 710 breaks), +0.1516 macro points, +0.0951 excluding the best. This demonstrates the value of recombining **pieces** rather than merely routing complete answers. Final nested discovery: 205,456 versus 204,022 for the prior joint model. It does not establish the development gain.

## Independent generation follow-up, before inspecting development

Test a pseudo-paradigm bridge that predicts another cell first and learns how to transfer it to the request. No held paradigm input. Compare novel correct coverage beyond the first four new generators on single exclusions. Require at least 250 independently new correct forms (roughly the weakest retained contribution) for nested integration. This screen limits work on redundant proposals; it is not an accuracy claim. If it passes, use the same +50 and concentration checks vs the frozen mosaic selector. Do not change the frozen six-source measurement.

## Frozen six-source mosaic results

Full training: **23,631/27,000 (87.522%)**, 939 short of 91%. The previous joint fit got 23,493, the ranked CLI 23,401 and B 23,047. All 54 condition/fit runs of the integrated CLI completed. This reuses development questions and cached B proposals. It is not an independent test result. The prior full B report was relabeled `full` after checking the training count; proposals and questions were unchanged. The nonreserved teaching folds alone supply the selector labels.

| Fit and comparator | Fix / break | Net | Δ27 [95% paired keys] | Language sensitivity | Δ25 [95% paired keys] | Δ27 without `sme` |
|---|---:|---:|---|---|---|---:|
| Full vs joint | 311 / 173 | +138 | +0.5111 [0.2654, 0.7564] | [0.1385, 0.9444] | +0.4080 [0.1499, 0.6890] | +0.3731 |
| Full vs ranked | 493 / 263 | +230 | +0.8519 [0.4616, 1.2549] | [0.3923, 1.3556] | +0.8320 [0.4234, 1.2569] | +0.7154 |
| Reduced vs joint | 304 / 180 | +124 | +0.4593 [0.2087, 0.7294] | [0.1346, 0.8207] | +0.3680 [0.1127, 0.6303] | +0.3615 |
| Reduced vs ranked | 512 / 260 | +252 | +0.9333 [0.5725, 1.3504] | [0.4852, 1.3778] | +0.8840 [0.4923, 1.2854] | +0.8308 |

Reduced correct: 23,521, versus 23,397 joint. Full training fixed 835 and broke 251 relative to original B. Against prior joint, `bel`, `eng`, `mkd` and `rus` lost more than three answers each. The strict condition safeguard fails; no default change. No claim on quiet-machine cost or per-part production gates.

| Code | Full joint | Mosaic | Fix | Break | Net | Reduced net vs joint | Full net vs ranked | Full pre-gate coverage |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| afb | 824 | 839 | 31 | 16 | 15 | 8 | 27 | 937 |
| amh | 899 | 899 | 3 | 3 | 0 | 0 | 0 | 966 |
| arz | 875 | 885 | 14 | 4 | 10 | 15 | 12 | 955 |
| bel | 736 | 730 | 12 | 18 | -6 | 11 | -15 | 863 |
| dan | 884 | 885 | 8 | 7 | 1 | -1 | 7 | 948 |
| deu | 845 | 847 | 4 | 2 | 2 | -4 | -1 | 899 |
| eng | 971 | 965 | 1 | 7 | -6 | -2 | -9 | 984 |
| fin | 914 | 916 | 6 | 4 | 2 | 6 | 5 | 948 |
| fra | 903 | 903 | 11 | 11 | 0 | -7 | -4 | 952 |
| grc | 669 | 683 | 17 | 3 | 14 | 11 | 26 | 759 |
| heb | 881 | 890 | 14 | 5 | 9 | 9 | 5 | 961 |
| heb_unvoc | 912 | 939 | 27 | 0 | 27 | 23 | 17 | 960 |
| hun | 895 | 903 | 11 | 3 | 8 | -1 | 20 | 934 |
| hye | 926 | 923 | 3 | 6 | -3 | 0 | 0 | 942 |
| ita | 957 | 957 | 0 | 0 | 0 | 1 | 1 | 957 |
| jap | 974 | 979 | 6 | 1 | 5 | 2 | 19 | 980 |
| kat | 810 | 811 | 11 | 10 | 1 | -6 | 15 | 864 |
| klr | 966 | 967 | 7 | 6 | 1 | 3 | 3 | 991 |
| mkd | 948 | 941 | 0 | 7 | -7 | -3 | -5 | 980 |
| nav | 554 | 563 | 24 | 15 | 9 | 14 | 25 | 734 |
| rus | 911 | 906 | 4 | 9 | -5 | -5 | 2 | 945 |
| san | 755 | 762 | 15 | 8 | 7 | 9 | 4 | 881 |
| sme | 688 | 729 | 60 | 19 | 41 | 30 | 44 | 855 |
| spa | 945 | 948 | 4 | 1 | 3 | 0 | 2 | 972 |
| sqi | 926 | 934 | 13 | 5 | 8 | 8 | 26 | 963 |
| swa | 972 | 972 | 0 | 0 | 0 | -1 | 3 | 974 |
| tur | 953 | 955 | 5 | 3 | 2 | 4 | 1 | 973 |

The full pre-admission lists contain the target on 25,077 questions (92.878%). Of 3,369 errors, 1,923 were missing from these lists; 1,446 were present but not selected, including any blocked by admission. Selection alone would need to recover 939 of those 1,446 (64.9%) with no additional losses. This is a model-specific diagnostic, not a bound on what the inputs reveal.

### Discovery coverage audit

Replaying every nested decision and margin exactly gave 219,510 covered questions before mosaic generation, 220,131 after and 220,100 after the part gate. Even perfect selection on this **training-fold** roster would score 90.562%, 1,066 short of 91%. This does not bound development, which has a different roster and larger teaching sets. Of 621 newly covered forms, the selector recovered 76. Compared with agreement features alone, recombination gained 265 net (658 fixes, 393 breaks). Most fixes therefore involved previously available answers, not simply finding a missing form.

The bridge recovered 694 previously missing answers, 351 unique among the five new families. It fixed 6,276 B answers while breaking 26,479 standalone. The unique count cleared the 250-answer coverage screen; evaluate its incremental value as a seventh source with the same factorized agreement and mosaic inference.

### Six-source verification and bridge decision before scoring

The train-only `afb` prediction run with two workers matched all 1,000 full evaluation decisions after NFC, with reference fields in the cached teaching reports replaced and loss fields dropped. All 56 output checksums matched across hosts. The locked research build passed formatting, Clippy, Rust 1.88 checking, 140 Rust tests and four Python tests.

The bridge cleared discovery against the six-source mosaic: 884 fixes and 809 breaks (+75; +0.0309 points; +0.0181 without best). Freeze that seven-source design unchanged, including its wider flag feature allocation. Measure full and reduced development once each, paired against the frozen six-source run. Retain the simpler six-source implementation unless the seventh improves both fits and the full paired whole-key 95% lower bound is positive. No tuning from these comparisons. These reused development rows cannot give independent confirmation.

## Locked seven-source results

The bridge configuration passed both accuracy comparisons and the full paired-key lower-bound rule. It is the [opt-in implementation](../docs/sig23-research.md#predict-with-the-experimental-ensemble). Full 23,662/27,000 (**87.637%**), reduced 23,547/27,000 (87.211%). Compared with six sources: full 98 fixes / 67 breaks, +0.1148 points [0.0107, 0.2276]; reduced 107 / 81, +0.0963 [−0.0190, 0.2116]. The paired estimates are descriptive on reused data. The lower bound is close to zero and the reduced interval includes zero. Since the source flags also moved feature ranges, the comparison is between configurations, not an isolated effect of pivot forms.

| Full comparator | Fix / break | Net | Δ27 [keys] | Language sensitivity | Δ25 [keys] | Without largest |
|---|---:|---:|---|---|---|---:|
| Six sources | 98 / 67 | +31 | +0.1148 [0.0107, 0.2276] | [0.0148, 0.2154] | +0.1360 [0.0322, 0.2499] | +0.1000 |
| Previous joint | 316 / 147 | +169 | +0.6259 [0.3788, 0.8710] | [0.2769, 1.0259] | +0.5440 [0.2896, 0.7991] | +0.4769 |
| Ranked | 512 / 251 | +261 | +0.9667 [0.5663, 1.3741] | [0.5036, 1.4846] | +0.9680 [0.5581, 1.4364] | +0.8192 |

Relative to original B: 849 fixes, 234 breaks, +615. Still 908 short of 91%. Full pre-gate lists covered 25,111 questions: 1,889 misses outside, 1,449 inside. The production loss guardrail still fails (`bel` −4 vs previous joint, −13 vs ranked). The default remains unchanged. The seven-source build passed 144 research-enabled Rust tests, four Python tests, formatting, Clippy and the Rust 1.88 check. All 54 seven-source evaluation files matched remote checksums.

## Supervised edit fusion: before results

Can a structured model trained on aligned proposal columns replace the hand-weighted mosaic and selector? Teach on the same double-excluded lists and evaluate on single exclusions. Mask all query labels. Compare against the seven-source selector on 243,039 discovery questions; require +50 net and positive macro excluding best. Measure additional correct forms beyond its actual inventory. No development tuning or caller-supplied paradigms.

Standalone learned fusion fixed 3,499 vs the seven-source model but broke 5,945 (−2,446, −1.0057 macro points). Only 160 fixes were absent from the 220,554 covered lists. Reject standalone decoding. A more targeted test: keep exactly the seven-source choices and add half the learned chain log-score difference vs vote, clipped to ±4 before weighting, zero for unscorable pairs. The partial weight accounts for correlated evidence. Require +50 and positive macro without best, plus no worse worst-condition net vs original joint. Fit both scorers on identical double exclusions. Do not tune the weight.

The seven-source predictor reproduced all 1,000 `afb` answers in order with two workers, no development file in its data home and the cached fold reference fields replaced. Local research sources matched the evaluated build inputs by SHA-256.

The fixed score combination fixed 1,488 and broke 1,140 (+348; +0.1432 macro points, +0.1118 without best), but reduced the worst net vs original joint from +2 to −14. Reject it. Test a structural constraint instead of tuning the weight: grant this second opinion only when B and the seven-source selector disagree. Compare two policies: (1) permit any chain-assisted decision there, (2) permit only a veto back to B. Keep the same gain, concentration and worst-condition requirements; choose higher macro, simpler veto within 0.01 points. This uses no other questions at inference.

Restricting the learned chain to disagreements gained 63 but had a worst net of −14; veto-only lost ten. Neither passed. Reassess **selection evidence**, rather than further changes to this chain or its weights. Hypothesis: raw support for an edit omits how many *different* outcomes occurred in the same context. Compare conditional edit frequencies at copied-run boundaries vs conditional whole-script frequencies on prefixes and suffixes vs both. Use training-complement counts alone; identical proposal sets and five training passes. Require +50 over seven, positive macro without best, worst net vs prior joint ≥+2 as before. Choose highest qualifying macro, favor fewer mechanisms within 0.01 points.

## Representation reassessment before results

Conditional edit, script and combined support changed discovery correctness by −21, −127 and −41 respectively. None qualifies. A frequency numerator and denominator alone did not resolve selection. New generation is still necessary on the smaller training folds: even the seven-source pre-gate union reaches only 220,554/243,039 there. That is not a bound on development, where the union exceeds 91%.

Test two independent representations: induced character classes and mobile slots; predictive compression of paradigms. On the same single exclusions require each to find at least 250 new correct forms beyond the old inventory and all previously tested standalone generators (including channel and bridge), not counting its new sibling against it. For qualifiers test adding each to the seven-source setup and their union if both pass. Require +50 net over seven, positive macro excluding best and worst vs prior joint ≥+2. Use only training-derived evidence for selection.

The first skeleton job captured a draft before the researcher finished fixing empty-slot binding. The completed code was evaluated separately as `tier`; only the completed version counts. It found 402 independently new forms, clearing the screen. For eighth and ninth proposals keep all existing seven-source feature IDs unchanged, add corroboration indicators and bundle-specific interactions for the additional votes, and include the new forms in both recombination and selection. Use the same model, margin and training folds.

Character-class induction fixed 6,783 and broke 35,582 standalone against B; predictive compression fixed 5,811 and broke 29,976. Compression contributed only 118 independent new answers, below the 250 screen. An initial nested launch inadvertently selected compression instead of the character-class model (mask 895). Its scores were excluded without inspection. The replacement mask 4863 was mechanically checked to select exactly source positions 0 through 7, not position 8. Both final standalone source checksums matched.

### Eighth-source decision, before development scoring

The tier model fixed 878 and broke 637 relative to seven sources across the excluded folds (+241, +0.0989 points, +0.0433 without the best). Worst net vs prior joint was +4. Freeze the eighth source with the seven existing agreement bits unchanged; the tier contributes its own flag, vote/beam indicators and a request-specific interaction. As with the bridge, require positive full and reduced net vs seven and a positive full paired-key lower bound for retention. Keep the existing seven-source path otherwise. Do not retry or tune on development results.

### Eighth-source outcome

Reject the eighth source. All 54 outputs passed checksum verification; 146 Rust tests, four Python tests, formatting, Clippy and Rust 1.88 checks passed. Compared with seven on reused development questions (points, same 2,000 paired draws):

| Fit | Correct | Fix / break | Δ27 [paired keys] | Grouped languages | Δ25 [paired keys] | Without `sme` |
|---|---:|---:|---|---|---|---:|
| Full | 23,660 | 75 / 77 | −0.0074 [−0.1405, 0.1143] | [−0.1231, 0.1037] | −0.0080 [−0.1381, 0.1213] | −0.0385 |
| Reduced | 23,532 | 60 / 75 | −0.0556 [−0.1493, 0.0528] | [−0.1556, 0.0500] | −0.0440 [−0.1540, 0.0665] | −0.0769 |

Full coverage rose by 35 to 25,146 but correct decisions did not increase. Keep seven sources. No development retuning.

### Order sensitivity, before scoring

On the fixed seven-source candidate sets, test averaging four independently ordered selector fits (five passes each, key permutation salts 0–4, 5–9, 10–14 and 15–19). Compare averaged weights to original, not best seed. Count changes from the second order alone as a sensitivity diagnostic. Require +50 net on 243,039 nested exclusions, positive macro without best, worst net vs prior joint ≥+2. No claim about production cost.

The original fit replayed exactly. Changing order alone changed 2,542 decisions. Averaging fixed 470 and broke 442 (+28; +0.0116 points, +0.0065 without best; worst vs original joint −11). Reject: order affects individual answers but averaging failed both safeguards.

### Decision-aligned training, before scores

The model learns against all rival forms but at inference a challenger must beat the incumbent by 0.5. Test a 2×2: add the same incumbent bonus to training logits or not; train against only the strongest incorrect rival rather than all incorrect forms or not. Keep all correct derivations, the five passes, existing candidate sets, and prediction margin. Require exact control replay, +50 net over seven, positive macro without best, worst net vs prior joint ≥+2. Choose best qualifying macro; prefer one change within 0.01 points, then incumbent bonus alone.

Decision training replayed the baseline exactly. Bonus alone fixed 1,040 and broke 1,076 (−36), strongest rival fixed 644 and broke 840 (−196), both fixed 1,235 and broke 1,289 (−54). Reject all three.

### Local source reliability, before scoring

Instead of counting edit occurrences, measure when a generator wins disagreements with B. Use double-exclusion predictions only. For an inner teaching row, use other keys in that same inner exclusion (so neither its key nor the outer fold taught those generators). For the outer query, pool all four inner exclusions; no outer labels enter counts. Test request-specific vs spelling-specific (one to three letters on either edge) vs both. Use smoothed win shares only on decisive disagreements. Keep proposal lists, training and margin unchanged. Require exact control, +50 net, positive macro without best, worst vs prior joint ≥+2, favor one mechanism within 0.01 points, then request alone.

The control replayed exactly. Request reliability fixed 342 and broke 359 (−17); spelling fixed 750 and broke 894 (−144); together they fixed 836 and broke 939 (−103). Reject all. These are results for local win counts, not an upper bound on learnable source trust.

### Reverse inference, before results

Instead of asking a generator for another candidate, ask two independent questions of each repaired proposal: can we recover the lemma given its cell, and can we recognize the requested grammatical cell? Fit each model from exactly the generator teaching complement. Compare neither (exact replay), each alone, and both on identical lists. Retain the existing selector, margin and passes. Require +50 net over seven, positive macro without best, worst vs prior joint ≥+2. Prefer highest macro; within 0.01 points prefer one module, then inverse alone. No development scoring unless qualified.

Reverse control replayed exactly. Inverse alone fixed 769 and broke 712 (+57, worst −4), recognition alone fixed 478 and broke 479 (−1, worst +1), both fixed 947 and broke 840 (+107, +0.0439 points, +0.0324 without best, worst 0). None passed the +2 worst-condition floor.

### Corroboration before scoring

On the saved nested predictions, require the reverse pair and the earlier chain product to agree on a change to seven; otherwise retain seven. This is majority voting with ties to seven, not a new weight fit. Require the same +50, positive without best and +2 floor. Check the two input gains independently.

Corroboration reproduced both inputs and fixed 381 vs 218 breaks (+163, +0.0671 points, +0.0578 without best, worst +3). Freeze this decision rule. Integrated implementation uses existing teaching proposal order, input order for reverse fits and skips missing B lists for chain teaching as for the existing selector. Treat as a setup comparison. Retain only if both full and reduced net vs seven are positive and full paired-key lower bound is positive. Otherwise retain seven. No development tuning.

### Corroborated decisions on development

Reject. Full 23,661 and reduced 23,544, below seven in both cases. The joint rule changed only 51 full answers (25 fixes, 26 breaks), far less than the 908 net needed. Even perfect routing between these two predictions could not suffice. This is evidence about these systems, not an information limit. All 54 checksums, formatting, Clippy, Rust 1.88, 153 Rust and four Python tests passed. Same reused questions, paired protocol and units as above.

| Fit | Fix / break | Δ27 [paired keys] | Grouped languages | Δ25 [paired keys] | Without largest |
|---|---:|---|---|---|---:|
| Full | 25 / 26 | −0.0037 [−0.0573, 0.0492] | [−0.0500, 0.0481] | −0.0080 [−0.0648, 0.0472] | −0.0231 (`nav`) |
| Reduced | 25 / 28 | −0.0111 [−0.0708, 0.0441] | [−0.0643, 0.0444] | −0.0120 [−0.0759, 0.0501] | −0.0269 (`grc`) |

### Structural decomposition before scores

Test two alternatives to reranking the same list: a cascade learning transformations of successive intermediate strings, and constituent induction to transfer inflections between compound families. Require at least 250 independently new correct predictions on single exclusions against the earlier repaired inventory plus template, span, class, analogy, program, paradigm, channel, bridge, tier and compression (not the new sibling). As in the tier experiment, integrate qualifiers separately and together, keeping the first seven vote bits and adding separate indicators. Select highest macro with +50 over seven, positive excluding best and worst net vs original joint ≥+2; within 0.01 points prefer fewer generators, then the smaller source file. No development tuning.

The ordered cascade fixed 7,813 and broke 29,283 vs B standalone. Of 1,032 hits outside the old inventory plus first three proposals, 376 were independent of the other previously screened generators. It qualifies for nested selection.

The constituent grammar fixed 7,447 and broke 28,731; 862 new, 303 independent. Both qualify. Checked the source positions mechanically: 16639 adds cascade, 16767 adds constituents, 16895 adds both. The constituent source is smaller (11,722 vs 16,893 bytes).

The cascade alone fixed 1,097 and broke 763 (+334); constituents fixed 758 and broke 633 (+125); both fixed 1,368 and broke 959 (+409, +0.1682 points, +0.1486 without best). All failed the worst-condition floor versus the prior joint (−5, −2, −8 respectively). No development measurement.

### Separate corroboration, proposal and recombination before scoring

The structural additions changed three things together: agreement features, candidate lists and the alignment matrix used for local support and recombination. Keep both new sources' agreement indicators, then independently vary admitting their whole forms and including their emissions in the matrix. Original seven control unchanged. Replay all-on exactly against 16895. Use the existing +50 over seven, positive without best, worst vs prior joint ≥+2. Choose highest qualifying macro; within 0.01 points favor fewer changes to seven, then preserving the matrix. No language-specific routing.

All-on options and margins exactly replayed 16895. Agreement only: 589 fixes, 401 breaks (+188, +0.0773 macro points, +0.0666 without best, worst +2). Whole additions: 1,002/690 (+312, worst −8); matrix additions: 1,210/848 (+362, worst −6). Only agreement qualifies. Freeze that variant for paired development: seven proposal sources plus two evidence-only votes. Require unchanged coverage per condition, positive full and reduced net vs seven and positive full paired-key lower bound. Otherwise retain seven. No retry based on development outcomes.

### Frozen evidence-only result

Retain the two witnesses in the experimental CLI. **23,686/27,000 (87.726%)** full, 884 short; 23,571 reduced. The 54 fit/condition coverage counts matched seven exactly. Full: 25,111 covered, 1,889 misses outside and 1,425 inside, four gaps. Discovery 205,719/243,039. These are reused development measurements, not fresh confirmation. Paired percentage-point changes follow the same 2,000-draw protocol.

| Fit vs comparator | Fix / break | Δ27 [paired keys] | Grouped languages | Δ25 [paired keys] | Without largest |
|---|---:|---|---|---|---:|
| Full vs seven | 60 / 36 | +0.0889 [0.0065, 0.1648] | [0.0222, 0.1577] | +0.0920 [0.0100, 0.1699] | +0.0692 (`fra`) |
| Reduced vs seven | 68 / 44 | +0.0889 [0.0027, 0.1797] | [0.0241, 0.1593] | +0.1120 [0.0236, 0.2052] | +0.0769 (`grc`) |
| Full vs joint | 332 / 139 | +0.7148 [0.4695, 0.9598] | [0.3769, 1.1037] | +0.6360 [0.3826, 0.8898] | +0.5731 (`sme`) |
| Reduced vs joint | 335 / 161 | +0.6444 [0.3927, 0.9163] | [0.3407, 1.0222] | +0.5920 [0.3336, 0.8610] | +0.5154 (`sme`) |
| Full vs ranked | 527 / 242 | +1.0556 [0.6532, 1.4584] | [0.5889, 1.5556] | +1.0600 [0.6539, 1.4875] | +0.9154 (`sme`) |
| Reduced vs ranked | 550 / 248 | +1.1185 [0.7452, 1.5546] | [0.6577, 1.5929] | +1.1080 [0.6818, 1.5526] | +0.9846 (`sme`) |

Full vs B: 866 fixes, 227 breaks (+639). Worst vs seven −3 (`sqi`), vs joint −3 (`bel`), vs ranked −12 (`bel`), so no production promotion. No quiet-machine or per-part clearance. All 150 research Rust and four Python tests, formatting, Clippy and Rust 1.88 checks passed. Verified checksums for all 54 outputs and all active study sources; the remote mirror additionally held four unregistered files from rejected trials.

The two-witness `predict` command reproduced all 1,000 `afb` answers in NFC question order with two workers, a training-only data home and altered reference fields in the cached reports. The downloaded TSV matched the remote checksum.

### Transfer of evidence-only voting, before scores

Test whether earlier graphone and compression models with weak standalone results are useful as witnesses only. Keep seven generators and both accepted witnesses fixed. Test graphone, compression and both, replaying the two-witness control exactly. Require +50 over 205,719, positive macro without best and worst vs original joint ≥+2. Prefer the highest qualifying macro; within 0.01 points prefer fewer additions, then graphone. No development tuning.

Graphone fixed 151 and broke 117 (+34), compression 135/132 (+3), both 207/182 (+25). All failed the gain threshold. Two-witness control replayed exactly.

### Source coherence, before scoring

The existing local agreement counters enumerate nonempty forms, so abstention can shift the meaning of subsequent source indices. Also, two separated edits can each have strong local support without a single model supporting both. On the two-witness control, independently test stable source IDs for mismatch counts and evidence for joint support across disputed columns (weakest pair, unsupported pairs, minimum donor switches and unsupported sites). Keep the candidate sets and beam generation unchanged. Require exact baseline replay, +50 over 205,719, positive macro without best, worst vs prior joint ≥+2. Prefer highest qualifying macro; within 0.01 points prefer fewer changes then stable IDs.

Exact control replay passed. Stable IDs fixed 106 and broke 86 (+20), joint support 220/220 (0), combined 269/247 (+22). None qualified.

### Recombination headroom, before counts

Diagnose the 22,485 single-exclusion rows missing from pre-admission lists. For each, compute whether the reference string is an exact concatenation of one emission at each aligned column, without beam pruning. Compare current matrix, then add witnesses, all B beam entries, repaired choices and the lemma copy, then all previously screened auxiliary generators. Count separately direct matches among expanded inputs, and whether the closest listed answer is within one or two scalar edits. Use raw NFC inputs and literal concatenation, not a claim about all possible normalizations or alignments. Gold only for diagnostics, never a prediction. Require exact two-witness replay and coverage totals. If at least 2,000 missing forms are constructible beyond direct matches, prioritize a new structured decoder; otherwise prioritize generation outside this space. This diagnostic is not an information limit.

All 27 conditions replayed exactly, 243,039 rows and 220,554 covered. Of 22,485 missing, 11,947 were one scalar edit and 5,743 two edits from the nearest listed answer. The original matrix inputs directly contained 162 (pre-repair forms can differ from admitted answers); 1,114 constructible including those, 952 beyond direct. Adding the witnesses, all beam entries, repaired choices and lemma gave 1,200 direct / 3,345 constructible / 2,145 beyond direct. Adding channel, compression and tier gave 2,020 / 4,327 / 2,307. The expanded space clears the 2,000 threshold. Even that space misses 18,158 answers under these alignments.

### Expanded decoding, before results

Compare independent transition and donor-block decoders on the largest matrix, four novel forms each, alone and together. Preserve all original choices and features. Add source and within-source rank indicators only for new proposals, preserving the existing repair function. Fit on the complement of each exclusion. Require exact control replay, +50 over 205,719, positive macro without best and worst vs prior joint ≥+2. Favor the best qualifying macro, within 0.01 points favor fewer decoders then greater new coverage. No development tuning.

The control replayed exactly. Transition decoding added 1,520 covered questions and fixed 872 vs 689 breaks (+183). Donor blocks added 2,339 covered, 1,126/920 (+206); both added 2,447 covered, 1,165/941 (+224). All failed the worst-condition floor (−8, −9, −11). The donor-block search uses at most 128 donors and abstains above 64 disputed columns. These are inventory gains, not counts of newly generated forms actually selected.

### Isolate selection of new answers, before counting

Split the change into selecting outside the old repaired list versus reranking within it. For each decoder arm test a novelty-only override: keep the two-witness decision unless the expanded selector chose an answer absent from the original list. No evaluation label is needed to identify such changes. Separately count how many newly covered references actually won. Replay the original inventories on single exclusions, verify 220,554 covered and check that every old prediction is available or a gap. Require +50 over the two-witness control, positive without best, worst vs original joint ≥+2. Prefer the best qualifying macro; within 0.01 points prefer fewer decoders then greater new coverage.

The transition arm selected 521 novel answers, including 112 of its 1,520 new hits; 79 broke a correct prediction (+33). Blocks selected 1,115 novel, including 222/2,339 hits, with 171 breaks (+51). Together 1,161 novel, 220/2,447 hits, 173 breaks (+47). Worst nets −1/−3/−4: reject all. Most of the full decoder gain came from changing decisions *within* the old lists (+177 of +224 for the pair), not selecting newly available answers.

### Local repair outside the matrix, before results

Of the 11,947 missing answers one scalar edit from a listed form, at least 7,620 cannot be produced even by the broadest tested column matrix (subtracting all 4,327 constructible forms regardless of overlap). Compare two learned repair generators using spelling evidence and analogical contrasts, separately and jointly. Each may add at most four distinct new NFC forms per query. Fit only on the same teaching complement; rank as for the expanded decoders. Measure coverage and exact nested decisions, including the fraction of new hits selected. Require exact replay, +50 over 205,719, positive macro without best, worst vs original joint ≥+2. Choose highest qualifying macro; within 0.01 points prefer fewer repairers then greater new coverage. No development tuning.

The control replayed exactly. Masked spelling repair added 4,041 covered forms, of which 293 were selected correctly. It fixed 1,511 and broke 1,146 (+365, +0.1498 points, +0.0932 without best, worst +1). Alignment contrasts added 1,834, selected 55, fixed 847 and broke 771 (+76, worst −4). Both added 4,785, selected 303, fixed 1,640 and broke 1,310 (+330, worst 0). None reached the +2 floor; no development evaluation.

### Repair decision decomposition, before scoring

On the strongest repair arm (masked spelling), decompose the net gain into changes to novel answers versus changes among existing answers. Test keeping only each respective class of change, falling back to the two-witness decision otherwise. Also test independent corroboration: apply the spelling decision only if the combined expanded matrix selector agrees, regardless of novelty. Use only predictions for routing. Check the decomposition against +365 and 293 new hits. Require +50 over 205,719, positive macro without best and worst vs original joint ≥+2. Prefer highest qualifying macro, within 0.01 points prefer fewer models then fewer changed decisions. No language-specific exception.

Novel-only changed 1,122 answers, fixed 293 and broke 152 (+141, +0.0578 points, +0.0141 without best, worst +2). Within-list changes fixed 1,218 and broke 994 (+224, worst +1). The sum reproduces +365. Agreement with the combined matrix fixed 579 and broke 411 (+168, worst −2). Only novel-only qualifies. Freeze the two separately trained selectors with identical original candidates. Apply the expanded winner only if its repaired string is absent from the original repaired list. Use input order for masked repair training and the existing generator ordering otherwise. Require positive full and reduced net vs witnesses, positive full paired-key lower bound, and no coverage loss in any condition. Otherwise retain witnesses. No development retuning.

### Novel-only repair development result

Full **23,703**, reduced 23,583; coverage 25,437 and 25,433 respectively, no condition loss in coverage. Reject under the frozen rule: both point estimates improved but the primary full paired interval included zero. The 25-condition result is not a substitute. The verified two-witness implementation remains active. The private repair build passed 153 Rust tests, four Python tests, formatting, Clippy and Rust 1.88 checks. All 54 output checksums passed.

| Fit vs witnesses | Fix / break | Δ27 [paired keys] | Grouped languages | Δ25 [paired keys] | Without `sme` |
|---|---:|---|---|---|---:|
| Full | 27 / 10 | +0.0630 [−0.0078, 0.1483] | [−0.0138, 0.1593] | +0.0760 [0.0045, 0.1713] | +0.0308 |
| Reduced | 22 / 10 | +0.0444 [−0.0076, 0.1055] | [−0.0148, 0.1192] | +0.0560 [0.0037, 0.1212] | +0.0231 |

### Learning from uncovered lists, before scoring

The listwise objective skips a teaching query if none of its proposals is correct. Test three alternatives on the original two-witness lists: treat all nearest scalar-edit candidates as tied positives on uncovered lists; do the same only when distance is one; or add a zero-logit “none correct” alternative to every teaching softmax, with its target positive only on uncovered lists. The last arm is a training objective only, never a new inference choice. No change to the admission gate, proposal sets, five passes or prediction margin. Fit using only inner double-exclusion supervision. Require exact control, +50 over 205,719, positive macro without best and worst vs original joint ≥+2. Prefer highest qualifying macro, within 0.01 points prefer distance one, then unrestricted nearest, then null.

Exact control replayed. Unrestricted nearest targets fixed 1,369 and broke 1,649 (−280); distance one 1,056/1,144 (−88); null 1,227/1,448 (−221). None qualified.

### Auxiliary contrastive teaching, before scoring

Test a second listwise task on inner teaching rows only. Compare distinct repaired spellings with their true label, inserting that label if absent, stripping all source identity, rank and matrix evidence from every form on this auxiliary list. Keep edit features and complement counts, sharing their weights with ordinary ranking. No synthetic row participates in admission, outer prediction or coverage. Compare missing-only, covered-only and all ambiguous lists versus exact original nested control. This distinguishes the value of learning on missed answers from extra training on examples the selector already sees. Five passes and ordinary margin unchanged. Require +50 over 205,719, positive macro without best and worst vs prior joint ≥+2; within 0.01 points prefer fewer auxiliary lists.

The control replayed exactly. Missing-only fixed 1,763 and broke 1,743 (+20, −0.0159 macro points without the largest winner, worst −15). Covered-only fixed 1,399 and broke 1,921 (−522); all ambiguous lists fixed 1,994 and broke 2,138 (−144). Reject all three.

### Individual donor transfer before scoring

An independent reviewer again rejected the inference of a population ceiling from sparse repeats or candidate failures. Test their proposed alternative: learn whether individual donors transfer correctly rather than infer a global class. Retrieve up to 32 same-cell examples from different canonical keys. Learn pairwise ranking from successful vs failed script transfers within the generator teaching complement. Aggregate donor weights by spelling. Compare fixed spelling similarity vs learned weights on identical pools; use all distinct transferred answers, ranking and binned mass features, retaining original proposals. Measure standalone accuracy with abstention retaining B and on disagreements where the pool contains the answer. Require exact two-witness control replay. The learned mechanism must beat fixed on standalone and nested accuracy, in addition to +50 over the retained control, positive macro without best, and worst vs prior joint ≥+2. Fixed is a comparator, not a backup finalist. No development tuning.

The control replayed exactly. Both arms offered 1,811,160 spellings across 243,039 questions, with 207,631 correct in the donor pool and 226,377 in the expanded lists (+5,823). Standalone correct rose from 171,319 to 192,431 (+21,112); on 169,573 contested rows containing the correct donor answer, 129,250 to 150,362. The transfer signal is real on these folds, but the standalone model still trails B (199,851). The fixed nested selector fixed 1,752 and broke 1,514 (+238), learned fixed 1,881 and broke 1,486 (+395, +0.1619 macro points, +0.0832 without best). Both lost 39 in the worst condition vs prior joint. Reject both as full-pool additions.

### Donor admission, before scoring

The matched learned-vs-fixed comparison isolates ranking, but both full-pool systems let weakly supported alternatives compete. Test scoring the existing list only versus admitting just the leading transferred spelling. Cross each policy with fixed and learned weights, keeping all donor scores available to the ranker. Require identical standalone and oracle counts to the first run, unchanged evidence-only coverage and nondecreasing top-one coverage. Compare against the previously replayed witness control. Learned must beat fixed on the same policy and pass +50 over witnesses, positive without best and worst vs prior joint ≥+2. Prefer higher qualifying macro, favor no new candidates within 0.01 points. No condition-specific decisions.

All matched standalone and pool totals reproduced. Evidence alone retained 220,554 covered; fixed weights fixed 324 and broke 263 (+61), learned 555/304 (+251, worst 0). Admitting the top spelling added 331 covered for fixed and 442 for learned. Fixed 524/416 (+108); learned 829/481 (+348, worst −5). Both learned policies beat their matched controls but failed the condition floor.

### Direct transfer gate, before scoring

A learned selector with donor features can change answers even when the transferred spelling does not support the change. Test requiring the proposed change itself to be the highest-weight donor spelling; otherwise retain the two-witness output. Compare on the two preceding admission policies, fixed and learned. Reproduce all four selectors and both standalone hit counts. Require the same matched gain, +50 over witnesses, positive macro without best, and worst vs prior joint ≥+2. Prefer higher qualifying macro, favor evidence-only within 0.01 points. No threshold search.

The standalone counts and four reference gains reproduced. With direct corroboration, fixed evidence gained 24 vs learned 212 (382 fixes/170 breaks; worst +1); fixed top admission gained 85 vs learned 320 (601/281; worst −2). Neither learned policy qualified.

### Donor agreement decomposition before scoring

Partition the preceding decisions by whether learned weighting actually changed the donor pool winner. Does learned weighting add value when it changes the proposed surface, or mostly by recalibrating shared winners? Test applying direct corroboration only on changed winners versus only on shared winners, keeping the original two-witness selector elsewhere. Same two admission policies, matched fixed comparisons and +50/positive-without-best/+2 requirements. Choose best qualifying macro; within 0.01 points prefer no admission then changed winners. Check that each pair of partitions sums to its original net. End this routing analysis here rather than search thresholds.

The partitions sum to the original nets. Changed-winner evidence: fixed −9, learned +118 (192/74, +0.0485 macro points, +0.0363 without best, worst +2). Changed-winner top: fixed −17, learned +135 (worst +1). Shared-winner evidence: fixed +33, learned +94 (worst +1); shared-winner top: fixed +102, learned +185 (worst −1). Only changed-winner evidence qualifies. Freeze it for paired evaluation: no new forms; use the donor-informed selector only when it agrees with the learned winner and that differs from the fixed winner. Require unchanged coverage, positive full and reduced net over witnesses and positive full paired lower bound. Otherwise retain witnesses; no tuning.

### Changed-winner development result

Full 23,695 and reduced 23,593, coverage unchanged for all 54 outputs. Reject: the full paired-key interval includes zero. The reduced interval and language sensitivity do not replace the primary measure. Formatting, Clippy, Rust 1.88, 153 Rust tests and four Python tests passed. Verified all 54 output checksums, archived the inactive port and rechecked the retained source hashes.

| Fit vs witnesses | Fix / break | Δ27 [paired keys] | Grouped languages | Δ25 [paired keys] | Without `sme` |
|---|---:|---|---|---|---:|
| Full | 18 / 9 | +0.0333 [−0.0028, 0.0718] | [0.0038, 0.0667] | +0.0320 [−0.0042, 0.0740] | +0.0231 |
| Reduced | 28 / 6 | +0.0815 [0.0330, 0.1342] | [0.0214, 0.1593] | +0.0840 [0.0357, 0.1376] | +0.0577 |

### Dependence within teaching keys, before scores

The optimizer sorts by key each pass, so all observed cells of one teaching key update consecutively. Repeated evidence could distort the selector even though the outer key is excluded. Independently test interleaving the cells of different keys and equalizing each key's total gradient mass by dividing each row gradient by its number of eligible rows for that part. Keep all five passes, original feature sets, gate and inference. No other question at prediction. Require exact replay, +50 over 205,719, positive macro without best, worst vs prior joint ≥+2. Prefer higher qualifying macro, then one change within 0.01 points, then interleaving alone.

The control replayed exactly. Interleaving fixed 1,084 and broke 1,378 (−294), key normalization 1,510/2,113 (−603), both 1,626/2,388 (−762). Reject. Dividing gradients also changes the adaptive optimizer's effective step sizes; this is not evidence that rare keys intrinsically matter less.

### Contrastive corrections relative to the vote, before scores

The selector currently describes how each candidate differs from the lemma. Test whether recurrent *errors of the incumbent* are easier to recognize by aligning its repaired surface directly to each repaired challenger. Extract the differing spans with immediately adjacent context, optionally conditioned on request or lemma edges. Separately model the pair of whole lemma-to-output scripts, conditioned on request or lemma edges, so that an edit can depend on the particular alternative being rejected. Test neither, each and both, preserving the two-witness proposal sets and learning procedure. Require exact control, +50 over 205,719, positive macro without best, worst vs prior joint ≥+2. Within 0.01 macro points prefer one representation then paired scripts.

Exact replay passed. Direct corrections fixed 617 and broke 531 (+86, worst −5); script pairs 131/131 (0, worst −6); both 648/581 (+67, worst −7). Reject all.

### Teaching-set stability, before scoring

The previous order test changed the order of selector updates without changing proposals. Instead perturb the teaching set that produced the proposals: for each outer question compare the ordinary four-fold fit against the four three-fold fits omitting one more fold. Use the same outer selector weights on all five lists. No supervision on outer keys, no access to other questions as inputs. Verify identical canonical question sequences after filtering each double exclusion to the outer fold, and exact original prediction replay. Test plurality with ties retaining the full answer, strict majority (three or more of the four omissions), and unanimity of omissions. Keep full answer on no consensus or abstention. Count raw additional correct answers available across the omissions separately. Require +50 over 205,719, positive macro without best and worst vs original joint ≥+2, prefer highest macro and then stricter consensus within 0.01 points. No development tuning.

Exact replay and order checks passed. On 207,698 of 243,039 questions all five agreed. At least one omission rescued 8,342 misses, but no omission position alone matched the original (203,415–204,093 vs 205,719). The four omissions overlap, not independent replications. Plurality fixed 1,956 and broke 1,306 (+650, +0.2676 macro points, +0.2296 excluding best, worst +3). Majority gained 607, unanimity 299. Plurality wins.

### Stability lock before development

Fit four additional versions of B and the nine auxiliary sources, omitting a quarter of eligible canonical keys each time. Use the existing seeded key order, round robin modulo four over eligible keys (all for full, nonreserve for reduced). This preserves the discovery omission fraction and vote count, not the exact fold assignment. Retain input order for B and use the primary auxiliary fit order restricted to surviving keys. Keep the same selector training as the two-witness reference. Count the primary answer plus the four omissions, including gaps. Switch only to a unique nonempty plurality; otherwise retain primary. Report primary list coverage and additionally coverage including omission decisions. Require full and reduced net positive over witnesses and positive full paired-key lower bound. No tuning on development. Five fits are unlikely to pass cost limits; no production change. Cap each condition/fit at two hours; verify train-only reproduction separately if retained.
