# Polish transfer: change the dictionary or change the verbs?

## Locked before attribution

The [first development pilot](https://github.com/gold-silver-copper/flexion/actions/runs/49446430855) measured 70.00% for UniMorph → PoliMorf and 92.71% for PoliMorf → PoliMorf with the table learner. The sources share 563 of 575 eligible normalized UniMorph citations. Shared spellings need not entail identical analyses or even identical senses.

Freeze the same two pins, normalization, complete-case present indicative cells, joint family split, teaching order, learners and evaluation questions. No new data or confirmation. Use 300 teaching citations per fit and no principal forms. Preserve the two original endpoints. Insert two intermediate fits, using the first 300 citations in both teaching pools in seed order, one with UniMorph tables, one with PoliMorf tables. Fail if those matched citation orders differ. On each original evaluation roster report fixes, losses, percentage-point changes and 2,000 paired family bootstrap draws for each adjacent comparison and the total. The **net** contributions telescope in this order; estimates are conditional on this sample and path, not a randomized causal decomposition. Do not add the intervals. No selecting a replacement model.

1. **Restriction:** original UniMorph → shared UniMorph. Did a few unique citations matter?
2. **Forms:** shared UniMorph → shared PoliMorf. Only the source of the training realizations changes. Count exact variant-set agreement and any intersection by cell.
3. **Composition:** shared PoliMorf → original PoliMorf. Only the choice of verbs changes, not the dictionary.

Prediction: composition accounts for more than half the original 109-answer Flexion gap on the 480 PoliMorf questions, and exceeds the absolute contribution from the forms change. Compare the suffix baseline and ensemble for direction. For a descriptive mechanism check, count how often the shortest suffix replacement from citation to a target is represented among teaching examples of that cell, as well as support conditioned on the preceding two characters. These label-based counts are not learner inputs. The same verb can contribute several correlated cells. Analyze UniMorph evaluation separately as a directional check. Do not tune or merge automatically. Budget one standard GitHub-hosted runner for up to two hours. No raw forms, keys, labels or per-question outputs leave the runner.
