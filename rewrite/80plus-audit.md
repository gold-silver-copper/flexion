# flexion 80+ Campaign: Ceiling & Error-Class Audit

**Base commit:** `main` at `47205327` (after PR #125 fold-local fix and one-shot SIGMORPHON `.tst` run).
**Strict contamination rules:**
- NEVER read, fetch, or evaluate against any SIGMORPHON `.tst` file or `tst-results/`.
- NEVER read `~/.cache/flexion/sealed/families` directly (only blinded aggregate check at milestones).
- NEVER tune on Wiktionary tenth 0 (tune on tenth 2, confirm on tenth 3).
- Track B changes must transfer from `.dev` to a frozen deterministic 10% lemma-disjoint holdout
  carved from `.trn` (`val10`, 26,334 rows across 27 languages).
- Language-agnostic mechanisms only: no language-name switches, no per-language regexes/thresholds,
  no new hand-written spelling configs.

---

## 1. Track A: Wiktionary Crates (Latin & Ancient Greek < 80%)

Ten of the twelve shipped crates already score 92–99.5% top-1 on held-out word families from the bare
headword. The four primary target rows below 80% (plus proper nouns) were measured on **tenth 2** and
**tenth 3** at `47205327`:

| Target | README (f0) | Fold 2 | Fold 3 | Full marks (f2) | Top-3 (f2) | Compatible (f2 / f3) | Error breakdown (f2) |
|---|---:|---:|---:|---:|---:|---:|---|
| **Latin noun** | 69.90% | 67.89% | 68.33% | 92.38% | 88.57% | — | marks **78%**, paradigm **15%**, ending 3%, stem 2% |
| **Latin verb** | 74.34% | 69.29% | 68.8%* | 85.5%* | 91.71% | — | paradigm **43%**, marks **40%**, stem 6%, ending 5% |
| **Latin proper_noun** | 57.18% | 55.65% | 59.45% | 93.05% | 86.42% | — | marks **86%**, paradigm 9%, ending 3% |
| **Greek noun** | 75.10% | 74.91% | 74.65% | 90.86% | 90.47% | 81.91% / 82.04% | marks **65%**, paradigm **21%**, accent 6% |
| **Greek verb** | 63.93% | 61.79% | 62.75% | 72.69% | 75.39% | 67.18% / 71.11% | marks **40%**, stem **24%**, ending **17%**, paradigm **15%** |
| **Greek proper_noun** | 63.05% | 62.46% | 61.36% | 88.95% | 80.77% | 76.34% / 75.99% | marks, paradigm |

### Ceiling & structural findings (Track A)
1. **Ranking beats coverage:** top-3 is 14–22 pp above top-1 across all target rows (`67.9→88.6`,
   `69.3→91.7`, `74.9→90.5`, `61.8→75.4`). The right form is already being generated and ranked 2nd/3rd.
2. **Marks restoration is decoupled from prosody and lexical stems:**
   - `restorations()` (`crates/flexion/src/grammar.rs:2503`) ignores the typed headword accent
     (`Prosody::accent` law of limitation in Ancient Greek).
   - `marks::roots` (`crates/flexion-learn/src/marks.rs:142`) only keys roots from the *word start*
     (missing compounds/prefixed stems like `condūcō`, `ἀπολύω`), firing on only 86 letters across
     1,621 held-out Latin nouns on fold 2 (`80/86 = 93%` right).
   - Spelling beam and paradigm choice never constrain each other (`P(reading|key)` ignores marks;
     `restorations` ignores paradigm literals).
3. **Irreducible bare-headword ceiling:**
   - Latin nouns: ~61/1,621 held-out lemmas (3.8%) are irreducibly spelled two ways; many unprefixed
     new roots have arbitrary vowel quantity. Realistic ceiling ~75–80%.
   - Latin verbs: `-ō` conjugation ambiguity is ~13 pp from letters alone, but cross-POS relatives
     (derived nouns/adjectives) can disambiguate many of them. Realistic ceiling ~80–85%.
   - Greek nouns: already 81.9% compatible on fold 2 (82.0% fold 3); strict top-1 realistic ceiling
     ~80–84%.
   - Greek verbs: even given principal parts, fold 2 scores 80.2% (stem 33%, ending 23%, paradigm 19%,
     marks 16%). Realistic bare-headword ceiling ~74–78% strict (~80% compatible).

---

## 2. Track B: SIGMORPHON 2023 (< 80% Languages + `klr`)

Baseline at `47205327` (`.dev` total across 27 languages = `22,978 / 27,000` = `85.10%`).
Focus languages measured on `.dev` and fresh 10% lemma-disjoint `val10` (carved from `.trn`):

| Code | `.dev` B | Fresh `val10` B | Table 3 IL4 / Neural | `.dev` errs | Pure `Mn` mark errs | Stem mut errs | Prefix chg errs | Realistic ceiling |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| **`grc`** | 65.70% | 69.61% | 56.0 / 54.0 | 343 | **285 (83%!)** | 265 | 86 | ~85–90% `.dev` |
| **`heb`** | 79.00% | 71.72% | 91.0 / 92.0 | 210 | **151 (72%!)** | 139 | 123 | ~88–92% |
| **`afb`** | 78.30% | 76.25% | 84.6 / 80.1 | 217 | **93 (43%!)** | 162 | 89 | ~83–86% (inconsistent diacritics) |
| **`sme`** | 65.10% | 58.62% | 67.3 / 74.8 | 349 | 3 (1%) | 190 | 0 | ~75–80% |
| **`klr`** | 89.70% | 90.17% | 99.4 / 99.5 | 103 | 19 (18%) | 42 | 63 | ~96–99% |
| **`bel`** | 74.50% | 78.14% | 72.9 / 74.5 | 255 | 5 (2%) | 68 | 4 | ~78–82% |
| **`san`** | 74.30% | 74.43% | 65.9 / 66.3 | 257 | 7 (3%) | 83 | 47 | ~78–82% |
| **`nav`** | 45.90% | 51.89% | 55.6 / 52.1 | 541 | 29 (5%) | 367 | 263 | ~55–62% (SOTA 55.6%) |

### Structural root causes (Track B)
1. **577 pure Unicode `Mn` (nonspacing mark) errors across 5 languages:**
   - `grc`: 285 of 343 errors (233 `U+0306 COMBINING BREVE`, plus breathings/accents); transducer was
     not even promoted on `grc`.
   - `heb`: 151 of 210 errors (patah, sheva, dagesh, holam, tsere, qamats) with **exact right base
     consonants** — because raw-scalar transducer alignment and ±2 context windows fill with combining
     marks instead of seeing neighboring base consonants.
   - `afb`: 93 of 217 errors (fatha, kasra, shadda, damma; 45 of them where gold omits diacritics).
2. **Stem-internal gradation & missing transducer / span edits (`sme`, `klr`, `bel`):**
   - `sme` nouns score only **49.6% (129/260)** with no transducer promoted; `sme` verbs score 69.4%.
     Coordinated consonant gradation + vowel shifts fail `laws.rs`'s single-span `Inner` restriction and
     the transducer's single-char edit operations.
   - `bel` flat top-3 is **86.6%** vs top-1 **72.0%** (146 of 280 flat errors are pure class ranking!).
3. **Multi-locus prefix + stem + suffix interaction (`nav`, `klr`, `afb`, `heb`):**
   - `PrefixSlots` and `StemEnding` encode rigid topologies that fail on `nav` (0/2328) and `klr`
     (181/2000, 438/2000), forcing the transducer to carry everything with single-character monotone
     edits.

---

## 3. Ranked Campaign Roadmap (General Mechanisms Only)

### Track A (Wiktionary Crates)
1. **A1 (M1): Accent-consistent restoration** (`Prosody::accent` law-of-limitation filter in
   `restorations` + `marks::check`/`roots`, 80–140 LOC) → Greek nouns, verbs, adj, proper nouns.
2. **A2 (M2): Embedded & shorter lexical roots for marks** (compounds/prefixed stems + shorter
   back-off table, 150–260 LOC) → Latin nouns, verbs, proper nouns, adj, Greek.
3. **A3 (M5): Joint spelling × paradigm scoring** (stem-only beam per top reading + literal-mark
   probability, 150–250 LOC) → closes top-1/top-3 ranking gap across all 4 target rows.
4. **A4 (M3): Cross-POS relatives as a class cue** (5-fold MDL-gated cue reading other POS keys,
   300–500 LOC) → Latin verbs (`-ō` conjugation), Greek verbs, Latin nouns.
5. **A5 (M4): Per-slot `stated_length` output** (learned from training tables per `Slot`,
   120–200 LOC) → closes strict/compatible gap on Greek nouns & verbs (report both scores).
6. **A6 (Cut 3 + M6 / F2): Law scope + length-tolerant skeleton / tense-stem prediction** → Greek
   verb stem/ending realization + German `Häen`.

### Track B (SIGMORPHON 2023)
1. **B1: Reversible NFD carrier/mark (base + `Mn`) grapheme-aware transducer** (align/context on base
   carriers with owned `Mn` mark sequences, 5-fold CV gated) → `heb`, `grc`, `afb`, `klr`, `nav`.
2. **B2: Richer transducer features, multi-char span edits, and candidate-union reranking** (wider
   carrier/CV/edge-distance features, contiguous span edits for gradation, top-k flat + bidir
   transducer reranking) → `sme`, `klr`, `bel`, `nav`, `san`, `heb`, `afb`, `grc`.
3. **B3: Joint multi-locus prefix+stem+suffix sparse feature-slot factorizer** → `nav`, `klr`, `afb`,
   `heb`.
4. **B4: Prosodic / accent-position anchors & latent stress-class features** → `bel`, `grc`, `heb`.
