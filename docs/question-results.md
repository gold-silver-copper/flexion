# When should a grammar ask for another form?

**A single attested form can help several answers at once. Low confidence alone is not a reliable way to decide when to ask.** For independent tables, start with the [training example](training.md#which-form-should-i-ask-for) and inspect the regressions as well as the rescues. For generated languages, keep `.given()` caller-directed. No automatic question policy has been installed.

These are development follow-ups to the [Flexion audit](flexion-audit.md). They reuse the [pilot's pinned sources, normalization and family split](../benchmarks/pilot/README.md). Each track trains a neutral grammar on 300 complete verb tables, not the generated language grammar. Each development sample contains 80 family representatives × six finite present forms. French spelling and pronunciation have different rosters. This is not SIG23, fresh confirmation or a study of human response rates.

## One question, three targets

Imagine an app needs three forms of the same word. It can ask for **one of the other three**, never a target. The lookup learns one choice per target set from out-of-fold training predictions. The first-legal control asks for the first permitted cell. The hindsight bound sees correctness and may abstain. We rotate all 20 possible target sets, resetting evidence each time. Each entry below counts scenarios with **all three** answers correct, out of 1,600. The sampling unit for intervals is the family, not the scenario.

| Track | No question | First legal | Lookup | Hindsight bound | Lookup rescues / breaks vs bare |
|---|---:|---:|---:|---:|---:|
| Latin | 1,384 | 1,500 | 1,516 | 1,528 | 144 / 12 |
| Polish | 1,480 | 1,520 | 1,530 | 1,536 | 50 / 0 |
| French spelling | 1,451 | 1,517 | 1,520 | 1,521 | 70 / 1 |
| French sound | 1,261 | 1,530 | 1,545 | 1,545 | 284 / 0 |

[Protocol](../benchmarks/pilot/one_question.md) · [Paired results](https://github.com/gold-silver-copper/flexion/pull/154#issuecomment-7727976371)

Latin lookup gained 1.00 percentage point over first legal (95% paired family interval +0.19 to +2.12). Both gained **300 individual answers net** over bare. The lookup made more sets complete by changing which answers were correct together. It also broke 132 individual answers versus 96 for first legal. If callers care about every existing correct answer, selecting for complete sets alone hides a real cost.

In French sound, 614 of the lookup's 627 individual corrections occurred when the supplied form was already an accepted target. Matching makes copying possible; it does not establish how the grammar produced an answer. No full-budget comparison justified adding the last two citation characters to the lookup.

## Spend fewer questions?

At a fixed quota within each target set, ask about the words with the lowest minimum top-candidate mass across the three targets. Compare to the exact expected count for uniform spending, using the same clue choice.

| Track | 25% confidence quota | 25% uniform | 50% confidence quota | 50% uniform |
|---|---:|---:|---:|---:|
| Latin | 1,464 | 1,417 | 1,525 | 1,450 |
| Polish | 1,514 | 1,492.5 | 1,530 | 1,505 |
| French spelling | 1,450 | 1,468.25 | 1,470 | 1,485.5 |
| French sound | 1,441 | 1,332 | 1,521 | 1,403 |

[Protocol](../benchmarks/pilot/ask_risk.md) · [Results](https://github.com/gold-silver-copper/flexion/pull/155#issuecomment-7729105743)

The primary Latin 25% result against uniform spending missed its gate: +2.94 points, interval −0.20 to +6.81, with 260 of 400 selections in cutoff ties. At half budget, Latin recovered all 144 possible rescues and broke three sets instead of twelve. That secondary result is a reason to investigate, not a threshold to deploy. In French spelling the quarter-budget rule rescued no sets and broke one. In the [single-target diagnosis](https://github.com/gold-silver-copper/flexion/pull/157#issuecomment-7729925688) the lowest quarter had only seven errors and just two could be repaired with any one clue. Uncertainty and the value of new evidence are different quantities.

## Does a single family drive the choice?

The [batch cross-check](https://github.com/gold-silver-copper/flexion/pull/171#issuecomment-7740294419) used only teaching folds. The Rust learner and the Python study agreed on counts, family support and choices for all 80 target sets. This is aggregate agreement, not proof of identical per-word predictions. All 80 choices had positive estimated net gains. After subtracting the strongest family's contribution for each choice, 20/20 stayed positive in Latin and each French track, but only **16/20 in Polish**. That sensitivity is invisible in a count of rescued words alone.

`study_many` shares the three family-excluded fits. For all 20 triples, a complete word requires seven projections (bare and each possible clue), rather than 80 separate projections. Each projection supplies exactly one evidence state; no requested cell is used to predict itself. This reduces work, not the number of examples or the uncertainty of the result.

## What did not improve?

**Calibration.** [Cross-fitting](../benchmarks/pilot/calibration.md) the existing trainer's sharpness and status discounts on teaching families worsened mean bare Brier error by 0.00167. No top-answer correctness changed. With a clue, French sound accuracy stayed at 92.50% while mean stated mass moved from 97.32% to 81.13%. Each track’s paired interval for the change in bare Brier error included zero. [Results](https://github.com/gold-silver-copper/flexion/pull/167#issuecomment-7736526944). Keep this opt-in and check confidence separately for each evidence state.

**Bare arbitration.** The [suffix comparison](https://github.com/gold-silver-copper/flexion/pull/159#issuecomment-7731204063) separated choosing a lower-ranked candidate from proposing a new answer. All 17 suffix fixes in French spelling and all 18 in Polish required a new main spelling, whereas all 16 Latin fixes were already ranked. A learned split by that distinction matched suffix correctness but did not improve it. Even perfect selection between the two first answers could add only six cells in Latin, six in Polish and none in either French track over suffix. For zero-clue work, prioritize new constructions over another two-way switch.

## Reproduce a comparison

Use a standard GitHub-hosted Linux runner. The following manual Actions workflows fetch only the pinned independent inputs. Open the run summary and download its revision-linked aggregate report before expiry. Check the reported differences, not just the job status. Do not combine these development results with generated-grammar or SIG23 scores.

| Workflow | Study option | Question |
|---|---|---|
| [Principal parts](../.github/workflows/principal-parts.yml) | `clues` | Which clues help individual cells? |
| Principal parts | `reach` | Is the target missing or ranked too low, and can any clue rescue it? |
| Principal parts | `arbitration` | Can a learned choice between the first predictions beat both controls? |
| Principal parts | `calibration` | Does fitting confidence improve probability error? |
| [One question per word](../.github/workflows/one-question.yml) | `choice` | Which one form helps all three targets? |
| One question per word | `risk` | Which words should get a limited number of questions? |
| One question per word | `batch` | Do the Rust and Python teaching-fold measurements agree? |

## What would change the recommendation?

Before proposing automatic requests, freeze a caller task, its cost per attempted question and a tolerable loss rate. Include missing, ambiguous and unmarked responses. Evaluate on independent families with the actual language configuration, using a fit that excludes those families. Compare complete sets, individual regressions, response availability and net value against bare and first legal at the same cost. A dictionary's ability to supply a form is not a person's ability to answer.
