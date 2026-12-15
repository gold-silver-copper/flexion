# Which form should Flexion ask for?

Run **Active clues** on GitHub Actions. One public standard Linux runner, 120 minutes, four tracks × four fits. [Pilot sources, attribution, licenses and normalization](README.md); [single-clue diagnostic](clues.md). Same 300 teaching citations and 80 development families × six targets per track. No changes to any learner or original measurement. Development only, not fresh confirmation. No SIG23 data. Only aggregates leave the runner.

## Locked before scoring

Primary: does expected improvement beat discounted information gain on Latin exact answers? Predict a positive difference. Report the paired 95% family interval, including zero as inconclusive. Report all tracks and controls, not the best policy. No tuning. French spelling and sound are separate samples. Family links are heuristic. Intervals condition on the teaching draw and fitted policies.

For each target request one of the other five finite cells. Use the first normalized variant and score against all accepted variants. Commit choices from the citation and target index before reading development forms. The evaluator then replays all choices with the same full fit, requiring the three original pilot totals. Bare Flexion is the no-question reference.

- **Uniform:** exact expectation over the five legal actions, not one random draw. Counts against this policy can be fractional. Intervals describe the expected policy, not extra draw noise.
- **Fixed:** first singular, falling back to second singular when first singular is the target (first legal cell).
- **Information:** adapt `xtask/src/research/entropy.rs` to complete pilot tables. Encode first variants as one contiguous edit with byte offsets, merging edits not recurring across families per cell. Choose the greatest positive training mutual information between target and clue edits discounted by n/(n+4), requiring two families. Fall back to bare if none qualifies.
- **Improvement:** make three family-disjoint folds of teaching citations by round-robin over hashed families. For each excluded training citation measure the actual Flexion correctness change from bare for every target and clue, including losses. For each target and possible clue estimate mean change among citations sharing the last two characters, shrunk toward that target/clue's overall mean with 20 pseudo-observations. Ask for the highest estimate even if negative (one-question budget). No development feedback. Fold fits have fewer teaching examples than final fits.
- **Oracle:** best of the five answers by hindsight, never bare. An upper bound for mandatory requests, not a selector or an upper bound for abstention. Ties in all policies prefer the first legal cell; information scores within 1e-12 count as tied.

Report fixes and losses vs bare, equality opportunities, action frequencies, paired comparisons vs uniform and fixed, and improvement vs information. Split net gains into matching and different clues, in answer counts, not conditional rates. Matching permits copying but does not prove it. Resample 80 entire six-target family blocks 2,000 times using the pilot seed. No per-question independence assumption. A favorable result motivates a fresh test, not a production switch.

## Post-#152 audit, specified before the ablation

Does conditioning on the verb buy anything? Fit a six-entry **target-only** policy by maximizing the same excluded-family net totals with no local term. Same folds, order, ties and measurements. Predict less than a point of added Latin accuracy from personalization. Require at least one point and a positive lower paired bound to justify pursuing that complexity. Report changed requests, paired wins/losses and net after removing the strongest winning family; do not infer equivalence from a tie. For each deterministic selector also count perfect six-answer families and distinct requested cells summed over families if answering all six independent queries. This is not an interactive table task: never carry a clue across queries. One repeat of the same development workflow, no fresh families, no tuning.
