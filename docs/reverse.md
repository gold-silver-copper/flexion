# Reverse analysis: the benchmark and a consumer example

`Grammar::analyze` reads a written form back to the words, paradigms and
cells that give it. This page says how that is measured and how a
downstream crate calls it.

## The benchmark

```sh
cargo xtask reverse ancient-greek --pos verb            # tenth 2, 100 surfaces a set
cargo xtask reverse ancient-greek --pos verb --n 2000   # a larger sample
cargo xtask reverse ancient-greek --pos verb --fold 3   # the one frozen replication
```

It is a developer command: it changes no grammar, crate or report. It
prints counts and rates only, never a form or a word.

**What it learns from.** `Corpus::split(fold)`'s training words, as `try`
uses them: no word of the scored tenth, of the tenth after it, or of tenth 0.
The grammar and its index are built from those alone, and no sharpness is
fitted (no calibration words are read). Tenth 0 is refused, and so is every
tenth but 2 and 3. Tenth 3 is a replication: run it once per frozen change,
never to choose between changes. The command stops if a held-out family is
found among the training words.

**The two sets.** Each is scored apart, since they answer different questions:

- `listed`: forms of main-dictionary training entries with a listed paradigm,
  stem or irregular form. This does not mean every queried cell is listed.
- `unseen`: forms of the scored tenth's words, whose whole families the
  grammar never saw. This is generalization.

The line `unseen surfaces a training entry also writes` counts held-out
surfaces that some training word writes too. Those can be answered with the
training word's reading, so read the surface rates beside that count and
beside the entry rates below.

**What is asked.** Each entry's first dictionary form of each cell, grouped
by its exact written text, so a text is asked once however many entries and
cells write it. Where a set has more than `--n` distinct surfaces, the `--n`
of least hash (fixed FNV-1a with final mixing) are scored: a fixed sample, the
same on every run and whatever order the words come in, not the first of
the alphabet. Both counts are printed (`scored of … distinct`).

**What counts as right.** A surface's acceptable readings are every
`(lemma key, cell)` pair of a training or held-out entry of the part of
speech that attests exactly that text in that cell, as any of the cell's
forms. The lemma key is the entry's key read and folded by the grammar's
orthography (`key(read(word).letters)`), and a reading's lemma is folded the
same way. So a syncretic form is right in any of its cells, and a homograph
by any of its words.

| Printed | Meaning |
|---|---|
| `ambiguous` | surfaces with more than one acceptable pair |
| `homographs` | surfaces acceptable for more than one lemma |
| `syncretic` | surfaces where one lemma is acceptable in more than one cell |
| `lemma+cell` top-1, top-3, any rank | an acceptable lemma with one of its acceptable cells is the first reading, among the first three, anywhere, with no result limit |
| `lemma` top-1, top-3, any rank | the same for the lemma alone, ranked among the *distinct* lemmas read (two readings of one lemma are one place) |
| `no response` | surfaces with no reading at all |
| `readings a surface` | mean readings returned: what a caller pays to look through |
| `limit 1`, `3`, `10` | surfaces with an acceptable reading (or lemma) in what `analyze` returns under that limit, and the mean readings returned. The limit caps unlisted readings only; every listed reading is always returned |
| `entry's own reading first` | per entry and cell one example: the first reading has the entry's *own* lemma and that cell (or its own lemma). The share is taken per entry, then averaged over entries, so a large table counts once. A homograph's reading does not count here |

The surface rates are generous to ambiguity; the entry rates are not.
When sampling is capped, these are **means over sampled owners**, not all
eligible entries. A larger paradigm has more chances to enter the sample.
A reading that builds the form forward is not proof of the right word: only
the dictionary's own pairs count.

**Cost.** The index is built three times and the median time printed. Each
set starts with an empty index cache. Each surface is asked twice with no
limit: `cold` then `repeat`. Medians and 95th percentiles are per call.
The cache holds up to 4,096 surfaces of at most 256 bytes each. Once full,
it replaces the earliest admitted surface on each new insertion. Hits and
changes of `limit` do not refresh that position. Each surface retains only
its latest limit, so not every repeat is a hit. This bounds the key count,
not total bytes: the number and size of readings vary.
The command checks the full public result outside the timer,
including scores, evidence and omitted probability, and fails on a mismatch.

**Memory.** Where the system gives a resident-set size (`/proc/self/status`
on Linux), the process's size before and after the first index build is
printed. That is the whole process, with the training data loaded: it is
not the index's retained size, and no such figure is claimed. Elsewhere the
line says it was not measured.

**Not covered.** This sample is not designed to exercise every edge case
involving accents, capitals, compounds or invalid input. Timings are
single-threaded wall time on whatever machine runs the command; compare
runs only on matched hardware.

## Calling it from your crate

Call `GRAMMAR.analyzer()` once per grammar, or `Analyzer::new(grammar)` if
you have a `&dyn Analyze`. Pass the analyzer to the code that reads each
surface. It owns the index and cache and borrows the grammar; you cannot
accidentally query it with another grammar's index. Results can outlive the
analyzer but not the grammar. See the [English quickstart](training.md).

```rust
use flexion::Analyzer;

/// Prints the readings of `surface`: each word, its cells, and its rank score.
fn read_back(analyzer: &Analyzer<'_>, surface: &str) {
    let found = analyzer.analyze(surface, 3);
    if found.readings.is_empty() {
        println!("{surface}: no reading");
    }
    for reading in &found.readings {
        println!(
            "{surface}: {} cells {:?} p={:.2} ({})",
            reading.lemma, reading.cells, reading.probability, reading.status
        );
    }
    // Readings left out by the limit keep their share here.
    println!("left out: {:.2}", found.rest);
}
```

Things to know when using it:

- `limit` caps readings other than `Status::Listed`. Listed readings are
  always returned, so a result can be longer than `limit`. A word with a
  listed irregular form in **another** cell can still have a rule-built
  reading here. That reading competes for a place under `limit`, but the
  word keeps its dictionary weight.
- One reading carries every cell its word and paradigm give the form in
  (`cells`): a syncretic form is one reading, not one per cell.
- Forward scores compare paradigms for **one** word. To compare different
  proposed words, the analyzer discounts verified guesses using the number
  of training words in the paradigm (on a log scale) and the share of
  examples supporting the deciding rule, when available. It never discounts
  listed words or forms.
- Class size can favor the wrong base spelling. If the leading reading
  subject to `limit` follows a regular rule, check whether all its examples agree or
  another word explains the same cell with a regular rule. In either case,
  regular readings keep their forward scores and other guesses get only
  the class discount.
- For a nonempty answer, probabilities and `rest` sum to one within rounding.
  They rank readings; they are not calibrated chances of being the dictionary's word.
- Compare lemmas by `grammar.key(word)`, which folds the marks and case a
  lookup ignores, not by raw string equality.
- Cell numbers are places in the part of speech's table; the language crate
  names them.
