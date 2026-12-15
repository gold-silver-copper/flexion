# Latin transfer audit

This is a post-pilot diagnostic of [the first pilot](https://github.com/gold-silver-copper/flexion/actions/runs/49446430855), not a new benchmark or confirmation. LatInfLexi → UniMorph gave 47.92% lemma-only Flexion, vs 91.25% on those same 480 questions with UniMorph teaching. Both other models fell similarly. Preserve the six original cells, family graph, seed, complete-case filters and both original samples. No other data or tuning.

## Before source counts

* If the two lexicons label the same person/number differently, a shared-citation 6×6 crosswalk should show large off-diagonal matches. Check all 720 permutations; each cell counts once on any shared spelling. This is a diagnostic upper bound, not a fitted mapping.
* If conventions differ, compare existing normalized forms with an additional diagnostic stripping all combining marks. Count non-basic characters and standard finite endings, and ask whether missing normalized citations nevertheless share principal forms.
* If composition differs, contrast the two training and development rosters by infinitive ending, within-table regular active patterns and variants. Use named school-grammar endings only as descriptive bins, never as predictors or labels supplied to a learner. Measure the share of development cell transformations attested in each training pool (shortest replacement after their longest common prefix). A large support difference despite high shared-key agreement suggests a coverage issue rather than a global tag mismatch.

Only aggregate diagnostics leave the runner. The unit is a complete paradigm; overlap rows are not independent or fresh tests. Do not replace the pilot result with a diagnostic subset.
