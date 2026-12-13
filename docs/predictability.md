# Morphological predictability

This `xtask` research analysis asks which attested principal part would help predict a specified target cell, and whether an independently generated form provides the same evidence. It neither changes Flexion’s predictions nor treats an attested clue as available to a bare-headword query.

## Integration

The research runner calls
`entropy::analyze(&train, &test, &generated)`. Both rosters are slices of
`(&flexion_train::extract::Lexeme, u64)` pairs for **one** language, part of
speech, extraction, and cell order. The ID is the official family partition ID,
not the entry ID. The outer `generated` axis is in `test` order, the inner axis
is in original `Lexeme::cells` order, and `None` means no first-ranked output.
Pass strict first-ranked surface strings, not ranks, folded keys, or the first
correct candidate. The caller must build these from the bare-headword grammar
with no gold clues and exclude every scored family from all fitting (including
auxiliary fits). This module checks shape and family overlap, not split
provenance, ordering, score eligibility, or how the strings were produced. If
generation is unavailable entirely, passing all `None` gives zero generated
coverage and no matched effect. Do not pool different query scopes.

The return is JSON with `schema: 1`, `status`, and a terminal-safe `summary`.
On `ok`, `cells` identifies the retained original zero-based indices,
`directions` contains `{source: [index, ...], target: index, metrics: {...}}`,
and `recommendations` contains one aggregate evaluation per target and known
cell (`null` means bare headword). The caller should label indices with the
original roster’s cell names. There are no per-word records, raw edit strings,
or family IDs in the output. Shapes, overlapping families, and insufficient
input produce status-only results, not synthetic estimates.

Run the offline invented tests with:

```sh
cargo test -p xtask --features research entropy::tests
```

The tests exercise a known one-bit calculation, XOR (zero unary gain, one bit
joint gain), a cross-family shuffle invariant, edit round trips on Unicode, and
an aligned true/generated differential check. Held-out target values and unseen
clue values/availability can be changed without changing what is requested.

## Literature and what transfers

- Bonami & Beniamine (2016), [*Joint predictiveness in inflectional paradigms*](https://doi.org/10.3366/word.2016.0092)
  ([author manuscript](https://shs.hal.science/halshs-01428266)), extends
  directional conditional entropy to multiple predictors. Use joint conditioning
  and compare on the same questions; two clues can be redundant or jointly
  informative. Do not add their unary gains. A training sample’s zero entropy
  does not prove a categorical system on unseen families.
- Finkel & Stump (2007), [*Principal parts and morphological typology*](https://doi.org/10.1007/s11525-007-9115-9)
  ([author copy](https://uknowledge.uky.edu/lin_facpub/30)), distinguishes static,
  adaptive and dynamic systems: the best set need not be the same for every
  paradigm, and later requests can depend on earlier answers. This motivates an
  adaptive **next** question, not an exhaustive minimal-set search. See also
  Finkel & Stump (2009), [*Principal parts and degrees of paradigmatic transparency*](https://doi.org/10.1093/acprof:oso/9780199547548.003.0002).
- Qumín 4.0, [source distribution](https://pypi.org/project/qumin/4.0/#files),
  `src/qumin/predictability/distribution.py::one_pred_metrics`: the implementation
  filters `df.pattern.notna()`, counts surviving pairs, groups by applicable
  patterns and features, and computes grouped conditional metrics (legacy mode
  uses equal weights). Transfer the separation of alternation types and support,
  not its alignment, applicability classes, frequency model, or estimator.
  Flexion’s screen below estimates a different random variable and retains
  missingness in the evaluation denominators.

## What the numbers mean

Each attested cell is encoded by the **edit from the bare headword to its first
listed form**. Strip the common Unicode-scalar prefix, then the non-overlapping
common suffix. The remaining replacement is identified by the nearer edge,
a byte offset, and literal removed and inserted spans. An edit must recur in
at least two training families to receive its own class. All other present
edits are `OTHER`; an absent cell is not `OTHER`. Thus neither a surface word
nor an arbitrary one-family replacement is a category. The edit is not an
inferred morpheme; separated changes can trap stem material inside one span,
and offsets, diacritics and dictionary ordering can split otherwise related
alternations. The first-listed form defines the entropy label; *any* attested
variant counts for exact spelling. Variant counts expose this asymmetry; the
analysis does not infer variant probabilities or resolve homographs.

For each target, let `Y` be its edit class, and `X` the edit class of one
observed source or the ordered tuple for two sources. On matching complete
training rows, report plug-in `H(Y)`, `H(Y|X)` and their difference in bits.
Double-source gains over each singleton use that **same** triple-complete
population. For held-out scoring, add one count per target class (including
`OTHER`) in the matched training marginal, then shrink the context’s target
histogram by four pseudocounts toward that marginal. Unseen contexts fall back
to the marginal. For asking, an unseen joint context retains the prediction from what the caller already knew. Held-out information gain is reduction in mean log loss,
which can be negative; it is not the training entropy difference. Exact
prediction ranks attested recurring concrete edits by smoothed score and
checks that the deletion actually applies to the test headword. `OTHER` can
contribute probability but cannot emit a form.

`test_exact / test_targets` charges absent sources or no answer as misses;
`test_exact / test_complete` isolates complete cases. Compare true versus
generated clues on the paired intersection, and read the full coverage counts
separately. The no-information control rotates entire equal-size complete-case
family blocks of **source classes** in a fixed mixed-ID order, preserving the
joint source histogram and never donating to the same family. Sizes represented
by only one family contribute no shuffled comparison. This is one deterministic
negative control, not a permutation significance test or an alternative source
that a caller could supply. Effects report fixes, breaks and mean net change on
paired entries. Approximate 95% intervals cluster by held-out family (at least
five), conditional on the fixed fit; neither tiny nor concentrated samples
justify strong conclusions. These are pointwise intervals, with no correction
for the many directions; official families do not prove historical independence.

## Asking a caller

Score candidate cells using discounted training information gain
(`n / (n + 4)` times plug-in gain), conditional on the already known edit if
there is one. Require at least two complete training families and positive
gain; ties use original cell order. The policy sees the requested target
**index**, bare headword and any already supplied clue, never the target value
or the next clue’s value or presence. Each candidate is a surface form a caller
might be able to give; this interface cannot know which forms a particular user
can produce. The controls ask for the most widely attested training cell or
the first in original cell order. No candidate is the target or an already
known cell. An unavailable response or abstained request falls back to the
no-ask prediction. Compare fixes, breaks and net accuracy on all scoreable
questions and separately where **all three** requested clues were available.
Do not promote high training gain alone: demand a paired held-out benefit over
both controls, inspect coverage, and confirm on a fresh excluded-family sample.

The screen retains the eight most attested training cells (stable cell-order
ties), then scores all one- and two-source directions among them, at most 224
models. Fits are processed a target at a time; expect up to cubic growth in
the retained cell count times roster size, plus edit lookup and application.
It does not search longer principal-part lists, adapt the policy from test
results, measure caller effort, or replay Flexion with the supplied form.
See the [campaign measurements](../rewrite/linguistic-observability-results.md) for bounded real-language checks.
