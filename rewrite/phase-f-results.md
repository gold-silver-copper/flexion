# Phase F — evidence and decisions

## Campaign ledger

- Start 2026-12-12 18:59:33 UTC. Hard deadline 2026-12-14 20:59:33 UTC. Reserve final verification from 16:59:33 UTC on the 14th at latest. Caps (elapsed hours, not targets): 20 stems, 6 calibration, 10 reverse, 10 performance/release, 4 final checks. Overlapping work counts once against the wall clock.
- Frozen code: `ac1676fb0d454c51270f6147097c9bed07799132` (local and remote `main`, #135). No open PR or running Flexion job at start; initial cloud leak audit clean. Existing parked experiments and owner summary excluded. No change to the spent official SIGMORPHON evaluation or to blind pins.
- 19:00–19:03 UTC: three independent read-only audits, source and literature review. Worktrees separated by task. No model change selected. Diagnostic harnesses are not product changes.

- 19:03–19:13 UTC: parallel preparation of isolated stem and calibration replay harnesses, a development-only timing command, reverse benchmark, original training fixture and archive-backed external consumer. Read-only review of development tools started. No build, fit, benchmark or launch claimed at this checkpoint.

- 19:30–19:34 UTC: following owner confirmation, started one `c3-standard-22` Spot VM (22 vCPUs, Intel Xeon Platinum 8481C as reported by `lscpu`), us-west1-a, three-hour automatic deletion limit, private training inputs, separate Cargo target trees. Rust stable 1.100.1 and 1.88.0. First stable training example succeeded. The declared minimum compiler exposed E0658 in `laws.rs::kept`: an `if let` match guard was not yet stable. Replaced it with a single clone and an equivalent let-chain in the body. The original example then ran on both toolchains. An independent lifetime problem in the scratch-only replay was corrected separately.

## Decisions fixed before measurements

- Use only family fold 2 for design. Exclude 0 and 3 entirely from development fits. For the uncalibrated stem audit use `--quick --given`, matching the last headword experiment. Candidate promotion requires at least +1 pp strict headword, positive equal-entry change on 2 and frozen 3, no material loss of coverage, no unexplained loss over 0.2 pp in another principal category, and no reliance on isolated large tables. The 72,689-form reference requires at least 727 net fixes. These folds were used before; replication is not a fresh blind test.
- For calibration fit once on family tenths 1 and 5–9; reserve 4 for fitting confidence. Score on 2, then only if qualified on 3. Compare no adjustment, current sharpness/trust, and one further estimate of trust using the actual winners after sorting. Primary: lower Greek verb calibration error with non-increasing Brier score, no reduction in coverage and no drop over 0.2 pp in top-1, repeated on confirmation. Show status and band counts, including empty predictions. Do not count a reduced sample as a better forecast.
- Reverse benchmark: measure before considering a change. Test unseen families and training listings separately. One normalized lemma key plus the requested cell must be present in the same reading for joint recovery. For a distinct written surface accept any genuine dictionary pair, including syncretism. Keep entry-specific scoring separate. No reverse accuracy optimization without a separate frozen criterion. Never use the existing `xtask bench` on the reference: it asks tenth 0.

## Read-only stem audit

Take the public example `λύω` and the present indicative active third plural (`languages/ancient-greek/README.md`). This illustrates the code path, not a held-out trace. The extractor records dictionary spellings, ordered cell alternatives, feature values and links. `Corpus::split` partitions by family before `learn_part` obtains marks and relatives. `learn.rs::learn_with_harmony` sets aside compounds and prefix bases, then `analyze` and `paradigms` align recurring pieces. `rehome` can assign members of small classes to larger ones, leaving residuals for lexical storage. `stems.rs::slots` needs recurrent splits across roots, not just one irregular word. `derive` trades explicit patterns for cheaper same-slot derivations. `stems::tables`, `listed_stems` and `listing` then price stem and form exceptions. The printer emits the resulting patterns, choices, tables, relations and exceptions; only the printed runtime is available downstream.

At prediction, `choice.rs::read_with_cues` scores readings and `Paradigm::stems` binds the input through `pattern.rs`. `Grammar::unsharpened_cased` caps readings at four. `build_uncached` first tries a supplied stem, then the resolved paradigm pattern. Only an empty direct result calls a relation. A changing relation processes the first source form of a group and retains at most four resulting groups. Sound laws, accent assignment, prefix composition, merging, sharpening, status trust and sorting can still change what a caller sees. The end-to-end printer test checks agreement with the learned grammar, not with an unseen dictionary answer.

The key asymmetry: `relations.rs::learn` evaluates transformations on *attested* source–target pairs from up to 3,000 complete-first rows, alternating paired rows between fit and check. This is not a family-disjoint evaluation of **generated** sources. The greedy rooted tree is also not a global optimality proof. A well-predicted target given the true source may still be unreachable when the source must first be guessed. Conversely, slots can compress listed stems without helping a new root. `measure::kind`'s common-prefix test and `Grammar::built_as`'s first, accentless group cannot identify either cause alone.

### Prior art and hypotheses

- Finkel & Stump (2009), Latin principal parts, Table 7: several sets can distinguish the same classes. A supplied cell is not a free predictor at inference. Bonami & Beniamine (2016), *Joint predictiveness in inflectional paradigms*, equations 11 and 16: condition on applicable alternations, not a global count of endings. Qumín 4.0 `src/qumin/predictability/distribution.py::one_pred_metrics` discards defective pairs and groups by applicable patterns; record support and missing sources separately.
- Cotterell et al. (2019), *On the Complexity and Typology of Inflectional Morphological Systems*, pp. 332–333: distinguish conditional predictability from a globally rooted solution. Compare attested-source ceilings against attainable generated sources before changing an edge.
- Ahlberg et al. (2015), paradigm classification: the highest-scoring class must still admit the input. `marfors/paradigmextract` at `9a280179`, `src/pextract.py::learnparadigms`, intersects word graphs, explores competing longest-common-subsequence factorizations and prices variables and infixes. Test compatibility and pruning separately. No external implementation is vendored.
- Earlier A1 and A3 already tested accent filtering and joint spelling/class scoring. A6 motivated A7/A10 construction changes; A8/A9 added learned base and mark cues. The last single-law oracle recovered at most 132 first answers; per-entry prefix switching at most 670. Do not repeat either. Test propagation, pruning and representation loss against the possibility of missing lexical evidence.

## Stem experiment decision (19:42 UTC, before candidate implementation)

The strict replay matched all 360,516 scope-specific observations. Greek Headword: 49,254 first, 9,735 lower, 13,700 absent, 275 entries/239 families. A forced binding paradigm selected with hindsight for an entire entry, retaining the incumbent when better, could add 2,846 firsts on 42 entries in 40 families. The largest five gains were 390, 283, 196, 150 and 120. Four-to-sixteen readings recovered 1,576 absent alternatives but only gained four firsts net (12 fixes in one family; 8 breaks). Replacing a generated source with an attested one recovered 9,253 absent forms; in 9,209 of those the true source itself was absent at baseline. This is an information diagnostic, not a predictor.

One headword-only pilot qualifies: test whether training assignments can distinguish eligible stem classes better before the four-reading cut. Fit a linear class scorer over word-internal two/three-letter sequences, anchored edges and length on the existing training assignments only. No other forms, gender or full spelling at inference. Use one equal geometric blend with existing reading probabilities, no change to listed readings, candidate inventory or downstream transformations. Freeze the learner, weights and selection rule before fold 2; no grid or post-hoc subgroup switches. Report added model cost separately; no printer integration unless the pilot clears the keep bar. A forced oracle is not evidence that the score can recover its gains.

### What the paired replays actually changed

A diagnostic arm changed one construction choice on the **same fitted grammar**. No changes to spellings, scoring or the target roster. Columns: strict absences recovered at any rank, number of families with those recoveries, incremental recoveries in the displayed order, and first-answer fixes/breaks. A form can be rescued by several arms, so do not add the first column. The order diagnoses reachability; it is not a unique causal attribution.

| Replay | Recovered | Families | First rescue | Fix / break |
|---|---:|---:|---:|---:|
| Changing relations see all retained sibling spellings | 0 | 0 | 0 | 0 / 6 |
| Keep 16 rather than four relation derivations | 169 | 4 | 169 | 0 / 0 |
| Both changes | 169 | 4 | 0 | 0 / 6 |
| Restore pre-pruning relation choices | 128 | 2 | 0 | 0 / 0 |
| Restore pre-derivation direct patterns | 0 | 0 | 0 | 15 / 0 |
| Realize 16 rather than four paradigm readings | 1,576 | 26 | 1,576 | 12 / 8 |
| Best individually forced binding per cell (oracle) | 2,148 | 32 | 572 | 3,476 / 6 |
| Attested source at the changing edge (oracle) | 9,253 | 116 | 7,828 | 8,993 / 524 |
| Different attested form in same slot, stem repair alone | 8,911 | 90 | 2,386 | 11,029 / 41 |
| Same slot clue via normal `Known.forms` | 9,892 | 100 | 247 | 13,792 / 147 |

The source arm had 71,858 eligible targets, all others 72,689. The internal source probe replaces the source group and weight; a clue's availability does not imply its edge was used. The slot clue was the first available different, non-lemma cell in slot order, never the target. Supplied evidence is not a new headword predictor. The 922 cells (67 families) not rescued by any probe are not proven unpredictable. Of all baseline absences, 243 already had the right letters without the right accent; none was hidden exclusively as an exact `also` alternative.

Direct patterns improved nine entries and hurt none, +0.021 pp [0.005, 0.045], equal-entry +0.030. Extra readings improved one and hurt one, +0.006 [−0.033, 0.050], equal-entry +0.008. Attested source: 108/41 entries better/worse, +11.786 [8.530, 15.676], equal-entry +13.804. Normal slot clue: 118/3, +18.772 [14.899, 22.947], equal-entry +18.332. Intervals resample whole families 2,000 times. Forced replay is not a model; it sees the correct answer. Collectively the seven headword replays (including forced) newly reached only 2,317 of 13,700 absences. Of the 9,253 source rescues, only 31 had an already first-ranked correct source, seven had it lower, and six lacked a baseline rank. The central bottleneck is upstream of mapping an available source to the target.

### Calibration

`eval::fit_sharpness` adjusts a grid of powers using the first answer, then discounts by status. The runtime merges forms, sharpens probabilities, applies the discounts and sorts. Replay checked each returned probability, score and cell against `eval::outcomes`. I refit the **absolute** status discount on winners after actual sorting, undoing their first discount before estimating the new one. No held-out answers were used for fitting. `--strict` paired all cells with no gaps, losses, fixes or winner flips in the three sets. The calibration split is not the seven-tenth quick stem baseline.

| Part | Correct / scored, all arms | Existing ECE / Brier | No adjustment ECE / Brier | Refit ECE / Brier |
|---|---:|---:|---:|---:|
| Greek verb | 48,845 / 72,689 | .08860 / .20300 | .06444 / .19993 | .08860 / .20300 |
| Latin noun | 13,145 / 18,624 | .03979 / .17945 | .05226 / .18170 | .03979 / .17945 |
| Latin verb | 56,078 / 74,122 | .06912 / .16119 | .05352 / .15480 | .06912 / .16119 |

ECE is the count-weighted absolute confidence error in ten width-0.1 bins. See [status and band counts](phase-f-calibration.tsv). Every fitted power was 0.75. Greek regular answers kept 0.9323 of their probability and Latin unsettled verbs 0.8986; other discounts were 1. The refit changed **zero** probabilities on 165,435 cells. No-adjustment improved both verb sets but worsened both metrics on Latin nouns. The proposed winner correction therefore stops at development and there is no evidence for removing calibration globally. No confirmation fold used for a rejected change.

## Distribution preflight

On 2026-12-12 the crates.io API and sparse index showed existing, non-yanked `latin 0.1.0` and `polish 0.1.0` releases from unrelated repositories (`TyOverby/latin` and `AlKass/polish`). Those exact package coordinates cannot be published again. `sound-law 0.1.0` was already indexed under a different repository of the same GitHub owner, with no dependencies listed. Do not assume it is this workspace's implementation. `english` was indexed at 0.4.0, not the local 0.5.0. The API returned 404 for `flexion`, `flexion-macros` and `sound-law-macros`; that does not establish name availability. Distinguish a working local package from a resolvable registry release. Freeze the naming/version decision with the owner before publishing. No packages, tags or account changes are authorized.
