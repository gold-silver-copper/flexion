# One clue for three requested forms

Development follow-up to [the audit](../../docs/flexion-audit.md). Keep [pilot sources, licenses and split](README.md), [first-variant replay](clues.md) and [three excluded teaching folds](active.md). Latin first; report Polish, French spelling and French sound separately as diagnostics. One standard hosted runner, 16 fits, 120 minutes. No model changes, tuning, protected data or new confirmation.

## Before scoring

For each of 80 families use all 20 choices of three finite targets. Each choice is a separate hypothetical caller. No carryover. Pick at most one cell **outside** that triple, then use the same first normalized realization as the sole `Known` form for all three predictions. Reuse the per-target responses from `active.replay` because the predictor sees only the citation, target and one clue. Require the original pilot totals. All three targets must be correct for success. Also report individual fixes, losses, net fixes on answer-matching clues, and net fixes per attempt. Complete tables imply perfect availability; this does not measure human effort. If a requested response is unavailable, count the attempt and keep the bare prediction.

For each triple and legal clue estimate the change in complete successes vs bare on the 300 out-of-fold teaching words. **Lookup** uses this mean alone. **Local** shrinks the mean for the final two citation characters toward lookup with 20 pseudo-observations. Pick the largest estimate, ties in cell order. **First** uses the first legal cell on exactly the same requests as lookup. **Bare** never asks. **Oracle** by hindsight may abstain; it bounds full-budget accuracy and is not a caller policy.

At 25/50/75/100% ask on the 5/10/15/20 triples per word with greatest estimated benefit, even if negative, breaking ties by a frozen hash of the triple. This simulates equal budgets under a uniform mix of tasks, not online traffic. Also report **positive only** (ask iff estimated gain > 0) against bare, not as a matched-cost comparison across selectors. Freeze each plan before replaying development forms.

Primary: Latin lookup vs first at 100%, predicting higher complete-triple accuracy. Report local vs lookup and each vs bare. For matched comparisons require at least +1 point, a positive lower 95% paired family percentile bound (2,000 draws), positive net without the strongest family and improvement over bare before pursuing complexity. Resample families with all 20 scenarios intact. Report every rate, not a selected optimum. No production decision on these reused families.
