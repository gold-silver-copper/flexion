# Using and training Flexion grammars

## 1. Use a generated crate

The crates under `languages/` already contain their grammars. A downstream app
needs neither a trainer nor dumps, family lists, or evaluation data. The workspace
declares Rust 1.88 (edition 2024); use 1.88.0 or newer.

For example, in an external binary crate's `Cargo.toml`, point at a local
checkout with the generated English grammar:

```toml
[dependencies]
english = { path = "/absolute/path/to/flexion/languages/english" }
```

Do not substitute package names from a registry without checking provenance:
`latin` and `polish`, for example, already name unrelated crates on crates.io.
Put this in `src/main.rs` and run `cargo run`:

```rust
use english::{Number, Verb, VerbForm};
use english::verb::{GRAMMAR, cell::VERB_PAST};

fn main() -> Result<(), &'static str> {
    let plural = english::noun("child", Number::Plural);
    if plural != "children" {
        return Err("expected child -> children");
    }
    println!("child -> {plural}");

    // Use a known past form as evidence when asking for a different cell.
    let participle = Verb::new("go")
        .given(VerbForm::Past, "went")
        .form(VerbForm::PastParticiple);
    if participle != "gone" {
        return Err("expected go + went -> gone");
    }
    println!("go + went -> {participle}");

    // Keep the evidence and distinguish a missing prediction from an
    // unchanged form. The generated cell constants are u16 indices.
    let past = GRAMMAR
        .best_candidate("go", usize::from(VERB_PAST), &Default::default())
        .ok_or("no past-tense reading")?;
    if past.form != "went" {
        return Err("expected go -> went");
    }
    println!("go -> {past}");

    // Keep the analyzer: it builds the grammar's index once.
    let analyzer = GRAMMAR.analyzer();
    let analyses = analyzer.analyze("went", 16);
    if !analyses
        .readings
        .iter()
        .any(|reading| reading.lemma == "go" && reading.cells.contains(&VERB_PAST))
    {
        return Err("expected a past-tense reading of went for go");
    }
    println!("went -> go (past)");
    Ok(())
}
```

`.given` supplies evidence about a lemma you already know; `analyze` starts
with a surface form and proposes lemmas and cells. Several readings may be
valid, and a surface can have no reading. The limit caps non-listed readings,
not lemmas or all results. This smoke example checks that a specific joint
lemma/cell reading is present, not that it ranks first or is unique.
`best_candidate` returns `None` on a gap; the convenience method `.form()`
returns the input lemma instead. A valid answer can also equal the lemma.

[CI](../.github/workflows/ci.yml) runs this quickstart and the following example
as separate standalone Cargo projects on Rust 1.88 and stable, offline after
workspace dependency fetch. This checks local path dependencies, not registry
packaging or publication.

### Request several forms together

Use `table_cells_top1` for a subset of a word's table, or `table_cells` when
you also need alternatives and evidence. Both preserve request order, including
repeats. They project a single table: with cyclic dependencies this can differ
from starting a separate derivation at each requested cell.

To share the same code across parts of speech, depend on the runtime as well
as the generated grammar. Point both paths at the same checkout:

```toml
[dependencies]
english = { path = "/absolute/path/to/flexion/languages/english" }
flexion = { path = "/absolute/path/to/flexion/crates/flexion" }
```

```rust
use english::{noun, verb, Number, VerbForm};
use flexion::{Inflect, Known};

fn predict(
    grammar: &dyn Inflect,
    lemma: &str,
    observed: &[(usize, &str)],
    targets: &[usize],
) -> Vec<Option<String>> {
    let known = Known {
        forms: observed,
        ..Known::default()
    };
    grammar.table_cells_top1(lemma, targets, &known)
}

fn main() {
    // Convert the grammar's typed cells at the boundary. An index from a
    // different part of speech can mean something else entirely.
    let plural = noun::Cell::from(Number::Plural).index();
    let nouns = predict(&noun::GRAMMAR, "child", &[], &[plural]);
    assert_eq!(nouns, [Some(String::from("children"))]);

    let [past, pp, ing] = [
        VerbForm::Past,
        VerbForm::PastParticiple,
        VerbForm::PresentParticiple,
    ]
    .map(|form| verb::Cell::from(form).index());
    let observed = [(past, "went")];
    let forms = predict(&verb::GRAMMAR, "go", &observed, &[pp, ing, pp]);
    assert_eq!(forms, ["gone", "going", "gone"].map(|s| Some(s.to_owned())));

    // An invalid index is a gap, not a request to copy the lemma.
    let missing = predict(&verb::GRAMMAR, "go", &observed, &[verb::GRAMMAR.cells]);
    assert_eq!(missing, [None]);
}
```

## 2. Train independently in the workspace

From the workspace root:

```sh
cargo run --locked -p flexion-learn --example independent
```

The [example](../crates/flexion-learn/examples/independent.rs) uses six
invented tables. It calls `flexion_learn::flat::learn` and uses the returned
`learned.grammar` directly in memory. Expected output: `nepaf -> nepaful`.
Neither that headword nor its marked form is in the training table. This is
an API example, not an accuracy or calibration measurement.

For data you own or have permission to use, start with one ordered list of
cell names. `flat::learn` treats the first cell as the citation and each
subsequent cell as another value of one axis. Pass the orthography, part
name, unique cell names and tables in stable order. For example, a single
row for three cells with two variants in the second and no observation in
the last is `vec![vec!["bavek".into()], vec!["bavekul".into(), "bavekol".into()], vec![]]`.
The citation must have exactly one spelling. Forms may include apostrophes,
hyphens, spaces and combining accents. Blank forms, control characters and
reserved grammar markers (`|`, `~`, `%`, `#`, `=`, `+`, `°`, `‹`, `ˇ`, `¦`)
are rejected. Supply alternatives as separate strings, not a pattern.
Diagnostics identify the table, cell and variant by one-based position.
Duplicate lookup keys are rejected, including spellings that normalize to
the same key. No split or calibration is implied.

For custom settings, homographs, richer features or distinct full and typed
headwords, use `flexion_learn::learn::learn` with an explicit `Shape` for
cell coordinates and one `Entry` per table. In both APIs keep variants in
preference order and use an empty vector for an unattested cell. For a real
held-out check, partition related words as families before learning anything
from the data. This path does not use the Wiktionary extractor or write a
language crate. `flexion-learn`, `flexion-train`, and `flexion-configs` have
`publish = false`; independent training here is a workspace workflow, not a
registry installation or a way to reproduce official measurements.

### Fit confidence on excluded families

`flat::learn_calibrated` takes the same arguments as `flat::learn` but pairs
each teaching table with a stable `u64` family ID. It fits three grammars on
complementary training subsets, pools out-of-fold headword predictions, then
applies the trainer's sharpness and status discounts to a fourth grammar learned
from all supplied tables. The fold assignment is the same as for the question
study below. Do not supply evaluation tables. Calibration uses the first listed
variant, not the pilot's any-variant criterion. It can reorder candidates and
need not help on a new distribution or when additional forms are supplied.
Check accuracy and probability error separately on other families. Plain
`flat::learn` still performs one fit and no calibration. In the [four-track
pilot](question-results.md#what-did-not-improve), cross-fitting made the
average bare probability error slightly worse, without changing correctness.

### Which form should I ask for?

The optional [one-question example](../crates/flexion-learn/examples/question.rs)
uses only invented training tables. `flat::questions::study` takes the same
arguments as `flat::learn`, except that each table is paired with a stable
`u64` family ID and the final argument lists the desired target indices.
All related words must have the same ID. Use at least three families and
assign IDs independently of class. The study makes three fits, excluding
each family from its own predictions. It tries each other non-citation cell
once per eligible word, sharing that clue across the requested targets.

When comparing several target sets, pass e.g. `&[[1, 2], [2, 3], [1, 3]]`
as the last argument to `flat::questions::study_many` instead. It returns one
study per set in input order. It shares the three fits and, within each word,
projects the union of requested targets once per distinct clue. A clue is never
used for a set that requests that cell. For all 20 triples of six finite cells,
this takes seven projections per complete word instead of 80 (not a timing
estimate). For sets of different lengths, use a slice of slices. Each study uses
only words attesting its own targets, so check `eligible` before comparing counts.

`recommendation()` returns a cell index only if it improves the number of
completely correct target sets on balance. Inspect `effects` too: a gain in
complete sets can conceal individual regressions. A prediction matches any
attested variant up to Unicode canonical equivalence (`é` and `e` plus a
combining acute are equal; `e`, `è` and `É` are distinct). Missing clues keep
the bare answer; missing targets exclude that word from every arm. An unanswered
request costs an attempt. The study does not estimate human effort or choose
a different question per word.

Check how broadly a recommendation is supported. For each cell,
`winning_families` and `losing_families` count families with positive and
negative net changes in completely correct sets. Ties count toward neither.
`survives_largest_family()` asks whether the gain remains positive after
subtracting the largest single family gain. For example, if three related
words improve and one unrelated word regresses, the net is +2 but removing
the winning family leaves −1. This is a sensitivity check on excluded-word
predictions, not a refit, significance test or change to the choice rule.

Use the study offline on modest tables, then fit a final grammar on the
teaching set. Evaluate both on separate families before using a choice with
callers. This is an experimental utility, not a policy installed in the
language crates. See [the measured tradeoffs](question-results.md) for
examples of why a useful clue need not be worth asking for on every word.

## 3. Reproduce pinned official research

This is for authorized research operators only. Use the exact source revision,
matching pinned dump editions and extracts, and the custodian-managed family
exclusions tied to those inputs. The official pipeline must reject missing or
mismatched pins; do not substitute independent data, relax exclusions, or use
`--ship-only` as a measured build. For example, on the approved research worker
with the matching inputs already provisioned:

```sh
cargo xtask extract russian
cargo xtask build russian --relearn
```

The measured build re-learns the grammar and writes the generated crate and
reports. Record the revision, input identities, split and options; published
measurement is not a development split. No official research inputs are needed
for either of the first two workflows.

## Distribution checks

For the English example, the manifest dependency order is `sound-law` before
`sound-law-macros`; those two and `flexion-macros` before `flexion`; `flexion`
before `english`. Cargo's packaged manifests use version requirements instead
of the workspace paths, so a successful workspace build does not prove that an
external consumer can resolve the release. Check archive contents and build a
clean external consumer from the extracted archives on stable and Rust 1.88.0.
Separately verify actual registry names, versions, availability, and dependency
resolution; local staging does not establish any of those.

Flexion code is MIT OR Apache-2.0. The shipped Wiktionary-derived grammar is
CC BY-SA 4.0: retain the attribution and license notice, and apply ShareAlike
when distributing adaptations of that grammar. The generated crate's
`DATA-LICENSE.md` distinguishes the material and its license. Check that the
packaged grammar, README (also used as crate docs), data notice and code license
texts are present. For independently learned grammars, check the rights and
terms of your own inputs before sharing the result.

**Release only from a symlink-enabled checkout.** The runtime and macro
crates link to the workspace license texts. A checkout with `core.symlinks=false`
can package a one-line path instead of the license, even when the build passes.
Check the final archive bytes from the workspace root before publishing. For
this release slice, using the default target directory and Bash:

```bash
set -euo pipefail
cargo package --no-verify -p sound-law -p sound-law-macros -p flexion-macros -p flexion -p english
for pkg in sound-law-0.1.0 sound-law-macros-0.1.0 flexion-macros-0.1.0 flexion-0.2.0 english-0.5.0; do
    for notice in LICENSE-MIT LICENSE-APACHE; do
        tar -xOzf "target/package/$pkg.crate" "$pkg/$notice" | cmp - "$notice"
    done
done
```

This checks notices, not compilation. Verify the extracted packages with a
clean consumer separately. Stop on any mismatch.
