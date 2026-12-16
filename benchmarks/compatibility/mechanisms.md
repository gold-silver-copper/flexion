# Development comparison · candidate-local scoring

[Preregistered questions](protocol.md). No fresh rosters in this phase. The only training and evaluation lexicons here are the [previous pilot](../pilot/README.md) and its existing splits. Retain every arm and report failures. Do not select a new primary from development outcomes.

## Representation

The primary model represents compatibility as **intersection of witnesses**. An equation between two strings replaces their longest shared contiguous span by one variable, preserving the literal contexts on both sides. Prefer earlier citation offset, then earlier realization offset. If nothing is shared the pair is literal. Equations do not attempt to recover true etymological morphemes.

For a proposed form `y` of target `t`, citation `x` and clue `(s,z)`, ask which teaching witnesses support the same equations. A witness is one teaching row **and one specific attested variant of t**. Use the first normalized variant at the source, just as in the requests. `C` supports x→y, `E` supports x→z, and `T` supports z→y. For example, an attested citation edit and an attested source transfer cannot establish a common witness if each requires a different spelling in the same target cell.

The index stores a bit per witness. Rank lexicographically by support counts in `C ∩ E ∩ T`, `C ∩ E`, `T`, `C`, each first among citations sharing the last 3, 2, 1 characters, then unrestricted. With no clue repeat `C` in each tier. The empty intersection is a lack of this evidence, not proof of impossibility. Intersection on fixed witness IDs is associative, commutative and idempotent. This does **not** imply that ordered, potentially conflicting public `Known` evidence can be replaced by a set. This experiment starts with one clue.

A separate author received only the mathematical specification and built `reference.py` using substring search and record scans. Require exact integer-tuple equality for every scored primary candidate, not just the winner. Computing the equations costs quadratic work in word length, with two rows of alignment storage. Intersections and counts depend on witness bit width. There is no inverse index from hypotheses to strings in this implementation.

## Independent alternatives

Three authors were given the same numeric-score interface and access to the protocol but not one another's implementations. Each supplied an invented falsifier before implementation. No data fitting by authors. Each initial implementation assignment was one attempt, up to nine minutes. All local models get full teaching tables with variants and the same per-question input. Some deliberately select only canonical source variants while others use weighted or distinct variant support.

- `transducer.py`: anchored edit alignment, character, block and path transition evidence with conditional cross-cell edit odds. Learns separated changes; may confuse alternative alignments. Bounded cache of 4,096 paths.
- `latent.py`: conditional cell emissions under a shared latent paradigm class, deterministic initialization and soft assignments, at most 12 classes and 20 iterations. Scores observed edit shapes, with an escape bucket; no claim of calibrated word probabilities.
- `analogy.py`: count middle replacements with nearby context, retrieve evidence shared with the observed change. No latent optimization; conflates separated changes into one larger replacement.

## Execution and controls

For each supplied query, deduplicate citation-suffix, source-suffix and copy proposals in the prior Simple selector's order. Its learning rule and the Full and Judge controls are [unchanged](../pilot/route_roles.md). A local arm scores each candidate separately and sorts descending, ties keeping Simple order. Candidate-local scores are **not** given a grammar rank or other proposals. Simple and Full are reconstructed by a separate suffix learner and selector. Require unchanged development Full, supplied grammar and unique Full counts on each track. The incumbent is the ordinary supplied projection; for no evidence report bare grammar and citation rule over the same targets. Do not infer independent confidence from repeated bare questions.

Fit the selectors from three excluded teaching folds. For each source independently, send teaching tables, citation, one spelling and the Simple inventories to a fresh local worker. Its input has no development tables, sibling answers or grammar outputs. Run the Rust grammar separately with a single supplied slot. These are access boundaries by construction and static review, not a sandbox against malicious code. Charge six replicated fits per local arm and six full grammar fits per track for source isolation, beyond the three excluded grammar fits. These are not six independent experiments. First-source fitting on the old rosters also reports Python traced live blocks and current/peak traced bytes before scoring (inputs already allocated, no Rust or process memory, excludes runtime cache growth); no latency comparison. Score-call counts sum over sources. Count empty output and single-proposal cases separately.

The independent grader computes fixed paired contrasts with a family bootstrap. Primary strata have equal trials per family. Conditional slices weight eligible requests and resample entire families, reporting valid draws. They are diagnostics, not separate gates. Score only after collecting all decisions. Publish no real spellings, per-family data, scores for individual items, or learned artifacts.
