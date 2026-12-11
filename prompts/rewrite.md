# flexion: the rearchitecture, as five separable cuts

This replaces the first draft ("one calculus, one objective, tiers, data plus interpreter"). A
five-seat panel audited that draft against the code (`prompts/rewrite-audit.md`) and found that it
was five different projects written as one, and that several of its unifications were false. This
version keeps what survived.

You are working in `~/code/linguistics/flexion`. Known open defects and their status are in
`prompts/open-issues.md`; do not redo those here.

## Frame

- Result (in the world): flexion is smaller and harder to misuse, every published number can be
  re-derived from one run record, a word's candidates cannot sum above one by construction, a law
  cannot damage words nobody counted, and the shipped crates build in a fraction of the time — with no
  loss of accuracy on a sealed set nobody tuned on.
- Done when: each cut below is KEPT (its spike passed its numbers and the cut is merged), or KILLED
  (the spike failed and was deleted, with the numbers recorded). Killing a cut is a valid outcome.
- Kind: complex. Nothing here is built for real before a throwaway spike on its ugliest slice passes.
- Out of scope: a neural model; new languages; the items of `prompts/open-issues.md`.

## What the first draft got wrong (do not reintroduce)

- **One rewrite language for every mechanism.** The mechanisms run in different directions: paradigms
  are parsed backwards from the lemma to stem pieces, sound laws only run forwards, choice rules are a
  longest-suffix lookup, Greek accent is a per-cell placement plus a syllable-counting law. Sound laws
  already are one engine and one notation. The accidental complexity is how readings' probabilities
  are combined by hand, not how rules are written.
- **One global objective fixes `Haus` → `Häen`.** That candidate has probability 0.0064; removing it
  saves about 0.009 bits while the law saves listing about 74 words, so any description-length score
  keeps the law. The fix is structural.
- **A global search.** Finnish already takes half an hour and 18 GB; every move needs a local cost
  delta.
- **Deleting `read` and `fold`.** People type words without marks; mapping many spellings to one key
  is the boundary parse. Accent and vowel length already are separate layers, and Greek accent depends
  on the realised syllables, so independent per-tier predictors are wrong.
- **Data plus an interpreter as a new architecture.** The crates already are data over a generic
  runtime of about 6,600 lines. The win is storage and build time. "The crate is the grammar" stays.
- **SIGMORPHON as just another dataset.** It already calls the shared learner; its extra machinery
  handles sparse rows and unseen feature combinations.
- **In-sample description length replacing held-out validation.** That is a change of criterion, not
  a cleanup.

## What is essential and stays

Lexical allomorphy, productive alternations, context-sensitive prosody, multi-word forms, competing
analyses, input typed without marks, validation on sparse data. What is accidental and is the target:
probabilities combined by hand, sentinel characters inside pattern strings, 84 tuned constants
outside the bit costs, splits made in several places, numbers copied by hand, ad-hoc caches.

## Principles to judge every cut by

Fewer non-test lines by being more functional: pure functions, transitions as data, one table per
fact, small composable functions. Invalid states cannot be built, and the checks that guarded them
are deleted. Parse once at the boundary into precise types. Total functions and exhaustive matches.
One source of truth. Effects as data, carried out at one edge. The plainest form Rust offers: no
framework, no abstraction for its own sake, no macro hiding logic. A measurement on this project
outranks any of these.

## Rules

1. This machine only edits code. All builds, tests, rebuilds and sweeps run on a GCP Spot VM made
   with `~/.rig/skills/my-stack/scripts/gcp-box.sh` (auto-deleted, leak audit clean at the end). No
   Colab.
2. Step 0 below comes first and is never reopened. Nothing is tuned on tenth 0 or SIGMORPHON `.tst`.
3. Each cut: a design panel of three model families attacks the hypothesis read-only; then a
   throwaway spike on the named slice; the spike's numbers, fixed below, decide keep or kill; a spike
   is deleted whatever the outcome and the real change is written at about half its size.
4. A kept cut is merged through read-only review (three seats, fixed bar, two rounds) and a VM gate:
   fmt, clippy, docs, full tests, all twelve crates rebuilt, all 27 SIGMORPHON traces.
5. No compatibility shims: delete the old structure in the same change. No snapshot tests. Non-test
   code cannot panic. No new dependency without saying what it replaces.
6. Report plainly: verified, not verified, numbers with a baseline. No AI attribution in commits.

---

## Step 0. Freeze the evidence

Before any cut: pin the dumps, editions, extracts, split, scorer and toolchain; record one run of
`main` (every table, every SIGMORPHON count, build time and memory per crate, non-test line count).
Write a capability ledger: full tables against top-1, supplied forms and features, irregular and
homographic readings, alternatives, phrases, unseen cells, evidence, public inspection (`GRAMMAR`,
typed cells, `.given`, candidate lists). Seal two sets nobody opens until a cut's final check: a
family-disjoint accuracy set, and a set of public-API consumer tasks written from the README alone.

Changing split, scorer and engine together makes any delta unreadable, so cut 1 lands alone and its
before/after is published once.

## Cut 1. Families, a typed split, one outcomes record

- Hypothesis: word families are first-class; one `Corpus` is split once into `Train`, `Dev` and
  `Sealed` views; the learner crate can only name `Train`; a build writes one outcomes record and
  every published table is a query over it.
- What disappears: splits recomputed in `build`, `try`, marks, teachers and the small-class path;
  hand-kept `Measured` fields; the possibility of a held-out word reaching marks or calibration.
- Spike: Latin, all parts of speech (the cross-part vowel-length model, the most form-of pages,
  principal parts, the small-class path). Extraction records each form-of and alt-of target; a
  union-find builds families; `build` writes the record; Latin's tables are re-derived by query.
- Keep if: every published Latin number is reproduced by a query; no family spans two views on a
  fixture with each kind of link; non-test lines in the replaced slice fall; the type boundary makes
  the leak tests of PR-era fixes unnecessary (name which are deleted).
- Kill if: the learner needs held-out views for a legitimate reason that cannot be expressed as a
  separate scorer.
- Note: this moves every headline. Publish old and new side by side once.

## Cut 2. One weighting type for how readings combine

- Hypothesis: a small distribution type (`pure`, `bind`, `merge`, `top(k)`, under 300 lines) carried
  through four stages — read, analyze, realize, write — replaces the hand-multiplied and hand-added
  probabilities in `grammar.rs`, the three separate cut-offs, and the sharpening and trust applied
  afterwards. A candidate list cannot sum above one by construction.
- Trap: the top answer of a merged sum is not the best single derivation. The existing shortcut for
  top-1 must be proved once inside the type, not dropped.
- Spike: runtime composition only, on German nouns and verbs (compound heads, part-by-part readings,
  separable and inseparable prefixes, ß/ss, capitals) and Latin nouns (the spelling beam). Learner,
  printer and data untouched. A second control branch changes storage only.
- Keep if: on the development tenth every German and Latin row is within ±0.1 point and no other
  crate's row drops beyond its standard error; a property check over every dictionary lemma and cell
  finds 0 lists summing above 1 + 1e-6 (report today's count); zero lost correct cells on the frozen
  grammars for Greek verbs, Finnish nouns and Turkish verbs; at least 15% fewer handwritten non-test
  lines in the replaced slice, with no per-mechanism callback added.
- Kill if: any of those fail, or the type needs an opcode per former mechanism.

## Cut 3. Law scope and one cost currency

- Hypothesis: a sound law applies only to the stem shapes or paradigms it was learned on, and its
  damage is counted on every word it would rewrite; and every keep-or-drop decision in the learner is
  priced in bits, the 84 tuned constants becoming priors, each move scored by a local delta.
- Spike: German noun boundary-law selection, with the current predictor as the engine and every
  other stage frozen. Three selectors compared: today's; the same candidates priced by a full
  dictionary code; that plus proposals that narrow a law's context or paradigm class. A literal-list
  decoder checks the price.
- Keep if: the decoder reconstructs 100% of observed training cells; `Häen` is gone, `Häusern` stays
  first, `Virus → Viren` is kept with no word-specific patch; no fewer correct German noun answers on
  the sealed family split; at most 2× learning time and 1.5× memory; the incremental scorer agrees
  with full rescoring on every decision. Then zero losses on the Polish deletion and Greek
  contraction forms a runtime fix broke, and no drop per Finnish noun, Turkish harmony and Greek verb
  slice.
- Kill if: bits fall but `Häen` survives (then record that description length does not fix this
  class), or two operator families fail the accuracy or cost gates.
- Not in this cut: replacing the SIGMORPHON cross-validated gates. That needs its own paired ablation.

## Cut 4. Storage of the shipped crates, and a grammar book

- Hypothesis: a language crate keeps its typed entry points and its inspectable grammar but stores
  one validated, versioned grammar artifact instead of hundreds of thousands of lines of macro
  tables; the readable grammar is a generated book (rules, evidence, examples, the measured numbers
  and provenance) rendered from the same artifact.
- Spike: Ancient Greek (the largest crate: paradigms, stem slots, relations, laws, prefixes, accent,
  marks, 818 KB of irregular verb forms). First benchmark compact static arrays against embedded
  indexed data; only add a decoder if arrays lose.
- Keep if: 0 differences in every candidate (form, alternatives, probability, status, paradigm,
  evidence, stem) and analysis across all Greek lemmas, typed as headword and in full; clean build at
  least 5× faster and the compiler's peak memory at least 3× lower; table lookups within ±10%; no
  start-up parsing cost; new code under 1,200 non-test lines with a net deletion once the macro
  emitters go; the sealed consumer tasks still pass unchanged.
- Kill if: lookups slow by more than 15%, the crate stops being self-contained, or the owner decides
  readable Rust source inside `src/` is non-negotiable.

## Cut 5. Reproducible decisions

- Hypothesis: no platform-dependent floating-point result ever picks a winner. Counts and ratios are
  compared exactly where possible; where a logarithm is needed it is one specified deterministic
  implementation at fixed precision; every reduction has a canonical order and a stable tie key.
  Probabilities become floats only at the consumer edge.
- Spike: find the first diverging comparison in the Macedonian verb fit on ARM and x86 side by side
  (the learner's flat-grammar fit on densified rows), then fix only that class.
- Keep if: answer columns and promotion traces are byte-identical across both architectures, cold
  and warm, one and many workers, for all 27 SIGMORPHON languages and all twelve crates.
- Kill if: the fix changes more than a handful of rows on either architecture without a tie being
  the cause.

## Cut 6. A boundary codec shared by both worlds (small)

- Hypothesis: one lossless `Surface ⇄ Word` codec at the boundary — letters with typed marks, an
  explicit lossy projection for lookup — replaces the separate reading code and moves the Devanagari
  and Ethiopic codecs out of the SIGMORPHON harness behind the same interface. "Unspecified length"
  is a distinct value from "short".
- Spike: Sanskrit (Devanagari) and Ancient Greek (breathings, accents, length) through one codec.
- Keep if: round-trip is exact on every dictionary form and every SIGMORPHON row of those languages;
  all predictions unchanged; the two codec implementations become one with fewer lines.
- Kill if: it needs per-language callbacks.

---

## Order

0. Freeze the evidence and seal the sets.
1. Cut 1 (families, split, outcomes record): useful even if everything else dies, and it changes what
   every later number means.
2. Cut 2 (weighting type).
3. Cut 3 (law scope, one currency).
4. Cut 4 (storage, grammar book).
5. Cut 5 (reproducible decisions), then cut 6.

The cuts are independent: a killed cut does not block the next.

## Finish with

Per cut: kept or killed, the spike's numbers against its gates, what was deleted, before and after
line counts, every behaviour that differs and why, which states can no longer be built, what
replaces any safety net removed, what was not verified; the sealed sets' paired before/after; the VM
deleted and the leak audit clean.

---

## Status (main at the merge of #124)

- **Step 0: done.** Baseline frozen (`rewrite/baseline.md`), capability ledger (#118), 24 sealed consumer tasks, a
  sealed 5% of word families per language (#120).
- **Cut 1: KEPT, merged.** Family tenths and typed training views (#122: no family spans two views; +16 lines);
  one run bundle that every published number is a query over (#123: byte-identical crates; +183 lines, merged on the
  owner's decision although it failed the size gate).
- **Cut 2: KILLED.** A probe over 93.7 million table cells found no list summing above one beyond f32 rounding, and
  the design panel measured that the type would miss its size gate. What remained was merged as #124: trust,
  sharpness and prefix counts cannot be built wrong.
- **Cuts 3-6: not started.**
