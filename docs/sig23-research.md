# System B: prediction and excluded-key research

## Run on GitHub Actions

For Flexion, use standard GitHub-hosted Linux runners only. The shell recipes below describe the individual steps inside CI, not commands for a workstation or build server. Normal PR checks run in [CI](../.github/workflows/ci.yml). Its check report and compile-cost table are downloadable from the run.

[**SIG23 stability**](../.github/workflows/sig23.yml) is the separate expensive experiment. Once on the default branch, use **Actions → SIG23 stability → Run workflow**, or `gh workflow run sig23.yml --ref main -f scope=afb`. Start with `afb` to exercise both fits and train-only replay. Use `scope=all` for the 27-condition comparison. An explicit push to `ci/sig23-smoke` runs the smoke scope before the workflow is on the default branch. Do not promote a smoke score or a partial matrix.

Each condition verifies the shared executable checksum, fetches only the 54 pinned `.trn` and `.dev` files individually from the fixed GitHub revision, checks every digest, then runs the learner offline. No benchmark directory, cache, row-level output or private report is an artifact. The experiment compares `ensemble` with `stability`, and `ensemble-reduced` with `stability-reduced`. Stability votes over the primary fit and four fits each omitting a different quarter of canonical teaching keys; ties or a winning gap retain the primary answer. The `afb` replay uses `predict-stability` without development files and with cached reference fields masked. The ordinary `predict` and ensemble modes remain unchanged.

Use `gh run view RUN_ID` for status and the run page for artifacts. `sig23-bin-*` holds the executable, toolchain identity and checksum for three days. Per-condition `sig23-metrics-*` and final `sig23-report-*` last seven days. The latter contains `report.md` and `report.json` with fixes, breaks, primary coverage, coverage including omission predictions and, for `all`, 2,000 paired whole-key draws, grouped-language sensitivity, both macro views and largest-winner removal. Bootstrap inputs are histograms of `(net, key size)` counts sorted by those two numbers rather than original key order. No keys or forms are published. A green job means the comparison ran, not that the challenger won.

## Predict forms without answer labels

The one-language `xtask` accepts a headerless two-column TSV of unseen lemmas and requested bundles. Use `--ranked` for the learned selector, omit it for B. No research feature or development file is needed. Each command fits from scratch, so batch queries in one file. For example, inside an Actions job with a prepared private `afb` training cache:

```sh
cargo xtask sig23 afb --ranked --queries questions.tsv --out predictions.tsv
```

Each output row is `lemma<TAB>bundle<TAB>prediction`, in input order, with a blank prediction for a gap. Output replaces the named file; use a fresh path. Inputs must not overlap training lemma keys. `--train PATH` accepts a different three-column training file (`lemma`, `bundle`, `form`). `--queries` requires `--out` and excludes `--dev`, `--wiktionary`, `--combine` and `--diagnose`.

For a paired comparison instead, run `cargo xtask sig23 afb --ranked --out paired.tsv` on the approved development data. This **adds** column `R` to the usual score report. B and the ordinary `sig23 all` audit are unchanged. Never use official test files. The selector learns from candidate lists already produced while training B, and only runs on parts where B admitted a directional model and there are enough training examples. It chooses among existing proposals before repair. See the [effectiveness study](../rewrite/sig23-effectiveness.md) for evaluation and limitations.

## Predict with the experimental ensemble

This opt-in research path trains a selector on five excluded-key reports, combines seven symbolic generators with B, and also proposes new forms by recombining aligned pieces. One generator predicts an intermediate form, then applies transformations learned from pairs of training forms. Two additional models learn ordered rewrites and reusable word components. They can support an existing answer but cannot add candidates or change the recombination beam. No known forms of the query lemma are required. It does not replace `--ranked`. See the [reopened study](../rewrite/sig23-91-reopened.md) for the comparison. The reports contain private data. Use a fresh directory, the same revision and toolchain throughout, and the pinned data home described below. These fits can be expensive.

```sh
set -eu
umask 077
export CARGO_NET_OFFLINE=true FLEXION_THREADS=1
run=$(mktemp -d "$HOME/.cache/flexion-ensemble.XXXXXX")
cargo research sig23 freeze "$run"
for k in 0 1 2 3 4; do
  cargo research sig23 "fold$k" afb "$run"
done
cargo research sig23 predict afb "$run" questions.tsv predictions.tsv
```

`predict` takes the same two-column questions and produces the same three-column format as `--queries`, but refuses to overwrite an output. After preparing the roster and fold reports, prediction needs only the pinned training file and those artifacts, not a development file. Each invocation refits the models. Do not mix reports from different runs.

To **evaluate** rather than predict, reuse the five folds and run one or both pairs:

```sh
cargo research sig23 dev afb "$run"
cargo research sig23 ensemble-reduced afb "$run"
cargo research sig23 full afb "$run"
cargo research sig23 ensemble afb "$run"
```

`dev` excludes the reserved training keys. `full` uses all training rows for the final B fit, including those keys **as training only**. Neither scores the reserve. Both ensemble commands learn selection only from nonreserved folds. `CODE.ensemble.json` and `CODE.ensemble-reduced.json` contain the ordered answers, number correct and `covered`, the count with a correct proposal before part admission. Coverage uses labels only after inference and is not accuracy.

## Observe B on excluded lemma keys

This is a benchmark diagnostic, **not** `cargo research census` (which studies dictionary grammars). It requires the pinned 27 pairs of `.trn` and `.dev` files in the benchmark cache, `sha256sum`, Python 3.8+ and a populated Cargo cache. Only those filenames are accepted. Use the isolated Actions data home containing only the filenames listed in `rewrite/baseline-sig23-inputs.sha256`. Do not copy an entire shared cache.

Inside the Actions checkout, using a prepared private data home:

```sh
set -eu
umask 077
export CARGO_NET_OFFLINE=true FLEXION_THREADS=1
run=$(mktemp -d "$HOME/.cache/sig23-research.XXXXXX")
cargo research sig23 freeze "$run"
cargo research sig23 fold0 afb "$run"
python3 tools/observability/sig23.py "$run" fold0 --code afb
```

`freeze` verifies all inputs and writes one private `roster.json`. It groups spellings and all parts by the base spelling key, reserves the first tenth of distinct keys rounded up under a deterministic hash ordering and assigns the remainder cyclically to five folds. `fold0` through `fold4` each fit all of B on the four other folds. `dev` fits on the five nonreserved folds and scores the ordinary development roster. Neither path scores the reserve. Each scoring command rechecks pins and the condition's ordered manifest, then refuses to overwrite an existing report. Use one executable throughout. If running an already-built binary under a separate data home, substitute `HOME="$data_home" "$CARGO_TARGET_DIR/release/xtask" research` for `cargo research` in the commands above.

## Diagnose absent targets

After `freeze`, run a separate reduced-training development fit:

```sh
cargo research sig23 paths afb "$run"
python3 tools/observability/sig23.py "$run" paths --code afb
```

`paths` adds a **label-only** `maximum` field after prediction, for errors absent from the observed alternatives and not lost in repair. Never use it for learning or selection. The two entries score the best legal derivation of the oriented encoded reference within each direction's normal step limit, including End. The bound is 65,536 prefix states per direction; `capped` discards incomplete results. `no_path` excludes only that scalar sequence, not every spelling normalizing to it. Null means no comparison was attempted. This is distinct from the ordinary shortest-script `forced` control.

`pruning` is also **label-only**. For each scored direction, the diagnostic replays the normal beam and follows the parent and operation of one maximizing script. `step` is its first lost transition (one-based; null if retained), and `length` includes End. Completed paths can still lose a place while other prefixes continue, so `step` can exceed `length`. No label affects beam scores or retention. Neither this trace nor the maximum belongs in selector training.

The summary compares each maximum with the best returned score in that direction. A win proves a better path failed to surface, not that it would win an unrestricted search, survive voting or fix the final answer. `winning_rows` counts each question once even when both directions win. For strict directional wins the report counts losses through the midpoint, later through End, and after End. See the [structural study](../rewrite/sig23-structural-generalization-results.md).

## Run the controlled comparisons

A full campaign is expensive and requires approval for long jobs. Use a **fresh** directory for a full run (not the single-fold example above). First freeze and run ordinary `cargo xtask sig23 all` separately in the actual Git checkout on pinned inputs; `--dirty` explicitly records uncommitted changes. Keep that audit separate from reduced training. The following serial recipe illustrates dependencies. Independent fits can be distributed; keep the same source and verify input manifests across machines.

```sh
set -eu
umask 077
export CARGO_NET_OFFLINE=true FLEXION_THREADS=1
run=$(mktemp -d "$HOME/.cache/sig23-research.XXXXXX")
cargo research sig23 freeze "$run"
codes=$(python3 -c 'import json,sys; print(*sorted(json.load(open(sys.argv[1]))))' "$run/roster.json")
for code in $codes; do
  for phase in dev fold0 fold1 fold2 fold3 fold4; do
    cargo research sig23 "$phase" "$code" "$run"
  done
done
python3 tools/observability/sig23_compare.py "$run"
```

For nested training, generate all ten double exclusions. For outer fold `i`, train a selector only on rows from other folds `j`, generated without either `i` or `j`. A single `pairIJ` fit supplies both directions. Filter to the **other** fold's rows for each direction. `pairIJ` is for generating training evidence, never additional independent validation. Keep all label-only fields (`gold`, `loss`, `copy_spans`) out of features.

```sh
for code in $codes; do
  for pair in 01 02 03 04 12 13 14 23 24 34; do
    cargo research sig23 "pair$pair" "$code" "$run"
  done
done
```

The rejected selector and training interventions are not available as live predictors. Their saved private reports can still be compared: `python3 tools/observability/sig23_compare.py "$run" winners union skip neutral economical siblings expert`. The [campaign log](../rewrite/sig23-symbolic-inflection-results.md) records the experimental designs and reproduction archive.

Once reports exist for **all** conditions, summarize discovery or reduced-training development separately:

```sh
python3 tools/observability/sig23.py "$run" discovery
python3 tools/observability/sig23.py "$run" dev
```

Keep all JSON, logs and per-row decisions private. Each observed singleton query must match the ordinary batch answer. `incumbent` is pre-transducer, `pre_repair` is the result of voting, `answer` is deployed B. The grammar list includes only a reached flat table, not hypothetical alternatives or intermediate stems. Directional list order is rank. `eligible` describes the fitted mode's eligibility, not a promise that a transducer passed training gates. `updates` counts training events across nested fits, not unique questions.

`union` counts correct answers plus errors available before repair; `union_fixed_repair` instead counts correct answers plus errors recoverable by sending an existing proposal through the unchanged repair stage. They are hindsight ceilings, not policy accuracies. `reachable` requires an actual legal replay in a fitted direction, not merely a plausible edit. `impossible` is restricted to provable negatives for canonical unambiguous ASCII spellings in both directions. Missing models, possible alternative Unicode representations and exhausted search budgets remain unknown. `copy_spans` is the number of copied characters and runs of changes under a diagnostic alignment to the reference, never a selection feature. The strata use 2 for two or more runs.

The rank and forced-score controls are frozen, **ungated** comparisons; neither changes the deployed winner. An absent beam entry has no rank contribution. Forced scores replay one shortest legal script per direction, not necessarily the best scoring one. Unavailable scores are not probabilities or zero evidence. For the exact contrast and decision rules see the [campaign protocol](../rewrite/sig23-symbolic-inflection-results.md).
