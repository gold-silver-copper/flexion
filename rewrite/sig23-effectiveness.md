# Flexion effectiveness study

**Full-training development: 85.359% → 86.670% (+1.3111 percentage points).** The opt-in [ranked predictor](../docs/sig23-research.md#predict-forms-without-answer-labels) fixed 458 and broke 104 answers. It cleared the substantial-improvement milestone, 89 answers short of 87%. B remains the default. No official test or reserve scoring.

## Decision protocol — 2026-12-14 UTC, before fitting

The objective is a runnable improvement to exact symbolic inflection, not another diagnostic ceiling. Start from the [structural](sig23-structural-generalization-results.md) and [profile](sig23-multilingual-transfer-results.md) studies. Keep the incumbent and public APIs available. No production promotion, official test access, hidden data, external training, language overrides or new spend. Only the original pinned training/development files. No caller information beyond lemma and requested features. Use the original canonical-key split, keep the reserve closed during discovery and use the matched NFC metric including gaps. These are internal experiments, not independent test results.

**Scale.** Keep 87% full development as the main objective (+443 net over 23,047/27,000). A substantial intermediate milestone is ≥0.5 macro points (+135 on 27,000), positive paired 95% key lower bound, positive without the largest winner and a runnable opt-in model. Report smaller improvements as such. Do not move these thresholds after seeing results. Track the prior strict −3-row condition guardrail separately, as well as the 2× training / 1.25× inference budgets. No reserve comparison without meeting the previously agreed requirements and locking one candidate.

**Development strategy.** Use the archived 135 single and 270 double exclusions for model development. Treat these outcomes as open. Within an outer fold, train a selector on examples from other folds generated without either fold; do not use reserve rows even indirectly. Start with directional candidates plus the incumbent. Compare rank and confidence alone, local edits, ordered changes and combinations. Learn the relative usefulness of evidence, not a hard override. If these choices cannot recover enough, investigate generation separately. Use small controlled rounds, not endless threshold search. Prefer a simple implementation with good lower-tail behavior. After two failures of a mechanism reassess its premise. Record the deployment path and its costs separately from offline exploration. Do not treat the archived pipeline as cheap online training.

**Checks.** Freeze a challenger before comparing on complete reduced-fit development. Report paired fixes/breaks, condition macro differences over 27 and 25 excluding Hebrew variants, paired key intervals (2,000 draws within condition), grouped-Hebrew language sensitivity and removal of the best condition. Verify the actual Rust fit and prediction workflow, deterministic ties and worker consistency, no held-label effects and no changes to the ordinary baseline. Keep raw evidence and run metadata private. Use only box2 for fitting (up to 16 simultaneous single-thread condition jobs, two hours per condition per wave) and desk for speed claims. Start with at most three archived design rounds before reassessing where the missing answers are.

## Discovery log

**Round 1.** Fit a listwise symbolic selector separately per part. Its candidates are the two beam lists and the pre-transducer incumbent, with the original vote first on ties. Train on informative lists, maximizing the score of correct options relative to all options. The first prototype used online updates per candidate and five passes, averaging epoch endpoints. Compare direction-specific rank, top-score gaps and vote indicators, then add local edit evidence, links across separated edits, and atom-specific edits plus longer contexts. No learned pooling. All comparisons include unchanged fallback predictions, including parts without a directional transducer. At zero margin the nested gains on 243,039 rows were +18, +505, +817 and +1,012 net (respectively +0.0076, +0.2082, +0.3369, +0.4171 macro points). Largest winner of the last arm: `klr` +263; worst `mkd` −31; +0.3207 points without the best. These are exploration data, not a deployment or confirmation claim. Evaluated fixed margins 0, 0.25, 0.5, 1 on each model.

**Round 2.** Accumulate the true row gradient before adaptive scaling to avoid order effects for shared features. Compare training support for output n-grams and edits, plus interactions between edit context and requested grammatical atoms. Support counts for each example exclude its held fold(s). At a 0.5 margin the joint edit and spelling support model gained +0.8892 points; including additional hashed identities gave +0.9021.

**Round 3.** Add literal and copy-collapsed alignment histories, bundle-conditioned spelling and grammatical role evidence. Use cumulative thresholds for minimum, average and unseen support, so a pattern seen four times also supplies evidence for lower thresholds. At 0.5, joint support with isolated bins gained +0.9517, cumulative bins +1.0415 (3,658 fixes, 1,129 breaks; +0.8226 without the largest winner). Dropping sparse edit identities from the latter gave +0.9499. At 0.25 cumulative gained +1.0423 but had more changed decisions. Prefer 0.5. All three rounds used the same 4 margins (4, 6, 8 feature sets), not independent trials.

## Integration lock — 2026-12-14 UTC before any new development score

Use the third-round cumulative selector with all sparse edit features except the extra round-two interactions. Fixed margin 0.5 over B's vote, 5 epoch-end averages, rates 0.14 / 0.018 / 0.036 for rank / support / identity features. No changes to the B gate, beam width or carrier repair. To avoid the cost of extra fits, reuse proposals made inside B's existing five-way transducer cross-validation; retain only the encoding and policy B admits. Compute support on that fold's training complement across parts. Train separately per accepted part, with ≥100 informative lists. Score before repair, in codec space. These differ from the archival design (outer configurations and post-repair labels); measure the integrated result rather than inferring it.

Run the real one-condition `--ranked` command on all 27 reduced training inputs and verify unchanged B predictions against the earlier run. Full training is a separate locked development measurement, never a source of tuning or reserve scoring. Use `afb` on desk for a bounded paired cost check. No performance extrapolation from a single condition.

## Engineering checks

The [CLI](../docs/sig23-research.md#predict-forms-without-answer-labels) also accepts two-column, unlabeled input. On `afb` the two-worker `--queries` run reproduced all 1,000 ranked answers from the single-worker paired evaluation, in order. The output normalizes text to NFC: 237 input spellings differed bytewise and all matched after normalization. The paired run and query run used the same frozen ranking code; query parsing was added after evaluation started. Neither the query path nor ranker inference takes a reference form.

Workspace tests, 125 research-enabled xtask tests, four Python tests, formatting, Clippy, locked Rust 1.88 workspace and research checks, and offline consumer equivalence with and without research passed on box2. The clean serial debug builds of all twelve generated language crates peaked at 1,299,728 KiB child RSS (Python `resource`, below 1,536 MiB). This is a compiler check, not ranker memory or hosted CI.

## Locked results

The paired CLI ran on all 54 condition/fit combinations. Each question had one baseline and one ranked decision, with gaps counted wrong. All reduced B decisions matched the archived development reports. All full B decisions, row numbers, bundles, references and suffix-control outputs matched the original full audit. The reference and both compared columns were NFC. The model was frozen before scoring; later changes added the unlabeled CLI and tests, not model changes.

| Training | B | Ranked | Fix / break | Δ27 [paired keys] | Language interval | Δ25 [paired keys] | Δ27 without `nav` |
|---|---:|---:|---:|---|---|---|---:|
| Reduced | 22,935 | 23,269 | 473 / 139 | +1.2370 [0.9542, 1.5341] | [0.5231, 2.0607] | +1.0360 [0.7608, 1.3130] | +1.0231 |
| Full | 23,047 | 23,401 | 458 / 104 | +1.3111 [1.0610, 1.5654] | [0.5423, 2.1786] | +1.1280 [0.8861, 1.3770] | +1.0577 |

These are descriptive 95% percentile intervals, not independent confirmation: the development questions have been used before. Language draws group the Hebrew variants; Δ25 excludes both. The full fit used all pinned training rows, including the reserved keys as training only. The reserve was never an evaluation set. No change to the ordinary learner, language crates or published benchmark claims is implied.

**What changed?** The final model chose a different answer on 931 full-fit questions: 458 fixes, 104 breaks and 369 wrong-to-wrong switches. That removes 8.96% of B's errors. Verbs accounted for +306 net, nouns +32 and adjectives +16. Questions with multiple changed spans contributed 341 fixes and 60 breaks. The span grouping uses the answer only after prediction. The strongest gains were in `nav`, `klr` and `heb`, which also illustrates why a comparison without the largest winner matters. Fourteen conditions improved and thirteen tied on each roster; the sets of winners differ. A tie does not mean every answer in an improved condition was safe.

| Code | Reduced net | Full B | Full ranked | Fix | Break | Net | Changed |
|---|---:|---:|---:|---:|---:|---:|---:|
| afb | 18 | 784 | 812 | 42 | 14 | 28 | 94 |
| amh | 16 | 894 | 899 | 13 | 8 | 5 | 27 |
| arz | 12 | 843 | 873 | 35 | 5 | 30 | 49 |
| bel | 1 | 742 | 745 | 11 | 8 | 3 | 31 |
| dan | 0 | 878 | 878 | 0 | 0 | 0 | 0 |
| deu | 0 | 848 | 848 | 0 | 0 | 0 | 0 |
| eng | 0 | 974 | 974 | 0 | 0 | 0 | 0 |
| fin | 12 | 891 | 911 | 20 | 0 | 20 | 28 |
| fra | 0 | 907 | 907 | 0 | 0 | 0 | 0 |
| grc | 0 | 657 | 657 | 0 | 0 | 0 | 0 |
| heb | 45 | 837 | 885 | 56 | 8 | 48 | 97 |
| heb_unvoc | 30 | 898 | 922 | 24 | 0 | 24 | 28 |
| hun | 0 | 883 | 883 | 0 | 0 | 0 | 0 |
| hye | 0 | 923 | 923 | 0 | 0 | 0 | 0 |
| ita | 0 | 956 | 956 | 0 | 0 | 0 | 0 |
| jap | 0 | 960 | 960 | 0 | 0 | 0 | 0 |
| kat | 12 | 796 | 796 | 0 | 0 | 0 | 0 |
| klr | 65 | 897 | 964 | 69 | 2 | 67 | 73 |
| mkd | 1 | 943 | 946 | 6 | 3 | 3 | 11 |
| nav | 68 | 459 | 538 | 99 | 20 | 79 | 278 |
| rus | 0 | 903 | 904 | 2 | 1 | 1 | 9 |
| san | 18 | 743 | 758 | 30 | 15 | 15 | 96 |
| sme | 35 | 658 | 685 | 43 | 16 | 27 | 93 |
| spa | 1 | 942 | 946 | 8 | 4 | 4 | 17 |
| sqi | 0 | 908 | 908 | 0 | 0 | 0 | 0 |
| swa | 0 | 969 | 969 | 0 | 0 | 0 | 0 |
| tur | 0 | 954 | 954 | 0 | 0 | 0 | 0 |

## Cost and reproduction

The selector reuses B's five excluded proposal sets; it does not train another transducer. Fitting adds count tables and listwise training. Inference aligns and scores up to two six-entry beams plus the incumbent. Each installed selector stores 524,288 single-precision weights (2 MiB) and shares one condition-level support table. Full fits with an installed selector had 328,952–634,182 support entries. These are component counts, not total RSS. **Unverified cost gates:** desk was continuously occupied by another workload at the checks, so there is no quiet paired speed comparison. Do not use concurrent box2 timings as evidence for the 2×/1.25× limits or promote this by default.

Use `cargo xtask sig23 CODE --ranked --out PATH` on pinned data, one condition at a time, with a fresh private output path. For the reduced roster pass `--train PATH` pointing to the original training rows whose frozen fold is not null, preserving order. The paired output keeps B in its original column and appends R. For actual prediction pass `--queries` instead of scoring a development file. Private `~/.cache/sig23-rank-6d2d/ledger.md` records the source snapshots, commands and verification. The 54 paired reports and the independent unlabeled replay matched the remote checksums. The 87% objective and prior +1.5 point target remain open; no tuning on these outcomes.
