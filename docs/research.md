# Investigate a prediction

`cargo research` opts only this build of `xtask` into `flexion/research`. No server or downloads are needed with a populated Cargo cache (`export CARGO_NET_OFFLINE=true`). Ordinary `cargo xtask try`, the printer and strict comparison do not need the feature. Building with `--all-features` is **not** the ordinary runtime.

## Try the invented case first

```sh
cargo research demo
```

Type one command per line at `research>`:

```text
list
entry 0
cell 2 1
j
node 43 1
node 30 1
cell 2 2
cell 2 3
j
replay 3
q
```

This tiny grammar is not the shipped Latin grammar. The caller supplied `tulī` at cell 1. Two readings yield `ferz` and `ferx`; direct patterns mask the possible dependency on cell 1. With delegation alone, the second reading follows `2 ← 1`, reuses the parent and applies `~ī → ~istī` to the correction. `tulistī` now exists but loses 0.4 to 0.6. With just the regular class, the direct `~x` still wins. Both edits together fix the one scored target without a break. The supplied cell is not scored. IDs are local: follow the `reuse.target` printed in your run if the numbers differ. Controls 4–6 are separate bare, reverse and unmasked queries, not matched interventions. For the complete event stream including reverse forward verification:

```sh
cargo run --offline -p flexion --features research --example derivation
```

## Run a guarded screen

Real fits require the existing extract and [pinned exclusion loader](../rewrite/sealed-families.md). Never copy or inspect sealed lists to make a command work. There is no fallback to an unsplit dictionary. Use a fresh private directory, outside Git:

```sh
umask 077
run=$(mktemp -d "$HOME/.cache/flexion-research.XXXXXX")
export FLEXION_THREADS=2
cargo research latin --pos verb --n 8 --out "$run/latin.json" > "$run/latin.md"
cargo research open "$run/latin.json"
```

The default is eight **whole test families**, not eight words. The quick path fits once on all eligible teaching families, not on eight families. Reducing `--n` reduces replay, not the fit. Expect seconds to minutes and potentially several GiB even on quick runs. `--deep` fits ten grammars at five nested sizes, refitting marks and relatives within each sample. Allow about ten minutes for the example below on the machine used for the campaign. `--bundles` additionally captures the competing fit's evidence. Existing output files are refused.

```sh
pair="$run/greek"
cargo research ancient-greek --pos verb --n 8 --deep --cell 9 --bundles "$pair" > "$run/greek.md"
cargo xtask compare "$pair/baseline.gz" "$pair/ablation.gz" --strict
cargo research compare "$pair/baseline.gz" "$pair/ablation.gz" --why
cargo research why "$pair/baseline.json" "$pair/ablation.json"
cargo research open "$pair/baseline.json"
```

This controlled **refit** keeps direct patterns instead of replacing them with cheaper relations. `why` takes two research reports, not two ordinary outcome bundles. It checks inputs, rosters and evidence before comparing. The grammar and build may intentionally differ. Old bundles cannot reconstruct a losing derivation. `compare --why` verifies each adjacent JSON against the exact bundle bytes and runs strict comparison first. Use `--bundles` instead of `--out` to save both sides. Without `--out` or `--bundles` the command prints only the Markdown report.

`--cell N` requests a focused derivation, useful when a long table exhausts the capture budget. It changes the available edits and trace links, **not** the targets. Each replay still runs the full table; the projected detailed result must agree with it. Use the same focus on both sides. The workbench reads reports, not live grammars; rerun to capture additional detail.

### Read the evidence

- `list language=ancient-greek pos=verb scope=headword cell=9` filters the current report. `list block=0`, `list cause=ranking`, `list cause=unresolved` and combinations are also valid. `entry ID`, `cell N` and `cell N REPLAY` show the caller's input, labels, ordered candidates and decisions. Indices and ranks start at zero. `j` and `k` page, `summary` returns to totals, `q` exits.
- Follow `node ID [REPLAY]` through its scope parent or memoized target. A possible relation is not a followed edge. `rules CLASS CELL` finds possible local genealogy records. `productivity` shows sampled joins to first-candidate uses. A table offset is not an identity across fits. `why` reports observed construction matches, splits, merges and unknown links, not historical ancestry.
- `replay N` shows the declaration, compatibility, changed cells, ranks and whole-word damage. Count only usable rows. A lower correct form demonstrates a ranking loss. An absent form is not proof of missing construction. An edit can expose a form **below** first; this is not a fix. More than one minimal rescue can exist. A gap means no answer at all. `oracle_controls` in JSON are separate diagnostic runs, never an inference policy.
- `curve` shows the fixed-question controls and refits. `entropy` and `entropy N` show directional estimates and ask policies for a target. These use a symbolic edit model, not the production evaluator; see [predictability](predictability.md). The policy cannot inspect a proposed answer before requesting it.

## What is counted

Teaching: family tenths 1, 6 and 7 only, across parts and editions. Checking: main entries in tenth 4. No calibration or small-part fallback. Each fitted size uses a prefix of the same deterministic ordering of teaching families. The score roster is fixed before prediction. Headword, marked spelling, inherent features, citation and Given(1–3) have their own availability rules and denominators. Compare gains on the **intersection** only when the questions intentionally differ. Never add overlapping gains. A dictionary clue is not available to a bare-headword caller.

`report.detail.totals` separates per-cell hindsight, a single coherent choice including abstention for a typed word and its homographs, and an incumbent-evidence policy on excluded families. The latter requires an unsplit, complete trace and a 2:1 leading mass; classes also require at least three majority supports. The negative control trusts the higher mass obtained after removing competitors. Neither policy learns from the answers. Recommendations sort by families with a fix, hindsight net, families with complete analysis traces, fewer worst-case breaks and fewer trials, in that order. This is a search priority, not a predicted gain.

## Limits and privacy

Version 1 is a JSON envelope with an exact-byte checksum and `report` containing build, input and grammar fingerprints, `summary` and `detail`. Checksums detect accidental changes, not malicious forgery. Do not pretty-print the stored file in place. Treat **all** JSON, `.gz`, terminal drill-downs and `why` output as private, including identifiers and hashes. Only the aggregate Markdown is designed to share.

The screen refuses over 128 entries or 32,000 full-table cells, and report files over 256 MiB. It buffers bounded data in memory. Search includes identity, up to 24 single edits balanced across kinds and cells, and up to 24 nonconflicting pairs. Analysis retains 8,192 nodes per entry; exports retain 1,536/4,096 nodes for the first 8/24 entries and at most 2/5 score-changing replay traces per entry (quick/deep). Check `dropped`, `omitted_suggestions`, `observed_links_omitted`, genealogy omissions and coverage before drawing conclusions. Full inventories for scored cells survive node truncation. Missing detail is not negative evidence. The [campaign log](../rewrite/linguistic-observability-results.md) lists measured costs and remaining limits.
