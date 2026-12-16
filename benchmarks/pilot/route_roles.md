# Can a route judge without proposing?

## Diagnostic locked after the [retrained deletions](route_deletion.md)

A route has two roles: admitting a spelling and supplying evidence about that spelling. Removing both changed 80 Polish winners for the supplied grammar. In all 44 regressions the prior correct answer remained available. This does not tell us how often that answer would still win with the original evidence but a smaller inventory.

Keep the same pilot sources, folds, voices, question order, tie rules and development-only limits. No tuning or new data. Run one standard hosted job (120 minutes), sharing projections with the deletion study. For each of two fixed contrasts evaluate three selectors:

1. **Full**: the original selector, with both grammar projections, both suffix routes and explicit copy.
2. **Judge**: accept only answers proposed by the remaining routes, in *both* teaching and evaluation. Preserve every route's original vote and rank on those answers, including the first vs lower distinction. Do not promote a lower vote when the first spelling is ineligible.
3. **Absent**: retrain without the judging routes as in the prior deletion, so the spellings available match Judge but ranking information can differ.

Primary contrast: make supplied grammar a judge, retaining bare grammar and both suffixes plus copy. Secondary stress test: make **both** grammar projections judges; only the suffixes and explicit copy can propose. The second contrast cannot reproduce all full Polish hits: the earlier deletion found 12 cases without any accepted candidate. Neither comparison avoids evaluating the grammar. Measure proposal and bin counts, not speed. No changes to the runtime or treatment of `also` variants.

## A restriction law to try to break

The selector estimates hit rates per route signature and per (signature, target, source). Eligibility here is a predicate on the **signature alone**. Each signature's observations are therefore retained intact or removed entirely, including for bare teaching examples. Both levels of smoothing are local to that signature. Tie breaks use the original ranks. Thus training and ranking only eligible proposals must give precisely the full ordered list filtered to the Absent inventory. Check this identity for every supplied development question; fail on any list discrepancy. Test a discarded grammar leader with a surviving runner-up, and a signature shared across different questions. The argument would fail with global normalization of training weights across signatures, a shared fitted prior, positional truncation before collecting votes, or a predicate splitting a signature bin.

## Outcomes and stopping rule

Report every track separately. Compare Full → Judge (proposal removal) and Judge → Absent (removing evidence, including its training statistics). Count winner and ordered-list disagreements, fixes, losses, retained old winners, and whole-triple changes with 2,000 paired whole-family draws; both adjacent net changes must add to the original overall change. Require identical candidate sets for Judge and Absent. Primary prediction: on Polish removing the supplied grammar's evidence costs more net complete triples than removing its proposal rights. A tie or reversal refutes it. Distinguish exact preservation, hit equivalence and a development-only tradeoff. No model selection, fresh confirmation, or deployment. Stop this diagnostic after the two contrasts; reopen on a new consumer constraint or independently approved transfer task.
