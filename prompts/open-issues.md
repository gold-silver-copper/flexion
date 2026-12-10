# flexion: every open gap, bug and oddity after PR #115, with a fix for each

You are working in `~/code/linguistics/flexion` (own repository, `main` at or after `02e9e67`).
This prompt lists every known open point, what is known about it, the fix proposed, and the check
that says it is fixed. Work through it in the order of the last section.

## Frame

- Result (in the world): every number flexion publishes means what its label says and can be
  reproduced from a recorded commit and recorded data; the runtime never returns probabilities above
  one, duplicate forms or nonsense candidates; the tools refuse confusing input; and each known
  weakness of the grammars either improves on a tenth nobody tuned on or is written down as a limit.
- Done when: each item below is FIXED (with its check passing), REJECTED (with the evidence), or
  WAITING ON THE OWNER (section "Owner decisions"); the READMEs are regenerated; CI is green.
- Kind: mostly complicated (known defect, known fix); section F is complex (spike first, stop rules).
- Out of scope: new languages; a neural model; rewriting the learner.

## Rules for this run

1. **This machine only edits code.** No `cargo build`, `cargo test`, `xtask` or sweep runs here.
   All compute goes to one GCP Spot VM made with `~/.rig/skills/my-stack/scripts/gcp-box.sh`
   (`c3-standard-22` or larger, `--max-duration` set, deleted at the end, `audit-leaks` clean). Do
   not use Colab. `cargo fmt` locally is fine.
2. Reference numbers for the VM: Finnish build 26–37 min and 18.5 GB; Turkish 10–22 min; all 27
   SIGMORPHON languages about 10 min at 7 in parallel; a twelve-crate rebuild about 45 min.
   Launch remote jobs with `setsid nohup … < /dev/null &` and poll with short SSH calls: a
   background job that holds the session open hangs the call.
3. **Reproduce before fixing.** Items marked *(reported)* came from a read-only reviewer and were
   never confirmed. First write the failing test or run the stated check. If it does not
   reproduce, record that and close the item as REJECTED.
4. Every fix gets a test that fails without it (run the mutation on the VM). No snapshot or
   golden-file tests. Non-test code must not panic.
5. A change that is meant to preserve behaviour must leave all twelve regenerated crates and all 27
   `sig23` traces byte-identical to a reference built on the VM from the commit before it. A change
   that is meant to move numbers says which, by how much it is expected to, and is followed by one
   `cargo xtask build all` whose crates and root README are committed.
6. Nothing is ever tuned on tenth 0 of the dictionary data or on SIGMORPHON `.tst`.
7. One PR per group in the last section. Each PR: three read-only review seats from different
   model families, fixed bar (a defect reachable in ordinary use; a behaviour-preserving change that
   can change behaviour; a test that passes with its rule broken), at most two rounds plus one
   sign-off, then merge. No AI attribution in commits or PRs.
8. Report in plain language: what was verified, what was not, numbers with a baseline.

---

## A. Claims that are not established

**A1. The SOTA claim.** `.dev` is 85.14% (22,988 / 27,000); the best published system is 84.3% on
`.tst`; `.tst` has never been run. On a fresh tenth of `.trn` lemmas the lead over the suffix
baseline is 1.17 points smaller than on `.dev` (standard error 1.20).
- Fix: after A2–A5 and E8 are merged, freeze one commit, fetch the 27 `.tst` files once on the VM,
  run `cargo xtask sig23 <code> --dev <code>.tst --out …` once per language, and record the
  manifest of A3. Report the macro score beside the published `.tst` numbers. No change is ever
  made in response to it. **Needs the owner's go-ahead** (it uses up the held-out set).
- Check: one manifest file, one commit, no later commit touching `xtask/src/sig23*` cites it.

**A2. One row differs between ARM and x86** (22,988 vs 22,989).
- Fix: run `sig23 --out` for all 27 languages on both architectures, diff the answer columns to
  find the row, trace it to the comparison that flips (expect a floating-point tie: a library
  `ln`/`log2`/`powf`, or a sum whose order depends on threads), and make that decision exact:
  compare integers or rationals, or break ties by a total order on the candidates.
- Check: answer columns byte-identical on both architectures for all 27 languages.

**A3. Nothing records which commit a quoted score came from** (PR #113's table was not from its
merged code).
- Fix: add `cargo xtask sig23 all [--out-dir D]` that runs every code and writes `manifest.tsv`:
  commit SHA, whether the tree was dirty, the file hashes of each `.trn` and scored file, and per
  language rows, A right, B right. The command refuses a dirty tree unless `--dirty` is given, and
  marks the manifest. PR bodies quote the manifest, not hand-typed tables.
- Check: a unit test that the manifest's total equals the sum of the per-language lines; a dirty
  tree is refused.

**A4. Ten of the 27 languages use our hand-written spelling configs** *(reported)*.
- Fix: add `--generic` to `sig23` (ignore `config(code)`), run the ten both ways, and publish both
  macro scores. The headline is the generic one unless the README says "with spelling knowledge
  for ten languages".
- Check: the manifest has both columns; the delta is stated in the README.

**A5. The in-harness baseline "A" is weaker than the official one** *(reported)*: suffix
orientation only, and no answer on unseen bundles (350 rows, 342 Swahili).
- Fix: learn the orientation as the reference `nonneural.py` does and return the lemma on an unseen
  bundle; then run the reference script itself on the VM on the same rows and require agreement.
  If exact agreement is not worth the lines, rename A to "suffix rules (ours)" everywhere and never
  quote "improvement over the baseline".
- Check: per-row agreement with the reference script on `.dev`, or the rename.

## B. README numbers: what they do not mean

**B1. Words are held out by spelling, not by word family.** Form-of pages (most held-out Latin
adjectives: 93.96% against 77.42% for own entries) *(reported)*; about 3% of held-out English nouns
have a spelling variant in training *(reported)*; identical tables under different spellings on both
sides *(reported)*.
- Fix: at extraction, record each form-of and alt-of page's target key. Build families with a
  union-find over those links, over other editions' copies of the same entry, and over entries of
  one part of speech with identical tables of four or more filled cells. A word's tenth is the hash
  of its family's smallest key. Every split (`build`, `try`, marks, teachers, `left_out`) uses it.
- This moves every number. Publish old and new side by side once. **Owner decision.**
- Check: a test that no family spans two tenths on a fixture with each kind of link; the count of
  families that used to straddle the split, per language, in the PR.

**B2. The vowel-length model may see held-out words through form-of pages** (Latin, Greek,
Russian). Never measured.
- Fix: first measure: build the evaluation marks without the kept owners of test form-of pages and
  without form-of pages whose owner is held out, and run `try latin` and `try ancient-greek` on
  tenth 2. With B1 done this is the default behaviour; without B1, apply the two filters in
  `flexion_train::marks`.
- Check: the before/after headline and "lemma spelling" columns for Latin adjectives and verbs.

**B3. Capitals are never scored, and Russian stress marks are dropped before comparing**
*(Russian: reported)*.
- Fix: keep the dictionary's original spelling of each form in the extract (a second field beside
  the lowercased one). Add a second score, *as written*: the answer, recased as the grammar writes
  it, equal to the original after NFC. Report it beside top-1 in the crate tables. Do not change
  top-1.
- Check: German nouns score the same as written as on top-1 (the grammar capitalises them);
  `iPhone`-like words show up as misses until C4.

**B4. Latin is 0.2–0.3 points lenient against exact matching; the cause is assumed, not known.**
- Fix: in the B3 score, count misses by which reading fold made top-1 accept them (`j`/`i`, a
  dropped character, NFC order) and print the census in `try --diagnose`.
- Check: the census explains the whole gap; the README sentence names the real cause.

**B5. The floor is not the 2017 baseline script** *(reported)*: four edge-rule differences, ties
broken by bytes, and it sees only one part of speech while the grammar's vowel-length model sees
all.
- Fix: dump the train and test pairs of two cells (Latin noun, German noun) on the VM, run the
  reference `baseline.py`, and change `baseline.rs` until every answer agrees: cut edges at gaps not
  at the first identical letter, the original's suffix range, the form's stem for prefix rules, and
  its tie order by character length. Keep the README's wording about the data difference.
- Check: 100% per-form agreement on both dumps (a VM check, not a CI test), plus two small unit
  fixtures for the edge rule and the tie.

**B6. The test tenth is not pristine** *(reported)*: looked at up to PR #15, and a default `try`
trains with tenth 0 included.
- Fix: a non-final `try`, `sweep`, `audit` and `inspect` drop every tenth-0 word before building
  teachers, marks or entries. Say in the README which PRs looked at tenth 0.
- Check: a test that changing only tenth-0 forms changes no non-final prediction.

**B7. `try --final` and `build` score different grammars** (nine tenths against eight).
- Fix: one `Split { test, dev }` type in `flexion-train` that gives the training, fitting, dev and
  test predicates (teachers and marks included); `build` and `try` both use it; `try --final`
  trains on the same eight tenths as `build`.
- Check: on French, `try --final` top-1 per part equals the crate README's.

**B8. Extraction shapes the denominator** *(reported)*: English drops headwords with spaces,
punctuation or non-ASCII letters; a 2% rule drops flagged entries; 11,024 German noun forms map to
no cell.
- Fix: extraction already counts these; write the counts into each crate README as a "left out of
  the dictionary" table (reason, entries, forms), and score the English multi-word nouns that have
  an explicit plural as a separate row with the trained grammar.
- Check: the counts in the README equal the extraction log's.

**B9. Labels** *(reported)*: "k forms given" silently drops words with too few forms; "log loss" is
capped at the listing cost; the homograph ceiling counts only homographs among held-out words.
- Fix: print the word count for each k; rename the column "coding cost (bits per form, at most the
  form's listing)"; rename the ceiling "ceiling among held-out words" and say so in the legend.
- Check: the generated legend and headers; no number changes.

**B10. Calibration** *(reported)*: trust is fitted on the old winner but applied before sorting.
- Fix: reproduce with a two-candidate fixture (0.51 regular, 0.49 listed, regular trust 0.8). Then
  have `fit_sharpness` score each grid point with the ranking the runtime will use (trust applied,
  then the winner picked).
- Check: the fixture; calibration error on tenth 2 does not get worse on any of the twelve
  languages.

**B11. Root README prose outside the generated tables quotes old numbers** ("where the grammar is
weak", "What it costs", last measured at PR #14).
- Fix: delete every number from that prose that the generated tables already hold and refer to the
  table; generate the cost table from the CI compile-cost job's summary plus one `xtask bench` run,
  or delete its timing columns.
- Check: no percentage outside the generated block that is not also in it (a grep in the test).

## C. Runtime bugs and odd answers

**C1. Probabilities can still exceed one** when a spelling alternative combines with a prefix or
compound reading (17/13 for `relog`, 7/6 for `log-goes` in the `split` test fixture) *(reported)*.
- Fix: decide the spelling once; apply its weight once to every structural reading of that
  spelling, and inflect a compound's parts with spelling restoration off.
- Check: the fixture totals are 1 within 1e-5; all twelve crates' reproduced counts unchanged.

**C2. The same form can appear twice after a compound head is upper-cased** *(reported)*
(`HAUPTSTRASSE` from `straße` and `strasse`).
- Fix: collect the recased candidates with `add` at that return point.
- Check: the fixture returns one candidate at 1.0.

**C3. Nonsense low-probability candidates**: German `Haus` offers `Häen` (1%); `ab-lachen`
inflects `ab` as a verb (`abe-lache`).
- Fix: (a) a paradigm whose pattern cannot bind the word's stem for a cell gives no form for that
  cell rather than a mangled one: find where `leuchtkraft` builds `Häen` and return none;
  (b) a compound read part by part needs its first part to be readable as a word of the part of
  speech (a listed word or a rule with evidence); otherwise the part is kept as written.
- Check: `Haus` dative plural has no `Häen`; `ab-lachen` first singular is `lache ab`-like or
  `ab-lache`, never `abe-lache`; top-1 on tenth 2 does not drop for German.

**C4. English `iPhone` pluralises to `iphones`** *(reported)*.
- Fix: recasing copies the typed word's capitals position by position over the letters the form
  shares with it, not only "first letter" or "all letters".
- Check: `noun("iPhone", Plural) == "iPhones"`, `noun("McDonald", Plural) == "McDonalds"`, German
  nouns unchanged.

**C5. The stem check validates only the first of several alternative forms.** Checking any
alternative changed no score on Latin or French.
- Fix: find a real word where it matters (`stem_of("~āris|~āre", "amāre", "amō", None)`). If one
  exists in a dictionary, validate the alternative that bound. If none does, state in the doc
  comment that the first alternative is the contract.
- Check: the fixture, or the doc comment and a REJECTED note.

**C6. `.gender(…)` documentation** *(reported)* says only matching declensions are read; a
mismatching one survives at weight 0.05.
- Fix: correct the printed documentation to say "a declension of another gender keeps a twentieth
  of its weight".
- Check: the regenerated crates' docs.

**C7. The two macro crates decode string literals differently** *(reported)* (raw strings, hex
escapes, an escaped newline).
- Fix: both accept exactly what the printer writes (plain strings with `\\`, `\"`, `\n`, `\u{…}`)
  and give a compile error naming the literal for anything else. No new dependency.
- Check: compile-fail cases for a raw string and a hex escape in both crates; all twelve crates
  build.

## D. Reproducibility

**D1. The extraction cache does not record what it was made from** *(staleness: reported)*.
- Fix: the extract starts with a header: the dump's size and SHA-256, a hash of the extraction
  sources and of the language config (hooks, tag policies, cells). `load` refuses a header that does
  not match and says to run `extract`. The same header goes into the build cache key.
- Check: changing a hook makes `build` refuse the old extract.

**D2. This machine has no `v2` extract for Spanish, Italian or Finnish, and 1.4 GB of pre-`v2`
caches remain.**
- Fix: extract the three on the VM and copy the files back (network only); delete the pre-`v2`
  files after D1 lands.
- Check: `ls ~/.cache/flexion/grammar` shows twelve headed extracts and nothing else.

**D3. `xtask` writes into the checkout it was compiled from, whatever directory it runs in.**
- Fix: find the workspace at run time (walk up from the current directory to the `Cargo.toml` with
  `[workspace]`), and refuse to run when that differs from the compiled-in path unless
  `--workspace <dir>` is given.
- Check: running a copied binary from another checkout writes there or refuses; never the first.

**D4. Editors sidecar** *(reported)*: unreadable is treated as missing, and a stale one of the same
length attaches to the wrong entries.
- Fix: three cases (missing, unreadable, read); only "not found" counts as missing; the sidecar
  carries the D1 header of the extract it belongs to.
- Check: an unreadable sidecar is an error; a sidecar of another extract is refused.

## E. Tooling and code

**E1. `try --final --fold 2` is accepted and scores tenth 2.**
- Fix: `--final` with `--fold` other than 0 is an error in `validate_for`.
- Check: the flags test.

**E2. A single-language `build` leaves the root README stale.**
- Fix: workers are started with a hidden `--worker` switch and skip the root README; every other
  `build` writes it.
- Check: the lanes test; `build french` then the consistency test passes.

**E3. Three fixes have no regression test**: merged sound laws reported only when they compile,
"reproduced" counting homographs, `try --train-share` sampling teachers.
- Fix: one test each (for the laws: make `compile` injectable in `merged_program` or build two laws
  whose merge is rejected by the compiler).
- Check: each fails with its fix reverted.

**E4. About 91 `unwrap`/`expect` calls in `xtask` non-test code** *(reported)*.
- Fix: replace with `?` and messages; then deny `clippy::unwrap_used`, `expect_used` and
  `indexing_slicing` for non-test code in the workspace lints.
- Check: clippy with the new lints.

**E5. `try_tenth` is a 714-line function mixing computing and printing.**
- Fix: spike only: a pure `tried(...) -> Tried` (plain data) and one printer. Keep it only if
  non-test lines do not grow and `try` output is byte-identical on French, Latin and Turkish.
  A panel already rejected one shared `measure()` for `build` and `try`; do not reopen that.
- Check: line count and output diff, or a REJECTED note with the numbers.

**E6. `try` and `build` split words separately.** Same fix as B7; close together.

**E7. A hostile 100,000-character row can request about 40 GB** *(reported)*.
- Fix: `read_rows` refuses a lemma or form over 256 characters, naming the line; the alignment
  checks its matrix size before allocating.
- Check: the malformed-row test gains the case.

**E8. Two SIGMORPHON gates choose their recipe from the full training data and replay it on folds**
*(reported)* (analogy, and the stem gate's aligned-edge probe).
- Fix: choose the recipe inside each outer fold from that fold's fit rows, as the transducer gate
  already does. Report every promotion that changes and the `.dev` delta per language.
- Check: changing only one fold's held rows changes no choice made for that fold.

**E9. Cost**: Finnish 26–37 min and 18.5 GB; Turkish 10–22 min; CI tests about 12 min.
- Fix: profile both builds on the VM (the stage trace already prints time and memory per stage).
  Targets, fixed now: Finnish under 15 min and under 8 GB, Turkish under 6 min, with byte-identical
  crates. Expect the wins in the every-word pass (process words in chunks, not all at once) and in
  the harmony law search. Stop after two spikes without a 20% gain.
- Check: interleaved before/after timings on the same VM; crates identical.

**E10. The `build` wrapper for `box2` is not on `PATH`.**
- Fix: **owner**: install `build`, `cargo-slot` and `run-capped.sh`, or change the global
  instructions to name the GCP VM as the default. Nothing to do in this repository.

## F. Where the grammars are weak

Each is a spike with a stop rule. Judge on tenth 2 (`try`), confirm once on a tenth no decision
looked at, never on tenth 0; for SIGMORPHON judge on training folds and the fresh holdout, never on
`.dev` totals alone. Before any work, measure the ceiling: what share of the errors could any
method fix from the input given.

**F1. Vowel length from the headword** (Latin nouns 72%, proper nouns 61%, verbs 75%).
- Fix: first measure how many held-out lemmas have length that training spelling cannot decide
  (two training words alike but for a mark). Then try, in order: rules on derivational suffixes
  shared across parts of speech; the root of a word's own compound parts; position-in-word rules.
  Stop when a spike gains under 0.5 points on Latin nouns.

**F2. Ancient Greek verbs (68%) and proper nouns (62%).**
- Fix: error census by class first (stem 19% and ending 14% of verb errors). Try tense-stem
  prediction from the present stem's last consonant class; for proper nouns, learn from the nouns
  (`learns_from`) as Turkish adjectives do from nouns.

**F3. Closed classes: a new pronoun or numeral often scores under 50%.**
- Fix: let pronouns learn from adjectives where the config's cells match (`learns_from`), measured
  per language. If nothing gains, keep reporting them as "reproduced" first and say a new closed-
  class word is not a use case.

**F4. Rows below the floor** (Russian proper nouns −2.9, German nouns −1.0, English verbs −0.6:
old figures; read the current ones from the generated tables first).
- Fix: per row, list the words the floor gets and the grammar misses. If they share a cause (an
  unsettled paradigm choice where the commonest suffix change would win), add the suffix rule's
  answer as a candidate with its own evidence. Stop when the row is within its interval of the
  floor.

**F5. SIGMORPHON low end** (Navajo 46%, Northern Sami 65%, Ancient Greek 66%, Sanskrit 74%,
Belarusian 75%).
- Fix: Navajo: prefix-side edges and templates in the flat learner; Northern Sami: consonant
  gradation as a stem-internal law, as Finnish has; Belarusian: stress-conditioned vowel spelling
  (akanne) as a law keyed on stress position. One language per spike, each gated on training folds
  as the existing gates are. Stop a language after two spikes without a fold-gated gain.

## Also noted (small)

- `ROOT_TRUST = 0.97` in `crates/flexion/src/grammar.rs` cites "244 of 250 held-out Latin and Greek
  lemmas" without saying which tenth. Fix: recompute it on tenth 2 in the build and print it as
  data, or state the tenth.
- `left_out` switches from one-word folds to tenths by the number of entries, which now counts
  homographs. Fix: count distinct keys.

---

## Owner decisions (ask once, at the start; work on everything else meanwhile)

1. A1: run `.tst` once, after which the held-out set is used up. Default if no reply: do not run.
2. B1: hold out by word family, which moves every README number. Default: implement behind the
   split type, publish both, do not switch the headline.
3. E10: where builds run by default.

## Order (one PR each; file-disjoint where possible)

1. **Tool refusals and tests**: E1, E2, E3, E7, D3, B9, C6, C2, the two "also noted".
2. **Reproducibility**: D1, D4, D2, A3.
3. **Runtime**: C1, C3, C4, C5, C7 (one twelve-crate rebuild at the end).
4. **One split**: B7/E6, B6, then B2's measurement, then B1 behind the split (owner).
5. **Scores beside top-1**: B3, B4, B8, B10, B11, B5.
6. **SIGMORPHON honesty**: A2, A4, A5, E8, then A1 (owner).
7. **Panic-free xtask and the `try` spike**: E4, E5.
8. **Cost**: E9.
9. **Grammar spikes**: F1–F5, one at a time.

Finish with: what was fixed, rejected or left waiting, item by item; before and after numbers for
every table that moved; what was not verified; the VM deleted and `audit-leaks` clean.

---

## Status after the first run (main at 8e27e62; PRs #116 and #117)

FIXED and merged:
- #116: C1, C2, C3(b), C4, C7, D3, E1, E2, E3, E7, B9, C6, the `left_out` note, the `ROOT_TRUST` note.
- #117: D1, D4 (the sidecar deleted: a plain extract already carries the editors' analyses), D2, A3, A4, A5 (as a rename).
  Also: the Spanish crate rebuilt with its edition dump (the #115 rebuild had left it out), and a missing edition dump is
  now an error in `extract`.

REJECTED with evidence:
- C5: no dictionary word needs the stem check to try another alternative; the contract is documented.

WRITTEN BUT HELD BACK:
- E8, on branch `open-e8` (commit 99171a9): `.dev` 22,989 → 22,984 (Hungarian −5); one debug test goes from 8 to 34
  minutes. Share the inner fold caches with the transducer gate's per-fold pre-transducer pipeline first.

OPEN, with what the run learned:
- C3(a) `Häen`: the German noun law `us+en → +en` (learned on *Virus → Viren*) deletes a stem piece of `Haus`. Two runtime
  fixes each broke 300+ correct Polish and Greek forms. Fix it where the law is learned: count a law's damage on words of
  multi-piece paradigms it would rewrite. A kept patch of the runtime attempt: `~/.cache/flexion-open-keep/c3a-paradigm.diff`.
- A2: the difference is in Macedonian verbs, in learning the flat grammar on densified rows
  (`flexion_learn::learn::learn_with_harmony`): decisions that compare sums of `ln`/`log2`/`powf` results. Needs an aarch64
  machine beside the x86_64 one to find the tie; see `~/.cache/flexion-open-keep/reports/sig.md`.
- A4's numbers for the README: with spelling configs 22,989 (85.14%), without 22,971 (85.08%); French +19 without its
  config, Ancient Greek −36. The README has no SIGMORPHON section yet.
- The runtime fixes of #116 moved `.dev` for Macedonian 939 → 938 (x86_64); `main` now scores 22,988 there.
- CI's test job grew from about 12 to about 19 minutes with #116; not investigated.
- NOT STARTED: A1 (owner), B1–B8, B10, B11, E4, E5, E6, E9, E10 (owner), F1–F5.
