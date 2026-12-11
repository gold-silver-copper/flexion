# SIGMORPHON 2023 test set: what will be run and reported

Written before any `.tst` file has been fetched to any machine we use. Nothing below is changed after
the run; the results are appended as a separate section.

## What is run

- **Code:** one frozen commit of `main`, named in the results section, with a clean tree. It includes
  the fold-local recipe choice for the analogy gate and the stem gate's edge probe.
- **Data:** the 27 `.trn` files we already train on (their SHA-256 are in
  `rewrite/baseline-sig23-inputs.sha256`) and the 27 `.tst` files of
  `github.com/sigmorphon/2023InflectionST`, `part1/data`, fetched once, on the cloud machine that
  runs them, and hashed.
- **Command, once per language:** `cargo xtask sig23 <code> --dev <code>.tst --out <code>.tsv`.
  For the ten languages that have a hand-written spelling configuration, also once with `--generic`.
- **Once.** No language is run a second time. A run that crashes is reported as crashed and its
  language scores zero in the headline; it is not repaired and rerun.

## What is reported

- **Headline:** system B with the spelling configurations, exact match after Unicode NFC
  normalisation of both sides (what the official evaluation script does), per language and as the
  macro average over the 27 files.
- **Beside it:** B without the configurations (`--generic`); our own suffix rules (not the shared
  task's baseline); and the published test-set numbers from the shared task's overview paper
  (Table 3): non-neural baseline 69.6, neural baseline 81.6, best system (IL4) 84.3 macro, and each
  per language.
- **The comparison made:** our macro average against 84.3 and against 81.6, with the number of
  languages where we are above the best published system, and a paired sign test over the 27
  languages against IL4's and the neural baseline's per-language scores.
- **Caveats stated with the result:** ours is a symbolic system trained on the same `.trn` files only;
  the Hebrew conditions map `heb` (vocalised) and `heb_unvoc` to the paper's `hebvoc` and `heb` as
  their data shows, checked by which file has vowel points; the development set was used freely
  during development (85.12% there before the fold-local fix).

## What is not done afterwards

- No change to the SIGMORPHON harness is ever justified by, tuned on, or evaluated against `.tst`.
- The per-row outputs are kept on disk but not inspected for error analysis.
- If the result is below the published systems, it is reported the same way and in the same place.
