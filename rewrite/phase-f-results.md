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

## Reverse analysis: fixed decision before a ranking pilot (19:46 UTC)

The first measurement revealed only 14/250 unseen Greek verb surfaces have a correct lemma and cell first, but 169/250 have one somewhere. `analysis.rs::analyze_uncached` multiplies forward confidence by a fixed listed/unlisted weight and averages over verified cells. Confidence within an invented lemma is not the probability of that lemma. Test **one** ranking correction in a scratch replay: for an unlisted key only, multiply by `ln(1 + max(1, paradigm.words)) / ln(1 + largest class count)`. Keep true listings, candidate inventory and forward behavior fixed. Use the same sorted, unbounded readings per surface and recalculate the order before any limit. Primary: at least +3 pp unseen Greek verb joint top-1 on both folds, positive own-entry change, no unseen top-1 or top-3 loss over 1 pp on Latin nouns or English verbs, no listed joint top-1 loss over 0.4 pp anywhere, and no any-rank coverage loss. Require paired identities and report uncertainty; no threshold search. If it misses, retain only the benchmark. No reverse-model selection on fold 3.

### Reverse benchmark at the reference fit

`cargo xtask reverse <language> --pos <part> --fold 2 --n 250` uses the main dictionary, deduplicating sampled first forms by exact surface text. The training-only index never sees the scored lexemes. Surface gold allows any attested lemma-key and cell pair, including homographs and syncretic readings; the separate owner score requires that entry's own lemma and cell. Means cover the owners of sampled surfaces, not every word in the dictionary. Only one of the 750 unseen surfaces (Greek) also occurred in training. See [the benchmark definitions](../docs/reverse.md).

| Sample of 250 | Ambiguous | Lemma first / top 3 / any | Joint first / top 3 / any | Joint first, sampled owner mean |
|---|---:|---:|---:|---:|
| Latin noun, listed | 123 | 243 / 245 / 245 | 243 / 245 / 245 | 94.4% |
| Latin noun, unseen | 116 | 111 / 204 / 244 | 111 / 204 / 244 | 43.5% |
| Ancient Greek verb, listed | 83 | 219 / 219 / 219 | 219 / 219 / 219 | 86.6% |
| Ancient Greek verb, unseen | 81 | 14 / 40 / 172 | 14 / 39 / 169 | 6.2% |
| English verb, listed | 69 | 242 / 244 / 244 | 242 / 244 / 244 | 94.3% |
| English verb, unseen | 61 | 198 / 243 / 248 | 198 / 243 / 248 | 78.7% |

There were zero empty responses and zero repeat discrepancies in 1,500 queries. Returning something is not the same as recovering the intended word. Joint recovery at limits 1 / 3 / 10 was 111 / 204 / 239 (Latin unseen), 14 / 39 / 104 (Greek unseen) and 198 / 243 / 248 (English unseen). A limit counts unlisted readings only; for listed Latin words the limit of one returned 2.01 readings per surface on average.

## Performance

Release profile, one VM, six learner threads, sequential language runs. The diagnostic index payload estimate sums the empty-cache index structure and owned buffer capacities (including strings, nested patterns and compiled endings); it excludes borrowed data, allocator overhead and subsequent cache growth. It was measured in a separate instrumented copy. The RSS of a training process is **not** retained index memory. Index build times are medians of three builds; latency pairs are median / p95 microseconds over 250 unseen surfaces. The second call is an immediate repeat, not a claim of a guaranteed cache hit.

| Part | Fresh payload, bytes | Build ms | Cold µs | Repeat µs |
|---|---:|---:|---:|---:|
| Latin noun | 774,730 | 3.4 | 1,407.9 / 3,058.6 | 3.9 / 5.5 |
| Ancient Greek verb | 15,803,975 | 4,879.3 | 6,679.5 / 13,048.9 | 6.3 / 12.9 |
| English verb | 1,084,641 | 1.8 | 292.8 / 380.4 | 1.8 / 3.4 |

`cargo xtask bench <language> --pos <part>` now times only quick-fit training words and development entries. Five round means, median [range], µs per held-out call. Up to 30 entries, first 40 cells for single-cell queries, every cell for tables. Peak resident KiB and elapsed seconds cover the entire command including training; these are single runs, not claims of a speedup.

| Part | Best | Candidates | Table | Peak KiB | s |
|---|---:|---:|---:|---:|---:|
| English verb | 22.68 [22.61–22.88] | 22.69 [22.60–22.75] | 47.16 [46.63–52.10] | 1,224,152 | 15.85 |
| Latin noun | 54.55 [54.37–54.96] | 54.43 [54.34–54.57] | 198.89 [197.79–200.73] | 1,145,392 | 39.78 |
| Ancient Greek verb | 412.04 [411.79–412.63] | 412.11 [411.84–412.61] | 51,061 [51,015–51,299] | 788,340 | 197.78 |
| Finnish noun | 36.80 [36.76–36.82] | 36.78 [36.76–36.85] | 1,537 [1,535–1,560] | 9,507,804 | 241.49 |

`Grammar::best` currently calls `candidates`, so near-equal timings are expected. Reuse the reverse index rather than repeatedly constructing it; use a table call rather than hundreds of independent Greek calls. No runtime optimization is justified by an unpaired timing alone.

## Distribution preflight

On 2026-12-12 the crates.io API and sparse index showed existing, non-yanked `latin 0.1.0` and `polish 0.1.0` releases from unrelated repositories (`TyOverby/latin` and `AlKass/polish`). Those exact package coordinates cannot be published again. `sound-law 0.1.0` was already indexed under a different repository of the same GitHub owner, with no dependencies listed. Do not assume it is this workspace's implementation. `english` was indexed at 0.4.0, not the local 0.5.0. The API returned 404 for `flexion`, `flexion-macros` and `sound-law-macros`; that does not establish name availability. Distinguish a working local package from a resolvable registry release. Freeze the naming/version decision with the owner before publishing. No packages or tags were published and no account settings were changed.

`cargo +1.88.0 check --locked --workspace --all-targets` exposed three distinct problems: the new-language-feature match guard, an over-generalized borrow for nested training caches (`E0521`), and temporary lifetimes in tests (`E0716`). The fix names the real cache lifetimes, keeps macro-built data alive through the assertions and uses the same predicates for the edge law. The minimum check and stable Clippy then passed. No benchmark choices or model semantics were changed.

The original runtime and macro archives lacked both code license texts. After linking the workspace notices, all ten files in the five-package English slice matched their originals with `tar -xO` and `cmp` on Linux. Use a symlink-enabled checkout. From isolated projects with the five dependencies resolved **only** to extracted local `.crate` archives, both stable and Rust 1.88.0 produced `child → children`, `go` plus `went → gone` and `went → go` in the past cell. The independent six-table example gave the withheld `nepaf → nepaful` on both compilers. Package assembly warned about yanked locked serde, serde_core and serde_derive 1.0.229; resolve and retest before publishing.

Separate individual `cargo publish --dry-run --locked` checks distinguished local assembly from real registry dependencies. `flexion-macros` verified. Local `sound-law` compiled but its 0.1.0 coordinate already exists. `sound-law-macros` **failed** against registry `sound-law 0.1.0`, which lacks `Map::keyed`, `Rule::or_before`, `Rule::iterative` and `Program::to_rust`. `flexion` could not resolve `flexion-macros`; `english` could not resolve `flexion`. Do not publish this graph as-is. First choose a new engine version and require it in the workspace, resolve the conflicting language names, then verify dependency order and consumer resolution again. See [the independent training and packaging guide](../docs/training.md).

An additional clean caller exercised irregular English `children`, uppercase `CATS`, `blackbirds`, German `Häusern`/`häusern`, `Hochhäusern`, and accented Greek forms. Nonalphabetic inputs including an isolated combining mark returned no readings, repeated results agreed, and all 34 cell checks among the first three readings reconstructed their lookup keys. Key equality is weaker than exact spelling or accent equality: `λόγων` and `λογῶν` put the target key and cell at ranks 2 and 16 respectively. The runtime's separate accent tests and seven analysis tests passed.
