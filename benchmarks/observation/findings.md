# Morphological inference: what a reliable report is worth

**Keep the production grammar. Do not deploy the noisy ranker, a rule that always ignores reports, or a language-specific confidence threshold.** The evidence supports separating three decisions: what observations distinguish, what a compact representation can describe, and which action minimizes the caller's loss. A solution to one does not automatically solve the others.

Baseline `011638b0`. [Finite experiment](../inference/README.md) · [coding protocol](../inference/compression.md) · [locked comparison](../inference/competition.md) · [channel assumptions](../inference/channel.md) · [changed use](README.md). All language scores below are **development** on the original pilot, not fresh results. No new data, protected evaluations or rerun of the earlier confirmation. Four tracks are not four independent languages. All programs run on GitHub-hosted Linux; no model or observation is distributed.

## 1. Asking the right question is not the same as using the answer

[Exact results](https://github.com/gold-silver-copper/flexion/pull/191#issuecomment-7781496112). In two worlds the same `dar` report comes from a genuine inflection or a substitution. One pair has a witness connecting the report to the citation; another has no such witness. Inside either pair the observations, including that support bit, are identical and the accepted answers disjoint. Under equal priors a forced decision misses with probability at least 1/2. Randomization cannot help. The real flat grammar achieved 1/2 whether trusting or ignoring; preserving the union allowed both answers but did not identify one. A different principal part perfectly separated the worlds, yet the caller replacing the first report with it still got 1/2. Its loss including the question was 3/5, worse than abstaining at 1/3. The information limit with an ideal use of the reply was 1/10.

**Variants change the mathematics.** A block is safe for top-one if all worlds in it share an acceptable answer. It is enough and necessary to split every minimal collection with empty intersection: any bad block contains such a collection, and any unsplit collection contaminates its entire block. `{a,b}`, `{b,c}`, `{a,c}` is the smallest counterexample to pairwise checks. On 21,952 finite instances and 87,808 subset decisions, pair checks issued 600 false certificates. Exhaustive action enumeration agreed with the obstruction test. This is a bounded computation and a finite-set argument, not a minimum state claim about real languages.

| Additional information under declared assumptions | Result |
|---|---|
| Perfect feature, origin, related form, principal part or sound distinction | Five realizations of one separating bit, not five independent findings |
| Imperfect independent verifier (80% accurate) | Expected total loss 3/10; helps without guaranteeing identification |
| Repeated positive report at 80% channel accuracy | Posterior 4/5 if copied vs 16/17 if independent, under the specified uniform binary prior |
| Two complementary bits | Individual bits uninformative; jointly determine target, paid loss 1/5 |
| Branching question | Minimum fixed menu three; adaptive path uses two, cost 1/5 |
| Randomly missing half of otherwise decisive replies | Attempt still charged; total loss 4/15 |
| Selectively silent negative second report | Can reverse the evidential effect of the first. With perfect copying this history is impossible. |

The harness gives predictors a cold call on each distinct view and compares reversed-order replay. It detects planted inconsistent labels and position leakage. It cannot make arbitrary malicious code safe. Priors, channel laws and available replies are assumptions. An unreliable observation is not equivalent to no observation: if corruption must change the spelling, a known corruption is evidence *against* a hypothesis that licenses it.

## 2. Compression and exceptions

[Bits and switches](https://github.com/gold-silver-copper/flexion/pull/192#issuecomment-7783273979). In the finite code, let `d` be the difference between independent reports supporting the alternative and the incumbent on one word. If a residual costs D more bits than agreement and a local override costs L bits, the saving offered to a shared rule is `clamp(Dd, −L, L)`. Compare the sum across words to the shared rule cost G. This follows by subtracting the two minima over local assignments. Copies cost explicit pointers and contribute no new vote.

At D=4 and L=G=11, three reports on one word can pay for a private exception. Even a thousand such reports on that word alone cannot strictly pay for generalization. Two words with two independent reports each can pay jointly **although neither alone deserves an exception**. These thresholds are properties of the prices. Lower G by one bit and the single-word conclusion changes. The sweep reconstructed 864 messages on 288 streams, checked 576 exhaustive assignment costs and 81 mixed-word cases. The open code's different count-based productivity threshold switched at 11 distinct competing rows against 10 regular rows with distinct applicable canonical rules; copies never flipped it.

**Counterexample:** three rekeyed errors favor the new rule by one bit over the structured incumbent, but still lose to a 160-bit literal stream (163 bits). The next regular report costs four extra bits under the new rule. The stronger five-word control beats even the literal by three bits and still predicts the next regular word incorrectly. The data cannot distinguish a correlated mistake from a productive innovation without a source assumption.

| Discovery order, following 300 teaching rows | Literal tail bits | Byte context | Shared rules | Frozen rules | Shared / frozen prior hits of 480 |
|---|---:|---:|---:|---:|---:|
| French spelling | 46148 | 35974 | 8884 | 8888 | 392 / 392 |
| French sound | 39646 | 30212 | 8350 | 8358 | 353 / 353 |
| Latin | 41430 | 28938 | 7817 | 7984 | 313 / 313 |
| Polish | 52264 | 38732 | 9277 | 9283 | 212 / 212 |

The shared code passed the tail compression criterion. All modes reconstructed ordered rows, variants and citations; no discovery tail copies. The literal controls lack a direct stem-copy primitive. The gain does **not** isolate class selection. The adaptive code saved 4/8/167/6 bits vs frozen with the same aggregate top-one hit counts, not proven identical predictions. Class tags are paid for, not free predictive information. Tail lengths include the citations and 510/484/480/498 finite spellings respectively. The implementation retained 380 rows for duplicate detection, 23,961/21,658/22,164/27,936 UTF-8 bytes of form payload, not total heap. `codec.py`, `compress.py`, `evidence_code.py` occupied 16,122/6,880/6,890 source bytes at the run, including instrumentation. Decoder cost is not part of the message. One-stem edits are not a universal theory of internal change.

## 3. Truth, support and action diverged

[Complete measured comparison](https://github.com/gold-silver-copper/flexion/pull/193#issuecomment-7783273574) · [freeze](https://github.com/gold-silver-copper/flexion/pull/193#issuecomment-7782774868) · [action diagnostic](https://github.com/gold-silver-copper/flexion/pull/193#issuecomment-7783273158).

The old unrelated donors all lacked a linking witness. Here a false report is the highest-ranked wrong E-supported alternative for the source slot if one exists, otherwise an explicitly unsupported fallback. The intervention author excludes every legitimate variant of the source. No target selects the alternative. This is deliberately adversarial: the false forms are not a random sample of human errors, and the menu itself is a function of the observed string. Presence of E is not probability, and here it need not agree with support under a different model.

| Track | True linked /480 | False linked /480 | Validity Brier, posterior vs badge | Noisy minus badge, triple pp [95%] | Clean unique breaks /4800 |
|---|---:|---:|---:|---:|---:|
| French spelling | 474 | 476 | .1167 vs .1875 | −8.13 [−15.76, −1.48] | 566 |
| French sound | 465 | 194 | .1986 vs .1875 | −19.38 [−28.20, −10.66] | 941 |
| Latin | 472 | 397 | .0831 vs .1875 | −7.38 [−12.25, −2.99] | 201 |
| Polish | 467 | 480 | .2333 vs .1875 | −29.88 [−37.64, −21.88] | 1565 |

No track qualified. Truth and support cross except that the Polish false-unlinked stratum is empty. Scores use the declared 3:1:1:3 mixture. The unit of uncertainty is a family, not a weight, target or overlapping triple. Each track has 80 families × 30 unique questions and 60 triples per condition. Two badges multiply clean observations, **not** independent units. Source validity is scored once per report. The reversed badge mixture worsened the badge Brier to .4375; the model reached .1422/.2209/.1645/.3683. Changing priors changes the decision problem.

### Delete the new ranker but keep its belief

B follows the badge when choosing between Full with a report and Full without it. N ranks the same union by the new model's target mass. V switches between the two Full orders at posterior report validity 1/2. V is a post-result diagnostic, not an eligible replacement. Neither it nor either oracle is the primary challenger.

| Weighted complete requests /38,400 units | Ignore | B | V | N | Perfect validity | Best route per report | V − B pp [95%] |
|---|---:|---:|---:|---:|---:|---:|---:|
| French spelling | 36504 | 33123 | 35529 | 30002 | 36848 | 36848 | +6.27 [4.04, 8.17] |
| French sound | 34368 | 32040 | 31895 | 24597 | 35396 | 35396 | −0.38 [−3.16, 2.45] |
| Latin | 33600 | 32648 | 33276 | 29814 | 35104 | 35232 | +1.64 [1.06, 2.15] |
| Polish | 35520 | 32424 | 28210 | 20952 | 36960 | 36960 | −10.97 [−15.92, −6.09] |

V gained over B where validity Brier improved but still lost to ignoring in every weighted track. Even among linked false reports V fixed/broke 3384/720, 786/1884, 450/108 and 2136/5550 weighted requests respectively. N lost another 14.39/19.01/9.02/18.90 points against V. **When both Full routes already agreed**, no validity estimate could change the choice between them. N nevertheless fixed/broke 27/1478, 0/2280, 33/542 and 112/1880 weighted cells there. These are overrides, not evidence of a superior trust policy. Both scores and order matter. No claim of additive causal decomposition across changed estimators.

Why not trust a 75%-reliable report? Under the specified mixture let G be the net benefit of trusting a true report, H the net cost of trusting a false one. The population contrast `pG − (1−p)H` changes sign at `H/(G+H)` for positive G and H. With the same 4,800 requests per truth stratum:

| Track | G | H | Mix crossover | True Full hits / reachable (cells; triples) | False Full hits / reachable (cells; triples) |
|---|---:|---:|---:|---|---|
| French spelling | 86 | 3639 | 97.69% | 2351/2386; 4649/4748 | 1168/2370; 924/4692 |
| French sound | 257 | 3099 | 92.34% | 2317/2351; 4553/4643 | 1310/2300; 1197/4506 |
| Latin | 376 | 2080 | 84.69% | 2332/2368; 4576/4656 | 1288/2360; 2120/4608 |
| Polish | 360 | 4176 | 92.06% | 2400/2400; 4800/4800 | 273/2370; 264/4740 |

The second count minus the first is ranking headroom, not a promised gain. The crossovers describe mixing these particular distributions with constant conditional route utility; **do not use them as calibrated per-report thresholds**. On Latin even an oracle that trusts exactly the genuine reports lost 128 weighted triples against the route oracle. A true clue can damage prediction. A source can also be wrong without changing which answer wins.

### Ask, abstain, preserve ambiguity

The fixed alternate question gave 4662/4557/4576/4800 complete hits per 4,800 attempts with a genuine reply. Each attempt costs .1 even with no reply, when the original badge decision is retained. The cost of asking exceeds the entire potential improvement over the bare Full control on French spelling, for example. No inference that real customers answer perfectly. At matched 75% coverage (3,600 answers per condition, 1,200 abstentions), the following are **errors**, not gains:

| Track | True high badge B / N | False high badge B / N | N threshold abstentions true / false high |
|---|---:|---:|---:|
| French spelling | 105 / 476 | 2891 / 687 | 235 / 299 |
| French sound | 192 / 600 | 2704 / 660 | 89 / 60 |
| Latin | 173 / 180 | 2017 / 1188 | 816 / 2124 |
| Polish | 0 / 576 | 3401 / 2682 | 1192 / 923 |

The badge caller has constant confidence .75 and answers everything at the 2/3 threshold. Its fixed-coverage order is hash only. N uses the minimum target mass, not a calibrated joint probability. These within-condition coverage budgets are diagnostics, not a policy that can see truth. The [reliability artifact](https://github.com/gold-silver-copper/flexion/actions/runs/49881744099/artifacts/17039336354) includes low badges, all proposal arms, empty strata, ambiguity, costs and headroom. Crediting all acceptable variants differs from predicting the most probable sampled spelling. At class probabilities .6 and .4, a first class with variants {a,b} can make c from the second class most likely as a single sampled string (.4 vs .3 each), while a is acceptable with probability .6. Even correct marginal modes can form a joint response with zero probability. Both failure mechanisms have executable counterexamples, not a measured allocation of blame.

## 4. Changed consumer: a spelling has no known owner

[Prospective protocol](README.md) · [hosted check](https://github.com/gold-silver-copper/flexion/actions/runs/49883937583). A fresh author requested an observation belonging to either of two citations and the ability to resolve or retract it. A second author implemented the caller against only the callback contract. All frozen adapters retained the two conditional branches for one report. The new session owns a count per (literal spelling, owner) and one active slot, sorts occurrences and calls the original projection once per candidate. It has no model state. Replaying 343 three-edit histories compared 2,058 branches with cold reconstruction, including 516 accepted and 513 rejected edits. Single-source adapters resume working after retracting the extra report. The Rust bridge takes one observation, **not** a restriction of the public `Known` API.

| Binding or operation | What actually worked | Boundary that remains |
|---|---|---|
| Generate | Whole-paradigm templates and multi-hole joins synthesize changes, MDL applies one-span programs, noisy inference mixes class and transfer outcomes | Bounded searches and residual mass; no guarantee of finding an accepted form |
| Verify an arbitrary hypothesis | Candidate-local analogy and incidence counts can score without knowing the alternatives; joins and templates also score but consult derivations | A score is not an exhaustive membership predicate. On four possible truths in two invented panels, open joins included four, templates and codec three each, the grammar bridge two. Menu tests are separate. |
| Invert | On two supplied citations, keep both hypothetical branches. The [previous exact glossary](../transfer/reverse.md) uses a supplied closed lexicon with row identity. | Neither a probability of ownership nor free open inversion. A forward ordering survives adding any citation-specific score offset; a reverse order need not. Keep the index and charge scans. |
| Explain and edit | The noisy interface alone among the tested projections retained joint same-slot reports and badges. Changing provenance, not just spelling, changes the posterior. | The new caller declares repeats to be distinct originals. It cannot represent shared lineage or mixed owner assignments, only the two all-unresolved-to-one-owner branches. Unicode occurrence identity is literal. The source menu and fallback prior slot are caller policy. |

**Smallest missing distinction:** two independent originals with the same spelling versus one copied twice. Their surface counts agree. A credibility query can separate them. The model already accepts shared IDs; the new session does not. Its multi-report support therefore costs lineage assumptions, not just an extra method. Sharing the wrong spelling across corrupt lineages is also not the same as sharing a latent validity flag. Under exclusively shared errors three distinct spellings with only singleton valid sets are impossible, not merely small likelihood. A legitimate two-variant class can make those same three reports possible.

## 5. Dispositions, deletion and accounting

[75-row inventory](../lab/baseline.md) · [refreshed outside consumer](https://github.com/gold-silver-copper/flexion/actions/runs/49872329083/artifacts/17035691037). All 75 generated language/POS contracts passed on invented probes in wave one. The table includes closed classes and positions with no new accuracy estimate. No shipped module changed. The following apply across waves: all languages keep the incumbent; only the marked discovery tracks have comparative evidence in waves 2–3. Toy-world results transfer as design constraints, not accuracy measurements.

| Language | Caller pressure to preserve | Comparative disposition |
|---|---|---|
| Ancient Greek | Accent, missing marks, 489-cell verb | No new accuracy; preserve construction and ambiguity |
| English | Identity vs absence | Preserve simple caller and explicit gaps |
| Finnish | Gradation and nominal variants | No trained reliability claim; retain alternative forms |
| French | Spelling vs sound | Posterior route helps vs badge only on spelling; keep both tracks separate |
| German | Casing and separable prefixes | Do not fold occurrence identity into spelling equality |
| Italian | High-baseline participles | No measured headroom in the historical participle row; no added policy |
| Latin | Principal parts and quantity | Better validity forecast, worse ranking; preserve existing reading choice |
| Polish | Source-driven alternation | Strong genuine gains; largest noisy harm under the intervention |
| Russian | Stress vs folded keys | Keep matching and attribution separate |
| Sanskrit | Augment and combining marks | Retain ordered original testimony |
| Spanish | Accent and determiner coverage | Preserve normalization and typed cells |
| Turkish | 928-cell verb and long paradigms | Judge whole requests, not just marginal cells |

- **Deletion:** a proposed menu can be checked against the minimal empty intersections without enumerating action policies; finding the smallest menu still requires solving a hitting-set problem. Do not drop repeated-source identity or replace candidate construction by ranking. Removing the noisy ranker preserved a useful diagnostic belief but failed to beat ignore; the code did not earn a shipping dependency. No compression result justifies deleting the exception, observation channel or reverse index.
- **Correctness:** the checks covered cold replay in reverse order, frozen tree identities, hidden-label and position mutations, code round trips, enumeration of assignments and validity regimes, rejected ID reuse and a counterexample to marginal decisions. The [diagnostic replay](https://github.com/gold-silver-copper/flexion/actions/runs/49885659286) matched the earlier badge and noisy aggregate hits, not a proof of identical per-item predictions. A separate paired grader checked dimensional consistency. The changed application is not a production editor or an independent transfer sample.
- **Execution:** per track, the primary harness uses three excluded grammar fits, twelve source-isolated projections with separate fits, and 9,600 posterior calls. Across tracks the class-hypothesis counts per track range from 14,160 to 49,944, the join pattern attempts from 56,071 to 181,954 and template derivations from 1,181,280 to 1,475,200. Different units; neither speed nor peak memory claims. The selector, constructors, caches, cue menu and family grouping must all be paid for. The later action diagnostic repeats the frozen path; it does not add independent data.
- **Research:** three bounded waves, including two independent initial critics, a pre-score review, two inventors who exchanged counterexamples before implementation, a coding critic, independent grader, likelihood challenger, wiring review, a fresh task designer, caller author, decision critic and final integrated reviewer. The codec exceeded its approximate implementation budget (over 400 source lines including specification). The first [synthetic reliability job](https://github.com/gold-silver-copper/flexion/actions/runs/49881378866) exposed a zero-support case before development scoring. Seven specialized hosted runs including the matrix refresh and failed synthetic job, separate from workspace CI. No extra spending, persistent infrastructure, new data or previous confirmation reuse.

**Strongest objection:** the wrong-report generator is an adversary built from the same sort of analogies that guide prediction. Conditional costs can be very different for naturally occurring mistakes. The equal mixture and fallible badges are designed, not estimated. These observations rule out the proposed replacement on this protocol, not useful probabilistic reasoning.

**Next discriminating test:** on invented families first, vary the relative cost of a wrong whole answer, request and abstention independently of the error source. Supply an independently specified utility matrix and compare the expected gain from changing the decision with a validity-only threshold. Check whether a small statistic for *consequences* can replace full target reranking, including the variant and joint counterexamples. Any subsequent fresh empirical confirmation needs separate approval and unexposed material.
