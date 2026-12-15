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

    // Build the index once and reuse it with this same grammar.
    let index = GRAMMAR.index();
    let analyses = GRAMMAR.analyze(&index, "went", 16);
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

[CI](../.github/workflows/ci.yml) runs these two snippets together as a standalone
Cargo project on Rust 1.88 and stable, offline after workspace dependency fetch.
This checks the local path dependency, not registry packaging or publication.

## 2. Train independently in the workspace

From the workspace root:

```sh
cargo run --locked -p flexion-learn --example independent
```

The [example](../crates/flexion-learn/examples/independent.rs) uses six
invented tables. It calls `flexion_learn::learn::learn` and uses the returned
`learned.grammar` directly in memory. Expected output: `nepaf -> nepaful`.
Neither that headword nor its marked form is in the training table. This is
an API example, not an accuracy or calibration measurement.

For data you own or have permission to use, supply an `Orthography` for how
words are written, a `Shape` for the ordered cells and their feature
coordinates, and one `Entry` per training table. Keep each entry's cells in
shape order, put variants in preference order, use an empty inner vector
for an unattested cell, and give entries a stable input order. For a real
held-out check, partition related words as families before learning anything
from the data. This path does not use the Wiktionary extractor or write a
language crate. `flexion-learn`, `flexion-train`, and `flexion-configs` have
`publish = false`; independent training here is a workspace workflow, not a
registry installation or a way to reproduce official measurements.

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
