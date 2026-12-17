# Wave 2 · Competing decision mechanisms (locked before scoring)

Baseline: Wave 1 (`benchmarks/decision/README.md`, `foundations.py`, PR #196) on `4fe51a99`.
All computation runs strictly on standard GitHub-hosted Linux Actions (`if: github.event.repository.private == false`). Exposed discovery tracks ONLY (`Vlexique`, `Vlexique-phon`, `LatInfLexi`, `PoliMorf`; 300 teaching / 80 dev families via `pilot.split`, `clues.TRACKS`, `PINS`). No new data, no sealed evaluation, no reuse of the consumed confirmation cohort, no production changes.

## 1. Counterexample exchange (recorded prior to implementation)

Two independent inventors designed competing mechanism families and exchanged falsifying counterexamples before any Wave 2 code was written:

- **Inventor 2A (`e01236bd`, Claude Opus 5.5 — Arms 1 & 2) vs Arm 3 & Arm 4:**
  1. *Misspecified corruption channel vs Arm 3:* `reports()` selects the top-ranked wrong candidate in `support`, so a diffuse menu corruption channel overstates validity at `zrank=0` (posterior 0.878 vs true 0.5625), trusting under forced B at true loss 4.375 while direct consequence learning ignores at 2.81 (regret 1.56/request).
  2. *Over-conservative ambiguity set vs Arm 4:* running minimax regret on the Fréchet marginal set (or a fixed $\varepsilon$-ball treating per-request randomness as mean uncertainty) gives 100% excess loss (2.0 vs 1.0) on Application C when teaching shows $p_B = 0$.
  3. *Preregistered failure of 2A's own 1D arm (`conseq_1d`):* two bins sharing $\Delta_B = 0.5$ flip sign under C (`-0.5` vs `+0.3`); 1D $\Delta_B$ fails C transfer while 3D `(R, B, N, C)` transfers.
  4. *Counterfactual log-unidentifiability:* ordinary user logs (even randomized) identify only marginals $(m_0, m_1)$, leaving break mass $p_B$ only Fréchet-bounded $[\max(0, m_0 - m_1), \min(m_0, 1 - m_1)]$.
- **Inventor 2B (`fa8ec0ed`, GPT-6.3 Astra — Arms 3 & 4) vs Arm 1 & Arm 2:**
  1. *Full B risk vector fails C transfer:* $P = (0, 0.75, 0.10, 0.15)$ and $Q = (0.10, 0.55, 0, 0.35)$ over `(C, R, B, N)` have identical full B risk vectors `(4.5, 1.75, 1.0)` yet opposite C optima (`abstain` vs `trust`), proving even a full 3-action B loss vector cannot transfer to C without preserving separate break probability.
  2. *Coarse terminal table fails active asking:* two histories with identical terminal risks (`keep_both = 0.3`) have opposite optimal A actions when a principal part distinguishes classes in H (`ask = 0.26 < 0.30`) but not in J (`ask = 0.50 > 0.30`).
  3. *Mix-bundle structural caveat:* rectangular single-paradigm classes have $m_y \equiv 0$; nonzero mix inference requires multi-alternative paradigm bundles.

## 2. Competing mechanisms (same observable inputs, teaching families & action sets)

All arms receive only observable inputs `(x, s, T, M, reports, y0, y1, badge_high, support, routes, Q)`. No gold labels, validity flags, strata, counterfactuals, family IDs, or held-out tables enter any decision.

1. **Arm 1 — Strong unchanged caller, controls & minimal train-only table:**
   - Unchanged controls: `ignore` (bare Full), `trust` (supplied Full), `both` (`kb1` in A/C′, alias of `trust` in B/C), `badge` (`trust` if high else `ignore` in B/C; `kb1` if high else `kb0` in A/C′), `validity_only` (trust iff frozen `noisy.py` validity $\ge 0.5$), `abstain` (constant pass), `fixed_question` (A only: always ask smallest legal non-target principal part `q*` at cost 1/5).
   - **Arm 1b (`train_table`):** 8-cell discrete table keyed by `(d>0, high, linked)` with Laplace (+1) smoothing over `(R, B, N, C)` fitted strictly on 3-fold family-excluded teaching OOF; plugs into A, B, C, C′ without retraining.
2. **Arm 2 — Direct consequence learning (1D vs 3D):**
   - Observable discrete features: `d` (0..3 disagreeing target cells), `high` (0/1), `zrank` (0, 1, 2+, absent), `menu_big` ($|M| > 3$), `route_sign` (sign of min over disagreeing cells of `#routes led by y1 - # led by y0`), `pmargin_hi` (min Pool top-1 minus top-2 rate above teaching median). Base Arm 2 does **not** call `noisy.infer`.
   - Greedy multiway discrete tree (max 24 leaves, min leaf weight 200, forced root split `d==0`, hierarchical empirical-Bayes backoff $\kappa \in \{1, 2, 4, 8, 16, 32, 64\}$ chosen by leave-one-fold-out on 3-fold family-excluded teaching OOF).
   - **Arm 2a (`conseq_1d`):** targets scalar $\Delta_B = L_B(\text{ignore}) - L_B(\text{trust})$ via weighted MSE; chooses `trust` iff $\hat{\Delta}_B > 0$ else `ignore`.
   - **Arm 2b (`conseq_3d`):** targets 4-way `(R, B, N, C)` distribution via weighted multinomial log-loss; plugs into A, B, C, C′, `forced_B` without retraining.
   - **Arm 2b-f (`conseq_3d_factored`):** learns $p(o \mid h, v)$ and $p(v \mid h)$ on teaching folds (where $v$ is known), enabling remixing under prior shift (`reversed` slice) as a diagnostic contrast against Arm 3.
3. **Arm 3 — Joint inference + explicit Bayes loss minimization (2×2 factorial: marginal/coherent × fixed/open):**
   - Uses `noisy.Model`'s `_match(x)` and `_transfer(...)` normalized **once per history** (never splitting mass across legitimate variants).
   - **Arm 3a (`joint_marginal`):** independent per-cell acceptability product $p_y = \prod_t P(y_t \in V_{w,t})$, $p_{0y} = \prod_t P(y_{0,t}, y_t \in V_{w,t})$, $b_y = p_0 - p_{0y}$, $m_y = 0$.
   - **Arm 3b (`joint_coherent`):** exact whole-request joint acceptability $p_y = \sum_w p_w I_w(y)$, exact break mass $b_y = \sum_w p_w I_w(y_0)(1 - I_w(y))$, exact mix mass $m_y = \sum_w p_w (J_w(y) - I_w(y))$ (nonzero on multi-alternative bundles), plus 1-question EVSI in Application A charging 1/5 on every attempt including silence!
   - **Open construction (reported separately from fixed `{y0, y1}`):** adds up to 16 distinct coherent canonical triples from `Profiles.propose(x, T, clue)["crossed"]` (using only the observable clue `(s, z)`) evaluated under the same posterior (scored strictly on open reach, misranked count, and authorized open-commit loss; never credited to fixed-inventory arms). Note: on these exposed tracks `aligned_bundles=False`, so realized mix surcharge is 0; nonzero mix inference is exercised in Arena I (`synthetic.py`).
4. **Arm 4 — Robust decision-making (ambiguity set $\Theta(\pi_0)$, zero privileged knowledge):**
   - Same coherent model and inventory as Arm 3b, evaluated across the 12-scenario single-lineage grid $\Theta(\pi_0) = \{\pi_0 - 0.15, \pi_0, \pi_0 + 0.15, 1 - \pi_0\} \times \{0.1, 0.5, 0.9\}$ (clamped to $(0.01, 0.99)$; 36 scenarios with $\sigma \in \{0, 0.25, 0.75\}$ for multi-lineage synthetic worlds).
   - **Arm 4a (`robust_minimax_regret`):** $\arg\min_a \max_{\theta \in \Theta} (R_\theta(a) - \min_b R_\theta(b))$.
   - **Arm 4b (`robust_maximin`):** $\arg\min_a \max_{\theta \in \Theta} R_\theta(a)$.
   - **Arm 4c (`robust_dominance`):** Pareto-dominance filter + undominated hedge (`keep_both` in A/C′, `abstain` in B/C) fallback to minimax regret; for A asking, evaluates ONE fixed dynamically consistent contingent reply map $[r \mapsto a_r]$ across all $\theta \in \Theta$ (never an oracle for $\theta$).

## 3. Locked primary contrasts, upper bounds, gates & stopping rules

- **Primary outcome:** **realized caller loss** per request (exact application cost tables A, B, C, C′, `forced_B` from Wave 1A) on the weighted channel (`3 if valid == high else 1`), paired against the **strongest admissible unchanged control** per track/application (and explicitly reported against both `ignore` and `badge`).
- **Four distinct non-deployable upper bounds (diagnostics only):**
  1. `oracle_validity`: knows `valid` only (`trust` if valid else `ignore`).
  2. `oracle_route_per_report`: best single `{ignore, trust}` route once per report across its 10 triples.
  3. `oracle_route_per_request`: best legal terminal action per request with hindsight.
  4. `oracle_answer_hindsight`: 0 loss whenever fixed union inventory covers truth, else best legal terminal action.
- **No-clue path:** evaluated independently on bare queries across A, B, C, C′ (zero regression permitted).
- **Screening gate (discovery only — never authorizes deployment or confirmation reuse):**
  - On Application B (review-units): net mean loss reduction $\ge 0.05$ units/request vs strongest admissible unchanged control (`ignore` or `badge`), 95% paired whole-family bootstrap CI strictly $< 0$ (2,000 draws, `"flexion-pilot-v1"`, indices 49/1949), and still $< 0$ after dropping the single most favorable family, in **at least two distinct languages** (French spelling and phonology count as one language).
  - On Application A (editor-minutes): same criterion with threshold $\ge 0.02$ minutes/request.
  - Zero net regression on `clean` reports relative to the baseline gate and zero regression on no-clue bare requests.
  - **Cost-transfer check (B $\to$ C without retraining):** zero-retraining C loss of 3D arms (2b, 3b) must strictly beat B-trained 1D (`conseq_1d`) and show no systematic degradation vs C-refit.
- **Additional mandatory reports:** regret vs hindsight, clean-evidence harm, missing-response sensitivity ($\sigma_{\text{sil}} \in \{0, 0.2\}$), fixes and breaks (whole requests & cells), reachable headroom, matched 75%-coverage selective risk (hash-only label-independent ties), calibration (Brier & log-loss for 3D outcomes & validity), work & memory counts, and OOF-vs-dev accuracy shift.
- **Budgets & stopping:** two independent inventors (`e01236bd`, `fa8ec0ed`), one independent pre-score/audit review if needed, one hosted `decision-competition.yml` run ($\le 60$ min) + workspace CI, at most two diagnosed instrument repairs. Freeze Wave 2 before launching Wave 3.
