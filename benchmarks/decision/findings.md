# The value of changing your mind · Campaign findings

**Decision: keep the production Flexion grammar unchanged (`crates/` and `languages/` untouched). Do not deploy any learned consequence layer (`conseq_3d`, `conseq_1d`, `train_table`), joint Bayes reranker (`joint_coherent`, `joint_marginal`), robust ambiguity wrapper (`robust_*`), or Dirichlet post-calibrator into Flexion.**

Baseline `4fe51a99` through Waves 1–3 (`PR #196`, `PR #197`, `PR #198`). All builds, tests, finite-world enumerations, synthetic sweeps, exposed discovery evaluations, changed-use probes, and 12-language × 75-POS matrix refreshes ran exclusively on standard GitHub-hosted Linux Actions (`if: github.event.repository.private == false`). Zero local Flexion execution, zero extra spending, zero new data acquisition, zero sealed evaluation, and zero reuse of the consumed confirmation cohort.

- Wave 1 protocol & proofs: [README.md](README.md) · run [49934209028](https://github.com/gold-silver-copper/flexion/actions/runs/49934209028) (`foundations-c89e81fdf0afa7444c3dee963deb01f9d3603029-1`)
- Wave 2 protocol & competition: [competition.md](competition.md) · run [49938659298](https://github.com/gold-silver-copper/flexion/actions/runs/49938659298) (`competition-51c5b0639e2818165efb3f7c5493cb6e4ab0652a-1`)
- Wave 3 changed use & matrix refresh: [changed_use.md](changed_use.md) · run [49941611129](https://github.com/gold-silver-copper/flexion/actions/runs/49941611129) (`changed-use-36fd8997ddda7c74ec61f1637f83c676a43708e5-1`)

---

## 1. Answer to the central conjecture and its rival

> **Conjecture:** for a particular user decision, predicting the consequences of changing an answer can require much less information than predicting the correct paradigm.
> **Rival:** a sufficiently expressive joint model of morphology and evidence, combined with an explicit loss function, makes a separate learned decision mechanism unnecessary.

Both claims are **sharply bounded rather than universally true**, and the campaign pins down the exact boundary where each wins and breaks:

1. **When consequence reduction is exact (Wave 1):** For finite worlds $W$ ($|W| = m$), incumbent $a_0$, and loss $L$, exact relative values $\Delta(a \mid h) = \mathbb{E}[L(a_0, w) - L(a, w) \mid h]$ depend on the posterior exclusively through $r_{\text{exact}} = \operatorname{rank}[D; \mathbf{1}^\top] - 1$ linear coordinates (where $D_{aw} = L(a_0, w) - L(a, w)$). Winning-action linear sufficiency $r_{\text{act,lin}}$ can be strictly smaller ($r_{\text{exact}} = 2 > r_{\text{act,lin}} = 1 > \text{1 bit nonlinear}$ in the dominated-action witness). For binary `(y0, y1)` choices without mixes: forced symmetric choice needs 1D $\Delta = r - b$; adding abstention needs 2D $(e_0, e_1)$; a single fixed break penalty $\lambda$ still needs 2D $(e_0, e_1 + \lambda b)$; **varying** break penalties across contracts (B $\to$ C) needs 3D `(R, B, N, C)`.
2. **When consequence reduction breaks (Waves 1 & 3):**
   - *New cost outside $\operatorname{row}[M; \mathbf{1}^\top]$:* Even knowing the **full 3-action expected loss vector of Application B** `(4.5, 1.75, 1.0)` fails to separate Application C (`abstain` vs `trust` on `P=(0.75,0.10,0.15,0)` vs `Q=(0.55,0,0.35,0.10)`). Worse, in Wave 3's blind changed application (**Application D**), introducing `escalate_gap`, `escalate_identity`, and a `15`-cost lemma-on-GAP penalty breaks even 3D `(R, B, N, C)`: `{GAP}`, `{citation}`, and `{third_form}` all collapse to `N = (0, 0, 1, 0)` yet demand three distinct Publish actions (`escalate_gap`, `escalate_identity`, `abstain`). A finite refinement of `N` into `{N_gap, N_id, N_other}` plus the lemma-on-GAP-only event restores exact sufficiency without full paradigm inference.
   - *Sequential observations (POMDP coupling):* Static sufficiency fails for a future question $Y$ whenever $\operatorname{diag}(\ell_y) K_D \not\subseteq K_D$. In our minimal 3-world witness, two histories share static $\Delta = 0$ yet flip branch winners after $Y$ with EVSIs `1/4` vs `1/8` (`ask:Q` vs `ignore` at cost `3/16`).
   - *Log unidentifiability:* Ordinary user logs (even randomized) identify only marginals $(m_0, m_1)$, leaving break mass $p_B$ Fréchet-bounded $[\max(0, m_0 - m_1), \min(m_0, 1 - m_1)]$. On Application C (`m0=0.6, m1=0.8, true pB=0`), Fréchet minimax regret incurs `2.0` vs `1.0` true joint loss.
3. **Why the rival joint model failed empirically on real languages (Wave 2):** On the four exposed discovery tracks, suffix-signature fragmentation and misspecification of the diffuse corruption channel left `joint_coherent` and `joint_marginal` severely miscalibrated on whole-request outcomes (RBNC Brier `0.265–0.637`, NLL `0.469–1.607`) and 2×–4× worse in realized Application B loss (`0.632–1.092`) than 24-leaf `conseq_3d` (`0.195–0.662`) or even unchanged `ignore` (`0.247–0.625`). On the real `dar` flat grammar (`lab_challenge`), even an ideal slot-3 ask lowers Application A loss from `3/10` (`keep_both`) to `1/5`, yet routing the slot-3 reply through the real grammar raises loss to `6/5` (`4×` worse than static `keep_both`).
4. **Why direct consequence learning STILL did not earn deployment (Wave 2 + Final Critic):** **0 of 9 deployable arms passed the pre-locked screening gate** on Application B or Application A.

---

## 2. Wave 1 · Exact finite-world bounds & real grammar check

Every finite-world decision was verified in exact rational `Fraction` arithmetic against an independent brute-force visible-history policy-tree enumerator (`reference.py`, zero shared posterior/Bellman/rank code).

- **Linear vs winning-action vs universal bounds:** Dominated-action 3-world witness confirmed $r_{\text{exact}} = 2$, $r_{\text{act,lin}} = 1$, universal `2` codes (`1` bit); 3-way singleton mode confirmed $r_{\text{exact}} = r_{\text{act,lin}} = 2$, universal `3` codes (`2` bits). Equal-output deletion ($d_a = 0$) failed under provenance surcharge (`-1/4`), top-2 list (`1`), and later distinguishing clue (`0` vs `1/2`).
- **Independently authored application contracts (Wave 1A `c6c31518`):** Interactive Dictionary Editor (A), Batch Lexicon Publisher (B), Conservative Asymmetric-Break Publisher (C), and High-Recall Autocomplete (C′). Exact algebra revealed a dominance relation between B and C when `abstain` is legal ($20b + 5n \le 2(10b + 5n)$), with divergence occurring on `B: abstain → C: ignore` (`p0=7/10`), `B: abstain → C: trust` (`(R,B,N)=(3/4,0,1/4)`), and forced `{ignore, trust}` `B: trust → C: ignore` (`(p0,p1)=(1/4,3/5)`).
- **Adversarial finite worlds & negative controls:** All passed — same $P(\text{valid})=1/2$ with opposite optimal actions (`trust` vs `ignore`); same action with $P(\text{valid}) \in \{1/2, 1\}$; valid minority (`1/4`) breaking incumbent + plausible wrong majority (`3/4`) repairing it; equal cell marginals (`9/20, 7/20`) with opposite joint modes (`00` vs `10`); legitimate variants without mass splitting; impossible marginal assembly `000` (mix cost `7` in B); 3-bit nuisance clue (EVSI `0`); XOR complementary questions (budget-1 loss `1/2` vs budget-2 loss `1/4`); copied (`3/7`) vs independent (`9/13`); random (`1/2`) vs selective (`3/4`) silence; wrong-slot (`1/4`); correction (`0`); audit retraction (`3/4 → 1/2`); unresolved ownership adaptive impossibility (`1/2` across all 24 trees even at cost 0); free-observation monotonicity diagnostics (forced update `1/2`, miscalibrated `3/4`, denominator bug `1`); and rejection of all 3 planted false victories (leaking oracle, always-abstain cheat, free-silence cheat `7/16` vs honest `1/2`).
- **Real flat grammar (`lab_challenge`) on matched `dar` pairs:** Both `supported_dari` and `unsupported_daro` achieved `1/2` for bare and supplied (`same_top1=False`); Application A static optimum was `keep_both` (`3/10`), ideal slot-3 ask `1/5`, real-grammar slot-3 ask `6/5`; B optimum `abstain` (`1`), C optimum `abstain` (`2`).

---

## 3. Wave 2 · Competing mechanisms (Arena I invented & Arena II exposed discovery)

### Pre-locked screening gate verdict (`grade.evaluate_gate`, run `49938659298`)

- **Application B ($\ge 0.05$ reduction vs strongest unchanged control, 95% family CI $< 0$, `without_strongest < 0`, $\ge 2$ distinct languages, no clean regression):** **0 arms passed.** Only 8-cell `train_table` cleared the per-track bar in one language (`Latin`), and every arm triggered `clean_regression=True`.
- **Application A ($\ge 0.02$ reduction, same criteria):** **0 arms passed.** Only `conseq_3d` cleared a CI $< 0$ on `PoliMorf` (`-0.0358 [-0.0776, -0.0019]`), one language only, with `clean_regression=True`.
- **Locked B $\to$ C cost-transfer check:** Failed on `PoliMorf` (`conseq_1d` B-trained `0.3458` and C-refit `conseq_1d_C` `0.3438` beat zero-shot `conseq_3d` `0.3565`).

### Arena II · Authorized exposed discovery tracks (weighted channel, mean realized caller loss)

All numbers below are **exposed development measurements** (80 families/track, exact `REPLAY_ANCHOR` verified on all 4 tracks, 2,000 paired whole-family bootstrap resamples, `aligned_bundles=False` so realized mix surcharge is 0). Lower is better.

#### Application B (review-units) · calibrated badge (`weighted`) & inverted badge (`reversed`)

| Track | `ignore` | `badge` | `train_table` | `conseq_1d` | `conseq_3d` | `joint_coh` | `robust_mmr` | `oracle_req` | `conseq_3d` vs `ignore` [95% CI] | `reversed`: `ignore` / `conseq_3d` / `joint_coh` / `rob_maximin` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| Vlexique | 0.2469 | 1.1609 | 0.2167 | 0.2542 | **0.1946** | 0.6321 | 0.5301 | 0.0404 | -0.0523 [-0.1471, +0.0238] | 0.2469 / **0.1946** / 0.6663 / 0.7146 |
| Vlexique-phon | **0.5250** | 1.2316 | 0.6414 | 0.5969 | 0.6616 | 0.9432 | 0.8730 | 0.0782 | +0.1366 (regressed; OOF shift +17.9pp) | **0.5250** / 0.9215 / 1.0923 / 0.7534 |
| LatInfLexi | 0.6250 | 1.0323 | 0.5190 | 0.6250 | **0.4658** | 0.6373 | 0.7664 | 0.0825 | -0.1592 [-0.3584, +0.0224] | **0.6250** / 0.7423 / 0.9116 / 0.8062 |
| PoliMorf | 0.3750 | 1.3219 | 0.3573 | 0.3448 | **0.2891** | 1.0922 | 0.9196 | 0.0375 | -0.0859 [-0.1956, +0.0031] | 0.3750 / **0.2874** / 1.8484 / 1.0163 |

#### Applications C, A, C′, calibration, selective 75% risk, open construction & no-clue

| Track | C: `ignore` / `1d` / `1d_C` / `3d` / `j_coh` | A: `ignore` / `badge` / `table` / `3d` / `j_evsi` / `fix_q` | C′: `best_unch` / `table` / `3d` | RBNC NLL: `table` / `3d` / `dirich` / `j_coh` / `j_marg` | 75% sel err: `badge` / `3d` / `j_coh` | Open reach vs fixed (B loss) | Bare no-clue B: `ignore` vs `j_coh` |
|---|---|---|---|---|---|---|---|
| Vlexique | 0.2469 / 0.3063 / 0.3063 / 0.2221 / 1.1260 | 0.0988 / 0.1596 / 0.0939 / 0.0811 / 0.3147 / 0.2575 | 0.0494 / 0.0421 / 0.0415 | 0.251 / **0.228** / 0.252 / 1.182 / 1.648 | 0.136 / 0.015 / 0.089 | 0.9600 vs 0.9596 (0.785) | **0.247** vs 0.350 |
| Vlexique-phon | 0.5250 / 0.7044 / 0.6180 / 0.5890 / 1.5497 | 0.2100 / 0.2289 / 0.2086 / 0.2297 / 0.4704 / 0.3013 | 0.0957 / 0.0883 / 0.0888 | 0.439 / **0.422** / 0.815 / 1.607 / 2.225 | 0.168 / 0.069 / 0.153 | 0.9257 vs 0.9218 (1.525) | **0.525** vs 0.709 |
| LatInfLexi | 0.6250 / 0.6250 / 0.6250 / 0.6119 / 0.6854 | 0.2500 / 0.2208 / 0.2077 / 0.2087 / 0.2489 / 0.3000 | 0.0960 / 0.0910 / 0.0910 | 0.387 / **0.362** / 0.613 / 0.469 / 0.712 | 0.151 / 0.051 / **0.047** | 0.9175 vs 0.9175 (0.713) | **0.625** vs 0.775 |
| PoliMorf | 0.3750 / 0.3458 / **0.3438** / 0.3565 / 1.8305 | 0.1500 / 0.1697 / 0.1195 / **0.1142** / 0.4009 / 0.2000 | 0.0611 / 0.0437 / 0.0437 | 0.269 / **0.244** / 0.267 / 1.108 / 2.659 | 0.157 / **0.021** / 0.244 | 0.9625 vs 0.9625 (1.296) | **0.375** vs 0.870 |

Key diagnostics:
- **OOF-to-dev capacity shift explains the `Vlexique-phon` regression:** `oof_ignore_rate = 0.7163` vs `dev_ignore_rate = 0.8950` (**+17.9pp** shift when going from 200-word fold fits to the 300-word dev fit), compared to ≤1.5pp shift on Vlexique, Latin, and Polish.
- **Evaluator leak sensitivity verified on all 4 tracks:** Adding planted `valid_leak` dropped OOF NLL by `-0.054` to `-0.216` (`detected=True` on 4/4).
- **Arena I (controlled invented families, `synthetic.md`):** Confirmed all 5 exchanged counterexamples, singleton robust identity (`Arm 4 == Arm 3b`), and bundle mix detection (`coherent_mix_prob=0.2296` vs `marginal=0.0`). On `calibrated_75_25` B, `conseq_3d` (`0.8562`) beat `train_table` (`0.9646`), `joint_coherent` (`0.9969`), and `ignore` (`2.1250`). Even in Arena I, `joint_coherent` was slightly misspecified against the deterministic wrong-report mechanism (scoring `2.1412` on `high_acc_90` C vs constant `abstain=2.0`, and beaten by constant `trust=0.7875` on `high_acc_90` B and `fixed_question_sil0=0.2000` on A), while `robust_*` on `low_acc_25` / `inverted_badge` B collapsed to constant `abstain=1.0000`.

---

## 4. Wave 3 · Changed customer (R2 — Application D) & 12-language matrix refresh

Hard-freeze assertions verified all 7 Wave 2 / production git object hashes before running `desk.py` and refreshing `benchmarks/lab/matrix.py` (`49941611129`, 19m32s). Production dependency isolation confirmed `rig`/`bevy` absent from Flexion.

### Application D capability grades (K1–K15)

| Capability | Grade | Executed finding (no frozen kernel edits) |
|---|---|---|
| K1 Mode switch, no refit (S1) | **workaround** | Works mechanically on static Rust grammar (`Review: abstain → Publish: escalate_gap`, round-trip identical); Bayes-optimal switch is **impossible** from frozen 4-class RBNC or frozen `noisy.Model`. |
| K2 Gap vs identity, typed (S2) | **worked** | `table_cells_top1`/`best_candidate` preserve `Option<String>`; planted `Grammar::best` fallback caught (`15` vs `0`); 166 identity cells observed across 75 POS. |
| K3 Gap scope table vs isolated | **workaround** | Requires two separate calls (`table_cells_top1` + `candidates`) and caller comparison; 0 divergences on the 75 synthetic probes. |
| K4 Gap vs identity, erased | **worked** | Exact typed vs `&dyn Inflect` parity across all 75 POS (225 history checks; `Analyze: Inflect`). |
| K5 Attested vs predicted provenance | **workaround** | `Known` takes plain `(usize, &str)`; requires a caller-owned provenance ledger (**counted as architecture**). |
| K6 Arrival order of reports | **impossible at this boundary** | Frozen `owner.Session._spellings()` returns `sorted(...)`, erasing arrival order. |
| K7 Multiplicity preserved | **worked** | Repeated occurrences preserved by `Session` and verified in S5/S7. |
| K8 Calibrated probability under `Known` | **impossible at this boundary** | Disclaimed by `crates/flexion/README.md`; raw `Candidate::Display` still prints `%` under `Known`, requiring caller `%`-stripping and guarded `Ordinal` accessors (S4). |
| K9 Unresolved ownership fan-out | **worked** | `Session` fans `'?'` to all branches; Publish single-commit block implemented in caller Publish interpreter. |
| K10 Resolve/retract fresh equivalence | **worked** | Resolve equals fresh single-owner session; retract restores exact initial digest and both-mode decisions (S5). |
| K11 Hostile edits rejected unchanged | **worked** | All 9/9 hostile edits rejected with bit-identical `evidence_digest` (S6). |
| K12 Cross-grammar & OOB cell rejection | **workaround** | Raw `&dyn Inflect` returns `None`/`[]` for OOB cells across **75/75 POS** (`oob_all_none=True`), indistinguishable post-hoc from a real gap; caller preflight against `g.cells()` and `grammar_id` is mandatory. |
| K13 Optional-mark raw + folded | **impossible at this boundary** (for `ё`/`е`) | Live `russian/noun` check found `Analyze::key("ёлка") != Analyze::key("елка")` (`keys_match=False`); `Analyze::key` folds stress marks (`вода́`/`вода`) but not `ё→е`. |
| K14 Typed/erased parity & order | **worked** | All 75/75 POS passed parity, request-order permutation, repeats, and score `to_bits()` equality (2,592 multi-candidate cells). |
| K15 `publish_flagged` & escalations | **workaround** | Requires a caller-side **second decision interpreter (architecture)**; `publish_flagged` reprices from RBNC, while `escalate_gap`/`escalate_identity`/15-cost GAP-fallback cannot be recovered from frozen RBNC or `noisy.Model`. |

No capability previously supported by Applications A, B, C, or C′ became impossible; every Wave 1–2 test continues to pass unchanged.

### All 12 shipped languages × 75 POS disposition (`matrix.md` + `desk.md`, run `49941611129`)

Historical held-out percentages are carried unchanged from `benchmarks/lab/baseline.md`; synthetic matrix checks verify contract preservation, never language accuracy; exposed development numbers apply only to French, Latin, and Polish.

| Language | Generated POS (75 total) | Matrix & Desk status | Decision-value disposition |
|---|---|---|---|
| Ancient Greek | adjective, noun, numeral, pronoun, proper_noun, verb (6) | 6/6 pass (489-cell verb, 24 variants) | No dev scoring; keep static grammar, `Option<String>` gaps, and batch `table_cells_top1` |
| English | adjective, adverb, noun, proper_noun, verb (5) | 5/5 pass (identity-heavy; `must` verified) | Keep simple typed/erased caller; enforce OOB preflight before treating `None` as gap |
| Finnish | adjective, adverb, noun, numeral, postposition, pronoun, proper_noun, verb (8) | 8/8 pass (168-cell noun, 42 variants) | No dev scoring; preserve multi-variant `also` lists without mass splitting |
| French | adjective, adverb, determiner, noun, participle, verb (6) | 6/6 pass | Exposed dev (`Vlexique`, `Vlexique-phon`): keep incumbent; phon +17.9pp OOF shift broke `conseq_3d`; C′ table/3D improved `-0.0074` on phon |
| German | adjective, determiner, noun, numeral, proper_noun, verb (6) | 6/6 pass (147-cell adj, separable prefixes) | No dev scoring; preserve raw surface & occurrence identity |
| Italian | adjective, adverb, determiner, noun, participle, verb (6) | 6/6 pass (high-baseline participle 100%) | Preserve high-baseline control; no decision wrapper justified |
| Latin | adjective, adverb, noun, numeral, pronoun, proper_noun, verb (7) | 7/7 pass (154-cell verb) | Exposed dev (`LatInfLexi`): `train_table` only arm clearing B point/CI bar, `conseq_3d` `-0.159` crossed 0; keep incumbent |
| Polish | adjective, adverb, noun, numeral, pronoun, proper_noun, verb (7) | 7/7 pass | Exposed dev (`PoliMorf`): `conseq_3d` best on A (`-0.0358`, CI `<0`) & C′ (`-0.0174`), failed B CI & B→C check vs `conseq_1d`; keep incumbent |
| Russian | adjective, adverb, noun, numeral, pronoun, proper_noun, verb (7) | 7/7 pass | Live `russian/noun` confirmed `Analyze::key` does NOT fold `ё→е`; keep raw testimony separate |
| Sanskrit | adjective, noun, numeral, pronoun, proper_noun, verb (6) | 6/6 pass (170-cell verb, 17 variants) | No dev scoring; retain ordered raw testimony and combining marks |
| Spanish | adjective, adverb, determiner, noun, verb (5) | 5/5 pass | Preserve normalization, typed `Cell`, and closed-class determiner contract |
| Turkish | adjective, noun, numeral, pronoun, proper_noun, verb (6) | 6/6 pass (928-cell verb) | No dev scoring; enforce whole-request coherence and batch `table_cells_top1` |

---

## 5. Deletion pass, correctness pass & revisiting losing counterexamples

Audited independently by Final Critic `550fca2e` (Claude Opus 5.5):

- **What we can delete:**
  - `fit_dirichlet_calibration` / `apply_dirichlet` — worsened RBNC NLL on **4/4 tracks** (`+0.023` to `+0.393`), driven by `log(1e-9)` on structural zeros `d == 0`.
  - `Profiles` open crossed construction on these tracks — added ≤0.4pp reach (`0.0pp` on Latin/Polish) while generating 7,300–38,168 raw pairs and raising B loss to `0.713–1.525`.
  - `badge`-only routing (`1.03–1.32` B loss; `2.21–3.59` reversed), `joint_marginal` (strictly dominated by `joint_coherent` on calibration across all 4 tracks; zero mix mass by construction), `robust_dominance` (identical to `robust_minimax_regret` on every B/C/`forced_B` row), and `conseq_1d` as a transferable policy (fails abstention and C transfer).
  - Unused `op` parameter removed from `desk.py`.
- **What remains strictly necessary:**
  - Flexion's static grammar and `Option<String>` gap semantics (`table_cells_top1` / `best_candidate`), separate `bare` and `supplied` projections (no-clue contract), and a caller-side preflight ledger (`cell < g.cells()`, grammar ID, raw provenance, `Ordinal` score guard).
  - For B↔C↔A↔C′ transfer without retraining: a 3D `(R, B, N, C)` outcome statistic (minimum 8-cell `train_table`, 32 numbers). For Application D: a finite refinement of `N` into `{N_gap, N_id, N_other}` plus the lemma-on-GAP-only event (full world-atom inference over `Strings ∪ {GAP}` is sufficient, not strictly necessary).
- **Losing designs' strongest counterexamples revisited:**
  - *`joint_coherent` / EVSI:* Strongest on Arena I `high_acc_90` (`0.826` B, `0.211` A EVSI) and mix bundles (`0.230`), yet even there beaten by constant `trust` (`0.788` B) and `fixed_question_sil0` (`0.200` A) and slightly misspecified on C (`2.141 > 2.0`). Loss stands.
  - *`robust_*`:* Strongest on Arena I `low_acc_25` / `inverted_badge` B (`1.000`, equal to constant `abstain`) and `Vlexique-phon` reversed (`0.753 < 0.922` `conseq_3d`, still worse than `ignore` `0.525`). Loss stands.
  - *`conseq_1d`:* Did beat `conseq_3d` on `PoliMorf C` (`0.3458` vs `0.3565`) and `Vlexique-phon B`/`forced_B` (`0.5969` vs `0.6616`/`0.6240`), refuting any claim that 3D dominates 1D everywhere on real data.
  - *8-cell `train_table`:* Beat 24-leaf `conseq_3d` on `Vlexique-phon` (B, A, C′, `forced_B`) and `LatInfLexi` A, and was the **only** arm clearing the B bar in any language (`Latin`) with ≤32 numbers.

---

## 6. Strongest objection, uncertainty & next decisive experiment

- **Strongest objection to leaving production Flexion unchanged:** At the erased `&dyn Inflect` boundary, out-of-range cell indices return `None`/`[]` identically to real linguistic gaps across all 75/75 shipped POS (where mistaking a gap for identity costs `15` under Application D), forcing every caller to build its own preflight bounds ledger; additionally, `Candidate::Display` prints `%` even under non-empty `Known` despite README disclaiming conditioned calibration, and `Analyze::key` on Russian does not fold `ё→е`.
- **Remaining uncertainty:** On Vlexique, Latin, and Polish, `conseq_3d` and `train_table` showed sizable point reductions on B (`-0.052` to `-0.159` review-units) whose 80-family 95% CIs barely crossed zero (`+0.003` to `+0.024`), while `Vlexique-phon` suffered a +17.9pp OOF-to-dev capacity shift at 200 vs 300 teaching words. Additionally, no learned model yet produces calibrated GAP/identity beliefs for Application D.
- **Next experiment most likely to reverse this conclusion:** Re-evaluate **only `train_table` (8 cells) and `conseq_3d`** using full-size family-level cross-fitting across all 380 exposed families (eliminating the 200-vs-300 OOF capacity shift, zero new data) under the same locked gate, plus a pre-declared secondary refined partition `(R, B, N_gap, N_id, N_other)`. If both CIs clear zero in two distinct languages with zero clean regression, that would justify requesting separate approval for fresh unexposed confirmation of a minimal caller-side consequence table (still leaving `crates/flexion` unchanged, except possibly an explicit checked-index API on `Inflect`).

---

## 7. Campaign accounting

- **Hosted Actions runs (all standard public `ubuntu-latest`, zero extra spend):**
  - Wave 1 `Decision value foundations`: [49934209028](https://github.com/gold-silver-copper/flexion/actions/runs/49934209028) (pass, 2m12s) + PR #196 CI [49934321197](https://github.com/gold-silver-copper/flexion/actions/runs/49934321197) (pass, 6/6).
  - Wave 2 `Decision value competition`: [49938015273](https://github.com/gold-silver-copper/flexion/actions/runs/49938015273) (1st diagnosed failure: `evidence_census --singles` requires 300-word outer splits; repaired without touching `xtask/`), [49938659298](https://github.com/gold-silver-copper/flexion/actions/runs/49938659298) (pass, 12m52s) + PR #197 CI [49938670722](https://github.com/gold-silver-copper/flexion/actions/runs/49938670722) (pass, 6/6). Superseded pre-cleanup run `49937984219` cancelled.
  - Wave 3 `Decision value changed use and matrix`: [49941611129](https://github.com/gold-silver-copper/flexion/actions/runs/49941611129) (pass, 19m32s) + PR #198 CI.
- **Independent native subscription workers (at most 2 simultaneous, read-only):**
  - Wave 1: `c6c31518` (Claude Opus 5.5, independent application cost specs), `db63ba02` (GPT-6.3 Astra, mathematical sufficiency & finite bounds).
  - Wave 2: `e01236bd` (Claude Opus 5.5, Inventor 2A), `fa8ec0ed` (GPT-6.3 Astra, Inventor 2B), `3a60c1da` (Claude Opus 5.5, pre-score code & leakage auditor).
  - Wave 3: `07731102` (Claude Opus 5.5, blind Fresh Customer R2), `5d537173` (GPT-6.3 Astra, Caller Implementer & boundary analyst), `550fca2e` (Claude Opus 5.5, Final Deletion & Correctness Critic).
- **Zero standing services, zero local Flexion builds/tests/scoring, zero production crate edits.**
