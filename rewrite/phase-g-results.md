# Phase G — prediction changes and evidence

**Two changes shipped.** [#141](https://github.com/gold-silver-copper/flexion/pull/141) ranks already verified source words better. [#142](https://github.com/gold-silver-copper/flexion/pull/142) uses a caller-supplied principal part to correct a wrong intermediate prediction. Both are deterministic Rust, with no new language configuration, training inputs or model files.

| Frozen replication | Before → after | Fixed / broken |
|---|---:|---:|
| Greek verb, read a spelling back to any attested word-and-cell pair | 140 → 438 / 2,000 | 299 / 1 |
| English verb, same task | 1,557 → 1,611 / 2,000 | 59 / 5 |
| Latin noun, same task | 871 → 920 / 2,000 | 52 / 3 |
| Greek verb, generate from full spelling and dictionary principal parts | 57,285 → 58,568 / 70,435 | 1,283 / 0 |
| Greek verb, generate from bare headword | 48,108 → 48,108 / 71,418 | 0 / 0 |

Reverse ranking changed which answers appeared first. The set of available readings without a limit stayed the same. In contrast, 1,106 of the Greek generation fixes were previously missing even at the bottom of the list. The biggest limitations are the lack of a bare-headword gain, concentrated generation wins and a small reverse loss for Turkish verbs. No confidence adjustment shipped.

Reference: `551d12388b23cd1185533090a37711b0d43de1b9` (#140). Started 2026-12-12 23:58:02 UTC; deadline 2026-12-15 01:58:02 UTC including waits. Private run ledger: `flexion-phase-g/run.6W4kqf`. Unrelated worktrees, owner summary and prompts are outside all experiments.

## Frozen comparisons

- Reverse: first 2,000 distinct surfaces per set in the existing mixed order, or all when fewer. First 250 are a historical diagnostic, never a selection target. Separate listed, unseen families, and surface-overlap strata; joint recovery requires the same lemma and cell on one reading. Report genuine owner-specific change as well as generous ambiguity-aware surface recovery. Count connected family components for uncertainty. Keep gold, surface text, normalization, owners and result limits fixed. Audit raw, normalized and truncated results, omitted mass, order and repeated calls. Greek unseen verb joint top-1 must gain ≥3 percentage points on folds 2 and 3 with positive mean owner change, English verb and Latin noun joint top-1/top-3 loss ≤1 point, listed loss ≤0.4 points and no any-rank loss. No change to listing eligibility.
- Initial reverse screen: outer fold 2's training families only, reserving tenth 4 for proposals and outcomes (fit on 1,5–9). The runtime grammar, mark model, index and inventory are fitted only on the other families. No training of a selector on development or replication labels. Compare always-off and always-on class frequency with competing mechanisms. Choose on the large fold-2 roster after inner screening; freeze one finalist before one fold-3 run. Fold 3 is replication, not a pristine test. No tuning on final or sealed families.
- Forward stems: training-only screen, strict fold-2 Headword ≥1 point and positive mean per-entry change, then the same on one frozen replication, no material loss of coverage or unexplained loss >0.2 points on another principal category. Compare isolated arms against the same inputs with `xtask compare --strict`. No rerun of the spent official benchmark. Confidence: compare fixed training-only policies with both identity and incumbent; lower Greek verb ECE on development and replication, no Brier deterioration, top-1 loss ≤0.2 points and no coverage loss.

## Work log

- 23:58–00:02 UTC: checked main, CI, worker and cloud state; verified historical research patch checksums. Prepared isolated research lanes and private artifacts. One bounded `c3-standard-22` Spot VM, separate target trees. Started inverse proposal tracing and independent stem, ranking and damage investigations. All figures below must be interpreted at their named input condition, not as improvements to the blinded headline.
- 00:02–00:30 UTC: reproduced the old frequency pilot on fold 2. On the nested 250, Greek 14→65 (52 fixed/1 broken), Latin 111→124 (27/14), English 198→184 (7/21). All 21 English breaks inspected: 20 share a cell across competing lemmas, 20 replace a regular analysis, none are listings. Median seven lemmas, forward score gap 0.00063, class support 9,167→11,379. All seven fixes crossed cells; median two lemmas and gap 0.01469. In 2,000 English queries, 184/199 breaks vs 6/75 fixes share cells; the Greek fixes usually span cells (367/441) and leap from rare classes (median 6→142). In Latin the same-cell condition also catches real fixes (113/236). Stem retention, syncretism and ending evidence alone do not establish the true lemma. In particular adding a letter to the proposed base can be linguistically legitimate **or** a side effect of reversing a deletion. The runtime can see the verified cells, rule evidence and class counts, but not the correct answer.

### Reverse screening, not shipping results

The forward score is conditional on an already chosen word. Forward verification proves compatibility, not that a proposed base is likely. Compare [pymorphy2's suffix analyzer](https://github.com/pymorphy2/pymorphy2/blob/master/pymorphy2/units/by_analogy.py) (counts over matching parses) and [Cotterell et al., 2016](https://aclanthology.org/W16-2002/) (directional edit sequences). A forward rule's success is not its inverse's precision. No external model or code imported.

| Cached development arm (2,000 unseen each) | Greek verb | English verb | Latin noun |
|---|---:|---:|---:|
| Incumbent |91|1554|858|
| Class prevalence |518|1430|983|
| Per-grammar on/off from excluded training families |518|1554|983|
| Learned paired choice |518|1616|984|
| Smoothed inverse edit reliability |283|1644|1180|
| Protect regular competition, weight remaining guesses by log class size and rule support |513|1609|858|

Training-only controls use tenth 4 predictions with their families excluded from both grammar and proposals. The last arm gained 475/34/10 net there. It uses no auxiliary model, out-of-fold retraining at build time, per-language switch or ambiguity threshold. Its tradeoff is foregoing most Latin gains. Screen files `screen6`, `screendev`, `selector` retain the exploratory variants; screening is not replication.

The incumbent's 2,000 unseen answers split into first / verified but lower / proposed pair but no verified joint match / no pair found by the diagnostic: Greek 91/1,338/41/530, English 1,554/438/3/5, Latin 858/1,122/15/5. The last two are approximate diagnostics: the proposal trace can miss a normalized spelling, unlike the API comparison. Only the second column can move to first by sorting.

### Public-path development check, 00:34 UTC

Early candidate `fecf7f7d`, reviewed independently by Sol, Astra and Grok. Resolved the listing masking the unlisted leader, tested protection of a third regular base, and checked that verified cells are sorted for binary search. Three reviewers approved the scoring logic. Focused tests (8) and Clippy passed. An external Rust binary linked separately to the original and candidate checked 162 generated fixture round trips including limit 0 and cache equality. Three additional first places, none lost: invented `thrabs` now returns `thrab` instead of `thrabs`; `φῐβεύουσῐ` gives the key of `φιβεύω` instead of `φῐβευουσῐμῐ` (8th→1st); `δρῐπτεύουσῐ` gives the key of `δριπτεύω` (5th→1st). These are illustrative inventions, not held-out answers.

On development, the two runtime arms used one training grammar and independent caches. Compared surface, gold, owners and hashed family, normalization, limits, inventory and training manifest, and matched baseline ranks against the original implementation. No empty-answer changes. Greek unseen at ranks 2–10 / beyond rank 10 improved from 667/671 to 791/125. Of 1,993 unseen spellings not written by a training entry, 86→508 correct; the gain isn't spelling overlap. On the historical 250, Greek 14→71 (57/0), English 198→204 (6/0), Latin 111→110 (0/1). Greek gains 22.8 points vs the earlier 20.4. The Latin micro-sample loses one, while the large roster is flat.

**Do not ship the above version.** At 00:37 the wider development audit caught Turkish verbs −151/2,000 (67 fixed, 218 broken). No replication opened. Of those 218 breaks, 214 replaced regular with regular, none shared cells. Median support rose 117→341 but the incumbent's median ending evidence was unanimous. A common class isn't stronger evidence than a rare but consistent rule. Required no secondary unseen top-1 drop >1 point before proceeding.

Tested preserving all productive leaders, weighting productive alternatives by rule share alone, and protecting unanimous productive leaders in addition to the same-cell condition. On excluded training families the last option gained 440 Greek, 37 English, 17 Latin and 125 Turkish answers. On the Turkish development replay it reduced the loss to four (67/71), at some cost to Greek gains. A blanket productive veto gained only one English answer on development. Independent review caught two more issues: applying a between-word prior with only one proposed word, and allowing normalization to round distinct scores to a tie before sorting. Removed zero-mass competitors before they can influence any decision. The next development revision was `90a4ed5e`.

### Confidence (closed, unchanged)

Teach on 5–9, fit on 4, choose on 1 and diagnose on 2. Check selectors first by partitioning 1 by family. Compared actual final Headword winners (gaps count as wrong, probability zero); controls: incumbent and identity. Binary Brier selection and equal-family status fitting retained the incumbent. Continuous interpolation improved Greek inner Brier .198789→.198272 but increased binned calibration error .054836→.057165. No promotion. In the predeclared diagnostic on 2, Greek calibration error improved .08513→.05062 and Brier .20824→.20530 (72,689 cells; both family intervals cross zero), but Latin verbs worsened .02251→.03676 and .17516→.17612 (74,122 cells). English verbs and Latin nouns unchanged. All 180,784 cells answered; zero winner changes with shrinkage, 34 Greek wrong-to-wrong switches with identity. No change in top-three or any-rank gold recovery. 32 strict comparisons passed.

A separate trial conditioned on status and candidate-group competition. On two disjoint Greek checks (16,652/16,303 cells), binned error fell by .00506/.00428 yet Brier **rose** by .00599/.00503; only 14/26 and 16/29 families improved/worsened respectively. No winner changes; four more strict comparisons passed. The apparent benefit vanished holding bins fixed. Neither status nor group count reliably predicts the sign of confidence error across families. No confirmation. Private `phase-g-calibration-{bands.tsv,aggregates.txt}` and `phase-g-group.md` retain status, bands, family intervals and costs. These results use fewer teaching families than the headword experiment; do not compare their absolute accuracies.

### Headword construction, training-only family screen

Reference 42,360 of 65,133 strict Greek verb firsts, 50,171 top-three and 52,433 at any rank. Paired bundles include 322,998 observations across all input modes. Reconstructed paths are diagnostics, not proof of a unique causal chain. Attested-parent substitution recovered letters on 5,638 paths in 96 families; 5,633 parents were themselves absent at every strict rank. The earliest error was a directly built form in 5,168 cases (93 families; 1,606 aorist, 1,327 perfect). Of these, full spelling repaired the same paradigm in 1,477 cases, another binding could supply 251, and 3,440 (82 families) lacked any directly matching parent. Comparing the literal seam, 2,980 had a different front with the ending intact, 674 the converse, 1,514 ambiguous. This does not isolate a sound law. Counts of families can overlap.

| Hypothesis | Strict firsts fixed/broken | Decision |
|---|---:|---|
| Weight derivation edges by parent generation on 218 excluded teaching families |48/216|Six absent→first, but any-rank −355; −0.26 points [−0.63,+0.03], entry −0.14. Wrong direct builds precede relation lookup.|
| Bypass with direct headword edges |0/0|None of 296 alternatives cleared independent paired support.|
| Recombine licensed transformations with slot endings |0/120|One family broke, top-three and any-rank gold recovery unchanged. Six contexts, 22 licensed rules; −0.18 [−0.57,0.00], entry −0.15. Hindsight expanded swap ceiling +3,561 is not a selector.|
| Agreement across prefix siblings (replay only) |747/1,150|516 absent→first but −403 net. Even exact textual roots need not be related; apparent relatives may also reveal imperfect family boundaries. Not eligible for promotion.|

Retained patches and strict artifacts privately (`stem1-impl`, `phase-g-stem3-replay`, `stem1`, `stem3`). Follow-up targets recurring parent changes rather than borrowing sibling answers.

### Class structure and selection, same inner screen

Pooling cell patterns before class formation 350/178 fixes/breaks; rebinding stems 377/249 but 218 first→absent. Retaining useful rare classes 164/6; post-reassignment repairs 2/0. Retention plus shared synthetic patterns 281/7 (263 absent→first; eight families with fixes, one contributed 129). Increment over retention alone 117/1. Net +0.42 points, short of the 652 net forms required. A productive change in one slot doesn't justify borrowing the entire table. No stem promotion or confirmation.

Ranking target set before screening: German noun Headword ≥1 point, positive equal-entry, Greek/Spanish verbs no drop >0.2 points, no any-rank gold loss. Strict comparisons shared 143,745 / 322,998 / 288,704 observations respectively. German written alignment override 790/435, family-majority suffix 295/447, cross-cell coherence 497/299. A selector trained on disagreements from excluded families reached 35,822→36,179 of 38,193 (601/244; 570 fixes already present); +0.935 [0.65,1.22], equal-entry +0.86. Spanish 58,312→58,628 of 59,226 (510/194, 292 absent→first); Greek 42,360→42,146 of 65,133 (808/1,022, 499 absent→first). Greek −0.33 fails the guard. More specific competing edits lacked cross-family support. No advancement. The historical German law example already ranks the right answer first; the damaged alternative is third, so not a new first-answer correction.

### Production selection

- 01:11 UTC. The first Turkish loss was confirmed in the real API (−7.55 points, 95% [−11.21,−4.31]). Superseded `fecf7f7d` before any replication. `90a4ed5e` was also superseded before replication: remember the original dictionary lookup, not a re-keyed display spelling. The frozen reverse implementation is `1425b1b3`, with documentation clarified at `8663a873` ([#141](https://github.com/gold-silver-copper/flexion/pull/141)). Sol, Astra and Grok approved. A rule-built reading can compete for a slot even when its lemma has an unrelated listed exception. That word keeps its dictionary weight. Confirmed unchanged inventory and all three invented improvements above in the final external caller. Nine focused tests passed, including sole lemma, roundoff, evidence and zero mass. Development Greek 436/2,000, English 1,609, Latin 870. The 250 historical cases now give **62/250 Greek** (48/0; +19.2 points, 94% of the original +20.4), 204 English, 111 Latin. Greek ranks 2–10 / beyond rank 10 is now 846/147. Do not use the earlier 513 as the shipping score.
- Principal parts: a synthetic `~ō` class builds `~āvī`, then derives `~istī` by replacing the last `ī`. With the attested perfect `tulī` of `ferō`, the old runtime still constructed `ferāvistī` rather than `tulistī`. The first intervention fixed 576 Greek development citation cells and broke none, but also copied incompatible clues when no change fit and mishandled compound boundaries. Reproduced the fallback bug and rejected that revision. An attempted component split fails for ambiguous multiword forms. Keep existing compound and prefix selection; only the original whole word can use the caller's spelling as a substitute, never its recursively considered components. Reject conflicting inputs before discarding redundant clues; keep generated variants, skip cyclic gaps and require a positive source and an applicable relation. Identity copies remain possible for genuine identity relations. The new mechanism uses Rust's Unicode Alphabetic property, not a dictionary validator. Training-only citation improvements fell from +1.96 to +1.84 then +1.60 points as the scope narrowed. The correctness contract matters more than retaining the larger number.

### Reverse API audit (fold 2)

Each unseen row is 2,000 distinct surfaces. A surface is right if a reading matches any attested pair, even one belonging to another owner. The owner delta weights each sampled unseen entry equally and requires its own lemma and cell, not just a homograph. Intervals (percentage points) are 2.5/97.5 percentiles of 2,000 paired resamples of whole connected family components (union across co-owners); **groups/5** = component count / net gain from five largest by query count. **O/A/Ø** = spellings also seen in training / multiple acceptable pairs / no response. **First** and **Top 3** refer to the first one or three readings of an unlimited answer. **Any** is unchanged in both arms, down to individual inventories. Listed column gives joint firsts and its own denominator.

|Language and part|Joint first|Fix/break|Top 3|Any|Δ points [95%]|Owner Δ (n)|Groups/5|O/A/Ø|Listed|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|ancient-greek-verb|91→436|349/4|232→814|1429|+17.25 [14.04,20.41]|+16.53 (256)|232/13|7/653/1|1702→1708 / 2000|
|english-verb|1554→1609|58/3|1971→1973|1992|+2.75 [2.04,3.51]|+2.73 (1689)|1478/1|0/487/0|1938→1938 / 2000|
|latin-noun|858→870|14/2|1636→1649|1980|+0.60 [0.24,1.03]|+0.62 (1224)|942/0|3/903/0|1919→1919 / 2000|
|ancient-greek-noun|1093→1184|121/30|1641→1758|1951|+4.55 [3.24,5.95]|+3.83 (769)|698/5|8/771/13|1953→1953 / 2000|
|english-noun|1901→1901|4/4|1982→1981|1997|+0.00 [-0.30,0.30]|+0.00 (2051)|1920/0|1/26/0|1974→1974 / 2000|
|finnish-noun|907→954|76/29|1410→1472|1850|+2.35 [1.29,3.34]|+2.46 (1847)|1817/0|5/101/0|1887→1887 / 2000|
|finnish-verb|14→605|591/0|1093→1082|1955|+29.55 [26.66,32.52]|+29.38 (968)|830/17|9/34/0|1831→1831 / 2000|
|french-noun|1904→1904|0/0|1985→1985|1985|+0.00 [0.00,0.00]|+0.00 (1787)|1668/0|1/41/0|886→886 / 896|
|french-verb|1066→1255|196/7|1803→1857|1957|+9.45 [8.21,10.69]|+10.01 (655)|632/7|0/504/0|1970→1970 / 2000|
|german-noun|1477→1507|52/22|1888→1907|1988|+1.50 [0.65,2.35]|+1.38 (1794)|1665/0|0/1281/0|1983→1983 / 2000|
|german-verb|436→497|123/62|998→1136|1378|+3.05 [1.44,4.59]|+2.49 (801)|738/2|0/1334/0|1671→1672 / 2000|
|italian-noun|1315→1323|9/1|1959→1959|1994|+0.40 [0.10,0.75]|+0.38 (1868)|1740/0|1/143/0|1957→1957 / 2000|
|italian-verb|1078→1088|10/0|1629→1638|1945|+0.50 [0.20,0.86]|+0.34 (1119)|803/2|4/734/0|1975→1975 / 2000|
|latin-verb|267→290|40/17|1029→1041|1954|+1.15 [0.47,1.89]|+0.90 (574)|408/-1|0/184/0|1918→1918 / 2000|
|polish-noun|978→997|56/37|1442→1477|1985|+0.95 [0.00,1.89]|+0.77 (1646)|1370/-1|5/637/0|1972→1972 / 2000|
|polish-verb|1431→1446|31/16|1681→1693|1984|+0.75 [-0.10,1.62]|+0.43 (993)|954/1|0/10/0|1977→1977 / 2000|
|russian-noun|904→1004|121/21|1756→1780|1982|+5.00 [3.79,6.27]|+4.88 (1434)|1300/3|1/422/0|1924→1924 / 2000|
|russian-verb|1332→1665|346/13|1778→1914|1992|+16.65 [14.45,18.92]|+17.05 (1007)|808/8|0/22/0|1959→1960 / 2000|
|sanskrit-noun|745→918|186/13|1574→1646|1957|+8.65 [7.17,10.20]|+8.22 (514)|430/7|21/723/0|1939→1939 / 2000|
|sanskrit-verb|73→369|305/9|232→739|1680|+14.80 [8.90,20.79]|+8.00 (77)|64/70|78/285/0|1969→1969 / 2000|
|spanish-noun|1893→1901|8/0|1992→1992|2000|+0.40 [0.15,0.70]|+0.40 (1863)|1664/0|0/29/0|864→864 / 867|
|spanish-verb|635→891|278/22|1410→1758|1995|+12.80 [10.81,14.89]|+13.01 (760)|690/3|0/448/0|1989→1989 / 2000|
|turkish-noun|733→749|17/1|1479→1476|1981|+0.80 [0.35,1.35]|+0.73 (833)|769/0|7/392/0|1911→1911 / 2000|
|turkish-verb|854→850|67/71|1389→1367|1987|-0.20 [-2.06,1.61]|-0.49 (262)|212/2|0/39/0|1987→1987 / 2000|

Total unseen: 23,539→26,213 of 48,000 (+2,674 net; 3,058/384), top-three 35,989→38,094; any rank 45,898. Listed 44,055→44,063 of 45,763 (8/0). Equal roster sizes do not estimate traffic or corpus frequencies. Turkish verbs remained slightly worse (−4 firsts and −22 top-three); no claim of a universal win. Greek excluding the seven overlapping spellings: 86→431 of 1,993. Top-1 score reliability is not the same objective as ranking: Greek unseen 10-bin error .0697→.0365, English .2722→.2750, Latin .2023→.1646. The win event itself changes, so a more accurate winner can still have larger squared error than a wrong choice correctly assigned a near-zero score. Do not interpret these scores as calibrated probabilities.

Bounded calls are different: `limit` caps only non-listed readings. Counting an acceptable pair **anywhere in the returned list** for limits 1 / 3 / 10, unseen development totals are 23,540→26,214 / 35,990→38,095 / 44,071→44,922. Listed totals are 44,122→44,130 / 44,139→44,153 / 44,160→44,166. Finnish verb firsts rose 591 but top-three fell 11; Turkish verb top-three fell 22. Those losses matter to callers using short lists.

### Frozen reverse replication, one run

Same columns and denominators. No changes selected on these results.

|Language and part|Joint first|Fix/break|Top 3|Any|Δ points [95%]|Owner Δ (n)|Groups/5|O/A/Ø|Listed|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|ancient-greek-verb|140→438|299/1|318→711|1387|+14.90 [11.89,18.18]|+15.02 (251)|228/15|13/663/1|1694→1698 / 2000|
|english-verb|1557→1611|59/5|1965→1966|1994|+2.70 [1.93,3.50]|+2.66 (1719)|1512/1|3/538/0|1940→1940 / 2000|
|latin-noun|871→920|52/3|1657→1707|1985|+2.45 [1.67,3.21]|+2.05 (1201)|934/4|5/884/0|1886→1886 / 2000|

At limits 1 / 3 / 10, pooled unseen replication recovery was 2,568→2,969 / 3,940→4,384 / 4,671→5,154 of 6,000. Excluding training spellings, Greek went from 127 to 425 of 1,987. There were 663 ambiguous Greek queries; the +15.02 points in the owner column apply to 251 sampled entries. All floors passed. [#141](https://github.com/gold-silver-copper/flexion/pull/141) merged as `38b2ea4e` after all four CI checks passed. This is a reverse API improvement; turning a generated spelling back into its source word and cell is a different question from producing that spelling from a bare headword. Greek first answers remain below one in four.

The additional parent-generation experiment reached only 33 correct parents and 91 descendants across seven families even with hindsight among 4,170 missing descendants while holding the receiver ending fixed. Its actual cross-root license broke 16 parents and 37 descendants and fixed none. This is a different reconstructed roster, not additive to the earlier 3,440. The remaining test couples the transformation to its ending block.

The block attempt trained on 1,6,7; licensed on 8 and examined reach on 9, all inside training. Of 55 donor actions with positive net letter gains, four improved at least three independent families and none also covered the representation cost. Strict screen unchanged on 322,998 observations. Of 5,435 hindsight recoveries (68 families) from any binding, 952 (27) survived requiring the receiver's own lemma binding; requiring a shared neighboring transformation left 949. The binding restriction accounts for most lost reach; a shared neighboring pattern barely discriminated. Stop the stem direction: no production rule cleared the predeclared headword floor. A new study would need evidence for choosing **between** different bindings, not more permissive borrowing.

### Supplied-source development trail

The first stricter whole-word implementation gained 1,060 and broke 34 citation answers on the training screen, including 794 missing→first. On development it fixed 499 and broke zero; 436 had been absent. Five-language strict counts agreed in isolation and alongside the reverse change. Those figures are **intermediate**. Reviews then found boundary transfer needed to follow the actual captured substring through edits; a source or target can repeat a substring. A supplied alternate also matters when a change normally uses only the group's first spelling. Retain matching copy groups, but use the caller's variant if no positive primary would use it. Preserve the original mass of viable source groups, not the mass of a missing alternative. Whole-word origin, canonical equivalence, conflicts, nonbreaking spaces, copy/change differences, cyclic gaps, zero and partial mass, multiple copies and prefix/suffix boundary moves have focused regression checks. Changes that apply sound laws use the law's boundary marker. No specialized vocabulary is used by the runtime.

**Final source selection:** `3297aead`, frozen 01:45 UTC. The correction's positive-mass rule reduced the training-only citation gain to 51,048→51,907 of 64,257 (+1.34 points, 893/34; 627 absent→first, 1,416 new recoveries at any rank, 10 lost). No recovery changes for bare headwords. Development first-answer and inventory counts agreed across all 25 mode/language groups between isolated and combined runs. Each was compared with `551d1238` and each other using `compare --strict`. No generalization claims for the synthetic examples.

A clean external caller linked separately to both workspace versions confirmed the original reverse examples and five new second-person perfect answers in invented Greek inputs. For example, for `τεμβάζω` supplied with `τέτομφα`, second singular now gives `τέτομφας` instead of the bare guess `τετέμβᾰκᾰς`; for `σαπτίζω` supplied with `σέσηφα`, `σέσηφας` replaces `σεσᾰ́πτῐκᾰς`. The seven invented Latin controls were unchanged. `light` supplied with `lighted` still returns `lit` in the generated English example; an earlier improvement there did not survive. Compare e.g. `ancient_greek::verb::GRAMMAR.candidates("τεμβάζω", 282, &flexion::Known { forms: &[(279, "τέτομφα")], ..Default::default() })`. The numeric cells here identify this fixture only.

### Shipped forward correction

[#142](https://github.com/gold-silver-copper/flexion/pull/142) merged as `122c48ee` after CI and replication. Combined tree matched merged main. Sol, Astra and Grok verified the final mass correction; one earlier review mistakenly equated Unicode mark categories with nonzero combining class. A Rust probe against `unicode-normalization` 0.1.25 confirmed both U+093E and U+0941 are marks. Reported syntax and words from synthetic fixtures are not tuning inputs.

`try --pos verb --quick --given --fold 2` and one fixed fold 3, each against the original `551d1238`. Original vs combined: 1,025,619 and 1,045,861 shared observations, none dropped. Modes reuse words; don't add their counts as distinct predictions. Citation supplies the fully marked lemma and dictionary principal parts; Given(k) supplies the fully marked lemma and k sampled forms. Headword instead uses the bare lemma. Supplied cells are not scored. Table includes all Greek modes and controls with first-place or recovery changes. English verbs were flat. No bare-headword changes in first, top-three or any-rank gold recovery across the five languages. The forward bundles record outcomes for the gold form, not full candidate sets. Δ entry gives each word equal weight, Δ form weights every target once with the strict comparator's family-resampled interval. Last column gives families with any fixes/breaks (can overlap), then fixes from the five most improved families. A correct answer at *any* rank measures recovery, not just nonempty response.

|Fold, verb, input|Targets|First|Fix/break|Absent→first|Top 3|Any|Δ entry pp|Δ form pp [95%]|Families · five|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|2 ancient-greek Headword|72689|49254→49254|0/0|0|57562→57562|58989→58989|+0.00|+0.00 [+0.00,+0.00]|0/0 · 0|
|2 ancient-greek Citation|71728|60150→60649|499/0|436|63211→63829|63449→64122|+1.39|+0.70 [+0.15,+1.65]|14/0 · 409|
|2 ancient-greek Given(1)|72308|57688→57689|1/0|1|60659→60660|61092→61093|+0.00|+0.00 [+0.00,+0.00]|1/0 · 1|
|2 ancient-greek Given(2)|72033|58577→58665|88/0|61|61202→61283|61492→61573|+0.10|+0.12 [+0.00,+0.37]|2/0 · 88|
|2 ancient-greek Given(3)|71758|59517→59655|138/0|72|62102→62195|62463→62556|+0.30|+0.19 [+0.00,+0.57]|4/0 · 138|
|2 sanskrit Citation|5294|4500→4500|0/0|0|4640→4669|4672→4708|+0.00|+0.00 [+0.00,+0.00]|0/0 · 0|
|2 sanskrit Given(1)|5257|4595→4595|0/0|0|4714→4717|4746→4752|+0.00|+0.00 [+0.00,+0.00]|0/0 · 0|
|2 sanskrit Given(2)|5180|4565→4567|2/0|2|4672→4695|4704→4736|+0.37|+0.04 [+0.00,+0.13]|1/0 · 2|
|2 sanskrit Given(3)|5103|4511→4516|5/0|5|4601→4625|4632→4665|+0.48|+0.10 [+0.00,+0.27]|2/0 · 5|
|2 german Given(1)|46699|44539→44542|3/0|0|45735→45735|45817→45817|+0.01|+0.01 [+0.00,+0.02]|1/0 · 3|
|2 german Given(2)|45786|43747→43754|7/0|3|44923→44927|44979→44982|+0.02|+0.02 [+0.00,+0.04]|2/0 · 7|
|2 german Given(3)|44874|42911→42921|10/0|6|44069→44076|44126→44132|+0.02|+0.02 [+0.00,+0.05]|3/0 · 10|
|3 ancient-greek Headword|71418|48108→48108|0/0|0|56678→56678|57505→57505|+0.00|+0.00 [+0.00,+0.00]|0/0 · 0|
|3 ancient-greek Citation|70435|57285→58568|1283/0|1106|62099→63475|62714→64059|+10.98|+1.82 [+0.27,+4.80]|19/0 · 1100|
|3 ancient-greek Given(1)|71025|56428→56435|7/0|7|60755→60781|61114→61144|+0.05|+0.01 [+0.00,+0.02]|3/0 · 7|
|3 ancient-greek Given(2)|70737|56790→56832|42/0|42|61089→61158|61726→61797|+0.43|+0.06 [+0.00,+0.17]|3/0 · 42|
|3 ancient-greek Given(3)|70449|56706→56750|44/0|44|61129→61194|61580→61669|+0.46|+0.06 [+0.00,+0.18]|4/0 · 44|
|3 latin Given(2)|75594|72152→72153|1/0|0|73640→73640|73708→73708|+0.00|+0.00 [+0.00,+0.00]|1/0 · 1|
|3 latin Given(3)|74965|72160→72162|2/0|0|73457→73457|73457→73457|+0.00|+0.00 [+0.00,+0.01]|2/0 · 2|
|3 sanskrit Citation|7457|6648→6648|0/0|0|6839→6856|6843→6861|+0.00|+0.00 [+0.00,+0.00]|0/0 · 0|
|3 sanskrit Given(1)|7394|6773→6786|13/0|12|6854→6867|6855→6868|+0.27|+0.18 [+0.00,+0.44]|3/0 · 13|
|3 sanskrit Given(2)|7283|6673→6694|21/0|20|6778→6816|6779→6817|+0.85|+0.29 [+0.03,+0.65]|5/0 · 21|
|3 sanskrit Given(3)|7172|6567→6596|29/0|26|6675→6721|6676→6722|+1.76|+0.40 [+0.11,+0.80]|7/0 · 27|
|3 german Given(1)|46937|44664→44665|1/0|1|46187→46188|46214→46215|+0.00|+0.00 [+0.00,+0.01]|1/0 · 1|
|3 german Given(2)|46020|43803→43804|1/0|1|45312→45313|45339→45340|+0.00|+0.00 [+0.00,+0.01]|1/0 · 1|
|3 german Given(3)|45103|42937→42939|2/0|2|44419→44421|44444→44446|+0.00|+0.00 [+0.00,+0.01]|1/0 · 2|

Greek citation accuracy 83.86→84.55% and 81.33→83.15%. Entire entries right: 41.82% unchanged and 44.44→54.17%. Calibration error .054→.053 and .067→.065; coding cost 7.005→6.546 and 6.872→5.849 bits/form. Replication fixes are concentrated: one family contributed 975/1,283. The 19 families with gains and positive family interval support the direction but **not** a guarantee of that magnitude on another corpus. This is a correctness fix for a documented input, not a promoted one-point headword learner. The earlier 34 inner breaks are a warning that changing a plausible but wrong source can lose a coincidentally correct target.

### Costs and verification

- Integrated Spot workspace: Rust 1.88 all targets, fmt, Clippy and workspace tests (450 passed, two ignored); compile cost on all 12 passed at 1,536 MB cap, peak 1,281 MB (Finnish). No new dependencies or public type changes. Net source growth including tests: 500 Rust lines across the two changes, plus 12 documentation lines. Reverse adds one `f32` support weight per paradigm per index. Development Greek generated verb source 2,027,874 bytes in both arms, 731 paradigm listings, 463 relation listings and 38,144 irregular forms. Replication 1,787,008 bytes in both, 750/414/30,285 respectively.
- Isolated external release caller, same Spot VM, three interleaved runs per arm; medians of per-query means. Limit 3 on 42 Greek, 28 English, 30 Latin distinct original/public fixtures. Index construction Greek 5.16→4.92 s, English 3.74→3.78 ms, Latin 3.36→3.33 ms. First calls 9.89→9.70 ms / 483→488 µs / 1.65→1.64 ms; cache hits (200 loops) 399→491 / 407→399 / 357→358 ns. Greek cache hits slowed in this small sample; ranking runs on cache misses, not hits. Median process peak 34,716→36,920 KiB, not an estimate of index size. Four public Greek verb queries: supplied single cell 1,152→1,122 µs, full table 5,353→5,349 µs; bare 78→77 µs and 4,225→4,249 µs. These are smoke timings, not speed claims.
- No new learned parameters, no new fitting step. Reference vs integrated Greek development training plus scoring 569→333 s, replication 308→305 s, on a shared runner with unequal concurrent load. Compare as cost accounting only. Greek reverse top-answer Brier .040→.163 and .053→.157: the event whose correctness is predicted changes when the top answer changes. The API still reports relative scores, not calibrated dictionary probabilities.

### Regeneration and external verification

`build all --relearn --lanes 3` took 48m19s, peak process RSS 14,300,940 KiB. All 670 file digests checked before and after. No generated Rust or license change. Reports changed in 11 `measured.json` files, eight language READMEs and the workspace README. Only the `citation` and `given` measurement fields changed. In the normal regenerated evaluation (not the two quick comparisons or the blinded check):

- Headword: 3,487,991 / 3,626,496 unchanged. Citation: 3,090,380→3,090,938 / 3,127,713 (+558 net). Greek verb citation 57,507→57,728 / 68,853; Latin verb citation 65,840→65,834 / 66,524 (−6, about −0.009 points). Different training partitions can expose losses not observed on the quick rosters.
- Given one, two, three forms: +55 / +128 / +213 net of 3,507,479 / 3,435,935 / 3,371,846 respectively. These are report deltas, not paired win/break counts. No tuning or release decisions on this evaluation.
- The local package archives for the English dependency closure built and ran outside the workspace, offline on stable and 1.88: `child → children`, `go + went → gone`, `went → go (past)`. No publication, registry check or tag. The Greek and Latin API probes used versioned source trees, not published crates.

### Blinded milestone and next question

At 02:41 UTC on December 13, after freezing both changes and regenerating, ran the established blinded consumer once on all 12 languages. **2,147,192 / 2,224,201 forms (96.54%) from 77,881 words**, unchanged. All twelve aggregate TSV reports matched the preceding milestone. This is a headword task; it cannot measure reverse ordering or use of supplied forms. No raw protected examples were inspected, no selections used this result, and no new headword accuracy is claimed.

The best next experiment for bare headwords is a test of **competing stem boundaries**. A shared neighboring pattern almost never narrowed the block choices. Instead require a neighboring prediction on which candidate bindings actually disagree. On independent training families, test whether that difference reliably identifies the parent and improves its descendants too. Measure reachable gains net of broken answers before designing another runtime feature.

### Reproducing the development checks

Use the pinned extracts and the normal protected family exclusion on both `551d1238` and `122c48ee`, in separate clean worktrees. Run these for each checkout, changing `arm` to `before` or `after` and pointing `out` at the same private directory. Use `compare` once both bundles exist. The public reverse command reports totals; the private paired harness also asserted roster identity, inventory and cache/limit invariants. Do not reopen replication or the blinded milestone to choose a new variant.

```sh
arm=after
out="$HOME/.cache/flexion-phase-g/recheck"
mkdir -p "$out"
cargo xtask reverse ancient-greek --pos verb --fold 2 --n 2000
cargo xtask try ancient-greek --pos verb --fold 2 --quick --given --save "$out/$arm.gz"
cargo xtask compare "$out/before.gz" "$out/after.gz" --strict
cargo +1.88.0 check --locked --workspace --all-targets
cargo xtask gate
cargo xtask gate --cost all --max-rss-mb 1536
```

The owned Spot VM was deleted at 02:58 UTC. The cloud leak audit found no remaining VMs, unattached disks or static external IPs. The run directory retains private versioned comparisons, checksums, experimental patches and the ledger; none of those raw bundles are in the repository.
