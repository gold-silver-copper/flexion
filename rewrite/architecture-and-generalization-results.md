# Architecture and generalization

[PR #145](https://github.com/gold-silver-copper/flexion/pull/145). **Engineering gains, no new predictions.** One interpretation of patterns and one reading evaluator serve multiple paths. The Latin table probe used 22.6% fewer allocations. The shared-rule fix kept the measured all-language consumer binaries under the size budget. Neither experimental change to induction was strong enough to ship.

## Decision record before implementation

Reference `ea00375637b60ef03435c993cca807d5a6e90271` (#144), main and origin/main, green CI and no open PR at start. Treat all public and serialized representations as fixed. Keep dictionary exclusions, label types, generated constants, stable ranking, floating-point order, listing precedence, supplied-part corrections and reverse verification. No new public trace or persistent index by default.

Current path: extraction → family split → marks and relative cues → segmentation → classes → laws and phrase feedback → reassignment and merging → slots and delegation → exceptions → printer. The runtime restores spelling and chooses readings, builds cells, applies stress, combines alternatives and ranks. Analysis proposes readings and verifies them forward. A fixed stem from a clue can override a table. An explicit pattern can mask a relation. Only a positive predicted source can be corrected; a cycle is not a supplied answer.

|Priority|Smallest experiment and expected deletion|Objection / reject if|
|---|---|---|
|1|Name slot fixes and replace positional fields. Separate supplied evidence from generated groups.|Extra wrappers obscure the public format or inflate the hot state.|
|2|Isolate direct build, source selection and correction from the lazy memo. Remove nested branching from the executor.|Warm/cold, projection or fallback order changes.|
|3|Give runtime realization and learner phases private homes; keep feedback in the driver. Move before rewriting.|New public surface, wider coupling or unnecessary ownership transfers.|
|4|Observe actual decisions, not a reconstructed proof. Compile optional internal events away for ordinary queries.|Trace changes order, makes guesses observations or allocates on the normal path.|
|5|Compare borrowed pattern parts with predecoded operations. Share marked and plain interpretation.|Unicode, repeated captures, early copies or literal tails diverge; decoding does not pay.|
|6|Resolve actual dependencies once; compare lazy paths to static edges.|A schedule forces masked sources, guesses features or loses cycle gaps.|
|7|Compare table composition with shared expressions lowered back to compact patterns.|A second interpreter adds cost without eliminating another decision.|
|8|Unify repeated bit charges, stream listing deltas and compare with full recomputation. Isolate alternative induction from product code.|A changed tie, different charge or smaller model at the expense of answers.|

### Frozen gates

No semantic drift in engineering work. Differential runs on all twelve languages; include ordered surfaces, evidence and reverse readings, not only ranks. Use external offline consumers, focused invariants and integrated CI including Rust 1.88 and the 1,536 MB compiler gate. No added ordinary trace allocation, >5% reproducible slowdown or memory growth, or >2% generated or compiled growth. Compare medians on one isolated host, not concurrent trainer jobs. Track mechanical relocation separately.

For research, use training-only probes before development. Use quick family split 2 with calibration and small-part all-data refits disabled for equivalence. No fold 0 work, fold 3 fitting, sealed evaluation or hidden tasks. Require strict paired rosters. Primary predictive population, if advancing: Ancient Greek verb Headword; +1.00 pp on development and one frozen replication, positive equal-entry change and net missing→first, ≤0.10 pp recovery and answer-rate loss, no unexplained >0.20 pp principal regression. Do not promote an oracle. Keep artifacts private; no changes to extraction or pins.

## What changed

|Priority|Before → after|Decision and tradeoff|
|---|---|---|
|1. Types|`(slot, table, stem)` and `class.2` → `FixedStem` and `class.stem_position`|Kept the generated numeric IDs and public tuples. Internally `Source`, `Supplied`, `ReadingBuild`, `AccentReading` and `PartialCluster` name different responsibilities. A caller string is not a weighted generated group.|
|2. Evaluation|A single recursive routine interpreted tables, guessed parents and corrected sources → `direct`, `dependencies`, `derive` and `build_ref`|Only the last owns recursion state and cold-depth fallback. A single unambiguous parent no longer needs a vector. Reverse verification asks the reading to clear its cells rather than reaching into its memo.|
|3. Modules|Two nested tuples returned from a loop → `classify` returns a `Classification` per pass|The driver owns phrase feedback and restarts. Classification builds the law inputs directly rather than allocating an extra matrix of usual forms. `learn/{prefix,merge,derive}.rs` own the three separate policies. `PartialCluster::absorb` maintains fullness and membership together.|
|4. Evidence|Unlabelled cell/string pairs and post hoc reconstruction → `Supplied::unambiguous` and scoped observations of the real evaluator|Only checked whole-word clues can become corrective evidence. Trace formatting and storage are absent outside unit tests. It is an execution log including attempts, not a new public explanation API.|
|5. Patterns|Several ways of looking for the last capture → borrowed `pattern::Frame` and one `realize` operation|The frame distinguishes no capture, one, adjacent pieces and internal literals without pre-parsing a dictionary. An initial version used separate searches and then stripped delimiters; splitting once from each end performed better on single-cell queries.|
|6. Dependencies|Feature selection nested in the executor → `Sources::One` or `Many`|The requested edge chooses the parent; an analogous edge supplies only its transformation. Static dependencies are not an execution order. Retain lazy, bounded evaluation.|
|7. Algebra|Repeated rendering and seam discovery, temporary variant strings → shared rendering, slot factoring and direct composition into the compact format|No general-purpose interpreter. `factor` finds the common core and the longest shared initial part of the endings, then writes the table directly. Restore the original patterns with `compose`, keeping variant order and delegation.|
|8. Cost|Two definitions of a table's price and two signs for exception savings → `Prices::ending_table` and `Prices::listing_delta`|Stream deltas without allocating a judgment vector. Do not replace an explicit pattern without observations or on a tie. Alternative decisions remain experimental.|

The public path is still `Grammar` → `Candidate` or `Index` → `Analyses`. Internally the path now looks like this:

```text
words + shape ── classify ── Classification ── slots, delegation, listings ── printer
      ↑                         │
      └── phrase feedback ──────┘

query ── spelling, segmentation, class ── ReadingBuild
           supplied clues ─────────────┘      │
                direct slot or pattern ◀──────┤
                else weighted parents ◀──────┘  (lazy memo per reading)
                       │
               apply change ── stress ── combine and rank
```

For example, a caller giving `tulī` for a hypothetical regular `ferō` changes the source of the `~ī → ~istī` rule, yielding `tulistī`. The test `a_derived_cell_reads_the_supplied_principal_part` observes `edge 2 <- 1` and a supplied change. Replace that cell with a direct `~x` pattern and the trace shows `direct cell 2` and **no** such edge. A gap has no probability mass to lend a correction. A component of a compound never inherits its parent's corrective evidence. A nested trace captures its own lines and restores its parent. The trace is internal, synchronous and thread-local; it does not combine events from worker threads.

The main ownership distinction is visible in `ReadingBuild`: the inflection borrows grammar data for the returned explanations; the memo may borrow shorter-lived query evidence. Tying both to the longer lifetime failed to compile. Similarly, code outside the build module cannot manufacture a `Supplied` by filling in its fields. The compiler does **not** prove that every numerical cell is valid; public and deserialized IDs still need bounds checks.

## Why not compile everything to a graph?

[Ahlberg, Forsberg & Hulden (2015)](https://aclanthology.org/N15-1107/) separate assigning a paradigm from reconstructing its forms. In [paradigmextract, `pextract.py` lines 346–386](https://github.com/marfors/paradigmextract/blob/9a280179/src/pextract.py#L346-L386), several alignments can share a longest subsequence; filters prefer fewer infix segments and longer variables. This argues for preserving capture layout, not assigning a linguistic meaning to every storage split. Flexion has the additional constraint that copies, alternatives and sound-law markers survive interpretation. `~` is not `~~`; marker removal and sound change do not commute. A reverse proposal must still be verified forward.

The temporary Rust experiment compared resolved pattern strings, predecoded instructions (literal, capture, initial copy and mark), and a graph interning instruction prefixes with lowering back to strings. Each run included seven invented edge cases in addition to the resolved alternatives. Checked the exact lowering and plain output including byte boundary, and recomposed factorizable slots. No first-match shortcut, sharing of probabilities or inversion of lossy sound laws. This tests the pattern layer, not a replacement for weighted generation.

|Grammar|Paths|Text bytes|Flat estimate|Graph estimate|Masked / active edges|Lazy / eager visits|
|---|---:|---:|---:|---:|---:|---:|
|Latin verbs|20,649|168,493|1,277,172|507,832|19,119 / 10,869|50,369 / 4,648,336|
|Latin nouns|968|4,158|32,608|17,584|826 / 396|1,756 / 18,424|
|Greek verbs|26,412|379,320|1,702,760|660,400|23,799 / 76,729|581,694 / 49,258,926|
|Russian nouns|1,855|9,610|56,252|20,376|1,608 / 732|3,095 / 35,280|
|Turkish verbs|877|8,282|66,724|26,808|840 / 26,970|58,020 / 25,835,520|
|Finnish nouns|10,566|78,979|647,208|233,984|7,685 / 9,015|27,269 / 2,822,400|

Text counts literal UTF-8 bytes, flat counts operations and a four-byte offset per path, graph counts arena nodes and native-size path IDs. Not binary sizes. For Greek verbs the flat interpreter was fast once decoded (1.15 ms per batch vs 3.04 ms for the original separate fill and boundary calls; lowering the graph for every call took 6.85 ms). Flat decoding alone cost 2.38 ms and interning 9.23 ms. These are scratch microbenchmarks, not speedups for arbitrary queries. Retain compact strings and share the operation instead: the production evaluator writes both letters and boundary in one pass without laws, and trusts the marker after laws otherwise.

The last column compares the sum of single-target paths with executing the full static schedule for each target, not two wall times or the cost of a dependency-aware projected schedule. It stops at feature-dependent edges (291 in the Russian sample); the runtime must resolve those at query time. No static single-parent cycles were found in these probes. Synthetic cycle and cold-chain tests still exercise fallback. A direct pattern can hide an edge, a supplied correction can change its value, and a listing can bypass the whole reading. Building a second persistent graph for all queries would not remove those decisions.

## Measurements

All timing claims here use separate offline Rust consumer programs on `desk`, not the concurrent corpus jobs. Both sides had their own release build, the same dependency versions and two build workers. `stats_alloc` was linked only into the temporary benchmark, not into Flexion. These are local comparisons, not throughput guarantees. Timings include allocator instrumentation.

Latin verb `mipō`, plural present cell or full table, then a table given cell zero. Reverse lookup of `amāvī` with a fresh index, first at limit 5 and then unlimited. Cold means first call in that sequence; the second reverse limit misses the first cache entry. Warm medians are the median of nine batches per process across seven interleaved processes per version. A warm reverse lookup is a cache hit, not the cost of inverse search.

|Operation|First call µs, base → final|Warm µs, base → final|Allocations, base → final|Allocated bytes, base → final|
|---|---:|---:|---:|---:|
|Single|168.35 → 165.36|74.89 → 75.55|403 → 379|47,517 → 45,621|
|Table|2,276.99 → 2,161.52|1,985.68 → 1,917.70|14,541 → 11,253|971,994 → 758,834|
|Given table|1,575.81 → 1,523.38|1,567.67 → 1,512.12|11,748 → 9,090|814,661 → 640,948|
|Reverse, limit 5|2,262.46 → 2,256.98|0.584 → 0.603|13,896 → 13,280|1,282,702 → 1,267,559|
|Reverse, unlimited|2,104.79 → 2,104.18|2.834 → 2.913|13,937 → 13,321|1,284,046 → 1,268,903|

First-call allocations exclude reallocations. The ordinary table dropped from 1,448 reallocations to 721. Index creation fell from 66.63 to 63.49 ms; release consumer size rose from 8,647,400 to 8,659,736 bytes (+0.14%). Warm single-cell time was 0.87% slower; warm cached reverse calls rose 3.25% and 2.79% (19 and 79 ns). This is not a universal speedup. The first frame representation regressed first-call single-cell time 5.93% and warm time 2.99%; the second avoided rescanning the outer capture delimiters. The larger gains are on full tables, where avoiding a second fill and one-element parent allocations repeats across cells.

An isolated, invented 600-entry × 48-cell training workload with incomplete cells, alternate fronts and exceptions produced 92 paradigms, 47 relations and 12 ending tables on both builds. Five interleaved processes per version, two learner workers: median learn time 976.24 → 936.38 ms, peak process RSS 40,228 → 39,680 KiB. This measures that workload, not dictionary-scale training speed.

## Induction: state the price before changing the search

Keep `bits.rs`'s token model: `text = (characters + terminator) × letter price`, `listing = cell price + text`, `table = ITEM + sum(text of tab-separated fields)`. Preserve the existing final empty field. An exception that disappears saves its listing cost, a new one costs it, an unchanged outcome has zero delta. This is **not** a claim that this code length equals source or compiled bytes. Stems also pay for references. `stems::listed` prices a table by slot-relative usage; `cheaper` uses the global table/slot counts. `stems::state` can reuse a definition already paid for by listings. Choices have separate rule and context prices; sound-law induction prices its own notation. Neither a transient memo nor a reverse index is a lexical exception. Measure memory separately. Flattening these local decisions into one global objective without specifying the coding distribution and sharing may double-charge or omit a cost.

Two research-only alternatives, registered before their comparisons:

1. A base group can use multiple ending tables. The current elimination heuristic credits its gross savings to each distinct table. Split the credit evenly across those tables so the total group credit is not repeated. This is a local allocation heuristic, not a proof of optimal joint selection.
2. Price a single-change, same-slot relation from its paradigm's generated direct parent rather than from the true training source. Still require both observed forms to be available for the comparison. A missing direct build counts against it. This can overcharge a source that would itself be built by a relation. It is not a full cross-fitted estimate of prediction error.

The production consolidation leaves those choices alone. `listing_deltas_agree_with_repricing_the_exceptions` compares changes with repricing, and `delegation_requires_evidence_and_strict_savings` exercises the sign and tie rule through the caller. These contracts matter more than a byte snapshot of one learned grammar.

### Paired research screen, not product changes

Ancient Greek verbs, training families 1 and 6–9 (1,282 words), scoring family tenth 4 (245 entries in 210 families). A private runner narrowed teaching across all parts before learning marks and disabled calibration and small-part all-data refits. The three strict comparisons each had 322,998 shared questions and zero unmatched. No selection by outcomes or intervention-specific roster. Same extraction, pins and settings throughout. Scorer hashes here identify same-run `Form` observations, not whole inventories.

|Headword, 65,133 questions|First|Fix/break|Top three|Any|Printed bytes|Irregular forms|Brier / 10-bin calibration error|
|---|---:|---:|---:|---:|---:|---:|---|
|Original|42,360|—|50,171|52,433|1,721,487|31,499|.209376 / .069636|
|Accounting consolidation|42,360|0/0|50,171|52,433|1,721,487|31,499|.209376 / .069636|
|Split shared credit|42,360|0/0|50,171|52,433|1,707,597|32,095|.209374 / .069639|
|Generated direct parent|42,375|15/0|50,180|52,433|1,725,933|31,748|.209309 / .069610|

No gaps, missing→first or first→missing transitions in Headword. The consolidation reproduced all serialized form observations. Splitting credit saved 13,890 bytes but added 596 irregular forms, increased relation listings from 407 to 449 and changed scored observations in each mode. Not a behavior-preserving optimization. Generated-parent pricing yielded +0.023 pp [0.005, 0.046], equal-entry +0.046 pp. Five families gained three firsts each, +12 without the largest. All were promotions of returned answers. Both other paired arms had zero first-answer change under any family resample. Intervals resample whole families 2,000 times.

Citation (64,257), Given(1) (64,781), Given(2) (64,536) and Given(3) (64,291) gained 15, 24, 24 and 21 firsts respectively with generated-parent pricing, with no breaks. Of those, 0, 6, 9 and 6 were absent→first. The other arms changed no firsts in those modes. Full is not scored by quick runs. The projected source cannot substitute for learning cross-family source reliability. Neither experiment reached 652 net Headword firsts, so no predictive finalist, replication or blinded milestone. No exception lists, scoring switches or experimental induction policies were installed.

## Equivalence, review and integration

`ea003756` → `265f61b6` (final algorithm before cache metadata, tests and shared constant storage). All twelve configurations and parts were run through the normal learner and part printer in separate release worktrees. We sampled **10% of the teaching keys**, not 10% of scored forms. The full quick tenth-2 rosters were preserved. No calibration, pooling or small-part all-data refit. `cargo xtask compare ... --strict` (the release xtask binary) paired **17,073,401** observations with zero unmatched; all serialized `Form` records had matching same-run SHA-256 digests. Do not multiply that count by repeated comparisons. Repeating the original with two workers versus the refactor with three also matched per-file length and text fingerprints over 509 part files. The baseline and the changed learner produced matching full, ordered in-memory result probes on 265 queries (up to four entries per part, including projected, supplied and reverse checks). These are differential checks, not frozen hashes or proof about every possible word.

The private runner counted and fingerprinted the strings produced by `grammar_files` inside `part_bytes`; it did not replace any published grammar with a 10% fit. A separate clean, offline external consumer exercised all 75 checked-in grammars. It called concrete and erased interfaces, out-of-range projections, repeated cells, top-one, marked spelling, supplied and conflicting forms, inherent features and reverse analysis at limits 0, 1, 3 and unlimited. It compared ordered debug representations, including alternatives, probabilities, status, evidence, listed stems and omitted reverse mass. The printed grammars are a consumer compatibility check, not an unseen-family accuracy benchmark.

### Storage regression caught by the gate

Identical answers were not enough. Before changing storage, the twelve release consumers grew from 121,514,552 to 135,379,160 bytes in aggregate. Latin grew 41.58%, Greek 17.84%. Inspection with `size` and `nm` showed large repeated anonymous arrays; for example, 16,191 Latin rules at 56 bytes each are 906,696 bytes **per copy**, before their pointed-to data and relocations. The number of copies varied across builds. `const` permits a value at each use, whereas a named array `static` supplies one address. The printer now emits `starts [char; N]` for a shared spelling choice. The explicit length makes the actual array static, not just a reference to a promoted array. Old `starts` and `rules` invocations remain valid. Newly printed shared tables require the updated macro, not an older runtime.

Only Latin and Ancient Greek have shared mark files. Reconstructed their printer input from the existing generated `Marks` across parts, checking agreement of populated root and prefix tables. Reprinted both with `marks_file`; removing just the array annotation from the new output reproduced the old files. No hand-edited data or extraction changes. No blanket re-training on all tenths. `saved.rs` now includes all six extracted source files in the trainer cache key. During development, prior to this correction, an experimental module-only change had the same trainer revision as its control. The runs learned afresh in isolated checkouts, not from a saved grammar. Keep the base SHA and patches, not a revision ID alone, for reproduction.

The first static array fixed binary size but failed the clean compiler gate at 3,413 MB for Latin. Forwarding fewer tokens and eliminating the intermediary macro did not fix it. A static *slice reference* used 1,159 MB, but the backing data still appeared multiple times: its Latin binary was 38,382,264 bytes. Evaluating each rule in a separate `const` block brought memory under the absolute limit but took about 49 seconds vs 18 seconds for the baseline build on this machine. The retained solution builds an array of simple borrowed rows and fills the named rule array at compile time. This avoids thousands of simultaneous `Cow` temporaries. The static length is checked by the compiler. A separate marker disambiguates untyped invocations. Coercing an array to `&mut [_]` rather than calling `as_mut_slice()` keeps const evaluation compatible with Rust 1.88. No runtime decoding or initialization was added.

### Review and boundaries

Independent read-only reviewers covered ownership and API, linguistic interpretation, learner pricing and compiler storage. The first passes identified stale tuple comments, a misplaced projection constant, and a missing cost-sign test through a caller. Rechecked the extracted modules, scoped logs and both feature paths. The pattern review noted that a trailing `%` is treated differently by marked and plain evaluation. This predates the refactor: the part after the last capture is passed literally to the laws. Do not normalize away that distinction. A later storage review identified the macro arm ambiguity and 1.88 const issue. Both failures were reproduced and corrected.

The changes cost source lines even though they remove repeated work. Across runtime, learner and trainer source files: 2,720 added / 2,232 removed, **+488** including tests. The mechanical extraction commit alone moved 1,962 lines out and added 1,991 in their new homes including module plumbing. Counting the tail `mod tests` blocks and the separate test-only derivation module gives +136 lines there; the remaining +352 include trace sites, documentation and the macro. Two generated lines replaced two old ones. No new crate, dependency, public predictive API or spelling configuration. The macro annotation is additive. This is a readability and allocation improvement, not a reduction in raw LOC.

### Final gates and reproduction

With borrowed rows and a named array, the clean compiler gate peaked at **1,195 MB** (Finnish), Latin 1,049 MB and Greek 926 MB. Rust 1.88 checked every workspace target. The final storage comparison matched all twelve external output streams again. The twelve separate release executables totaled 121,514,552 → 116,631,896 bytes (−4.02%); Latin 27,609,368 → 24,320,312 and Ancient Greek 14,112,240 → 12,562,568. Largest increase was Finnish +0.49%. Each of the two rule arrays had one named symbol. These measurements are of the storage implementation before a final internal static-name hygiene change and test expansion. Compiler partitioning varies; neither exact executable bytes nor the run's fingerprints are regression fixtures.

The CPU benchmark, corpus comparisons and release probes have different purposes. The 10% teaching sample is not a full retraining of every shipped dictionary. Tests of the existing generated crates exercise the published grammar data, not a sealed or hidden consumer task. No new performance guarantee for other processors, languages or query distributions. No scores from replication or the sealed milestone. CI on the PR is the integration record for the exact head.

On an approved build host in a clean checkout:

```sh
cargo xtask gate
cargo +1.88.0 check --locked --workspace --all-targets
RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --no-deps
cargo xtask gate --cost all --max-rss-mb 1536
cargo test -p flexion --lib a_derived_cell_reads_the_supplied_principal_part
cargo test -p flexion-learn --lib delegation_requires_evidence_and_strict_savings
```

For the owner, `cd ~/.cache/flexion-architecture && ./audit` checks private bundle and comparison records without provisioning a machine. The ledger, exact inputs, guard, patches, separate benchmark sources and raw results live there. A plain unguarded `try` is not the same experiment.

**What got simpler?** Decomposing and recomposing a slot no longer needs a tree of owned intermediate strings. An evaluator can ask which parents to read without executing them. A developer can observe an actual correction, and cannot substitute a generated group where the evaluator requires a `Supplied`. A single price change now reaches both table decisions. The same public headwords still produce the same answers on the tested inputs; there is no new inflection claim. Context-dependent dependencies, listed exceptions, spelling ambiguity and the phrase/law feedback loop remain because they represent different evidence or real ordering constraints. A second interpreter would not remove them.
