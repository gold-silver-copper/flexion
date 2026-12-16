# Wave 1 · The smallest sufficient distinction

Baseline `4fe51a99` (`benchmarks/inference/`, `benchmarks/observation/`, `benchmarks/lab/`, `crates/`, and `languages/` untouched). All computation runs exclusively on standard GitHub-hosted Linux Actions (`if: github.event.repository.private == false`). No new data, no sealed evaluation, no reuse of the consumed confirmation cohort, no production changes.

## Central conjecture and rival

- **Conjecture:** for a fixed caller decision and loss $L$, predicting the consequences of changing the incumbent action $a_0$ via $\Delta(a \mid h) = \mathbb{E}[L(a_0, w) - L(a, w) \mid h]$ can require strictly less posterior information than identifying the full morphological paradigm.
- **Rival:** a sufficiently expressive joint model of morphology and evidence, paired with an explicit loss function, computes optimal actions for any caller contract without needing a separate learned decision statistic — and survives cost changes, sequential questions, and coherence penalties where compressed statistics break.

## Independently authored application contracts (Wave 1A)

Authored before any model comparisons from first principles (no benchmark score tables or historical crossovers inspected).

**Shared hidden-world model $w$ (evaluator-only):**
- Coherent full paradigms $P$, acceptable joint target answers $C_T = \operatorname{Proj}_T(P)$, per-cell accepted variants $V_c$ with $C_T \subseteq \prod_{c \in T} V_c$.
- Primary unit: **whole-request exact match** ($y \in C_T$). Distinguish a **mix** ($y \notin C_T$ yet $y_c \in V_c\ \forall c$) from **plain-wrong** (some cell outside $V_c$).
- **Break:** emitted $y \notin C_T$ while incumbent $y_0 \in C_T$ and $y \neq y_0$. **Miss:** emitted $y = y_0 \notin C_T$.
- `valid` $\in \{0, 1\}$ with corruption mechanism, reference paradigm $\pi^* \in P$ for truthful replies, and silence flags `silent_q` $\in \{0, 1\}$.

### Application A · Interactive dictionary / fieldwork editor (units: editor-minutes)
- **Legal actions:** `{ignore, trust, keep_both, abstain, ask(q)}` with at most one ask before a terminal action; `ask(q)` illegal for $q \in T$, reported slot, outside menu $Q$, or repeated; `keep_both` illegal if $y_0 = y_1$; `trust` ($y_1 \neq y_0$) and `keep_both` require a provenance field.
- **Loss $L_A(a, w)$:**
  - Commit right (`ignore` $\to y_0$, `trust` $\to y_1$): `0`.
  - Commit wrong (plain-wrong or mix): `2`, plus `+1` break surcharge (`3` on break, `2` on miss).
  - `keep_both` (ranked shortlist): `1/10` if top-ranked right, `1/2` if only second right, `21/10` if neither right (never a break since $y_0$ is included).
  - `abstain` (manual lookup): `1`.
  - `ask(principal_part)`: `+1/5` on every attempt including silence `⊥`; `ask(provenance)`: `+2/5` on every attempt including `⊥`.
  - Illegal output: rejected, counted separately, charged `3 + 2/5 = 17/5`.
- **Tie-break:** `ignore ≺ keep_both ≺ abstain ≺ trust ≺ ask`.

### Application B · Batch lexicon publisher (offline, no questions; units: review-units)
- **Legal actions:** `{ignore, trust, abstain}`. `ask` and `keep_both` are illegal.
- **Loss $L_B(a, w)$:**
  - Publish right: `0`.
  - Publish plain-wrong: `5`; publish impossible joint **mix**: `7`.
  - Break surcharge: `+5` (`10` plain-wrong break, `12` mix break).
  - `abstain` (quarantine for batch review): `1`.
  - Illegal output: charged `12`.
- **Tie-break:** `ignore ≺ abstain ≺ trust`.

### Application C · Conservative asymmetric-break publisher (cost-transfer stress test)
- Identical observable inputs, hidden world, and legal actions to B (`{ignore, trust, abstain}`), shifted stakes:
  - Right `0`, plain-wrong `5`, mix `7`, break surcharge `+15` (`20` or `22`), quarantine `2`, illegal `22`.
  - Under exclusive correctness and no mixes: B prefers `trust` over `ignore` iff $p_1 > 2p_0$ and `abstain` over `ignore` iff $p_0 < 4/5$; C shifts these to $p_1 > 4p_0$ and $p_0 < 3/5$.
  - Exact divergence posteriors (verified in `foundations.py`): $p_0 = 7/10, p_1 = 0$ (B: `abstain`, C: `ignore`), $(R, B, N) = (3/4, 0, 1/4)$ (B: `abstain`, C: `trust`), and under forced `{ignore, trust}`, $(p_0, p_1) = (1/4, 3/5)$ (B: `trust`, C: `ignore`). Note that with `abstain` legal, doubling both `abstain` (1→2) and `break` (10→20) while keeping plain-wrong at 5 implies $20b + 5n \le 2(10b + 5n)$, so `trust` beating `abstain` in B implies it also beats `abstain` in C.

### Application C′ · High-recall autocomplete (optional secondary stress test)
- Legal actions `{ignore, trust, keep_both, abstain}` (`ask` illegal); wrong `1` (symmetric, no break surcharge, mix `1`), `abstain` `3`, `keep_both` `0` (top-1 right) / `1/5` (only 2nd right) / `1` (neither).

## Exact mathematical framework (Wave 1B)

For finite worlds $W$ ($|W| = m$), incumbent $a_0$, loss matrix $L$, difference rows $D_{aw} = L(a_0, w) - L(a, w)$, and zero-sum hyperplane $H = \ker \mathbf{1}^\top$:

1. **Exact relative-value linear sufficiency:** $\Delta(p) = Dp$ is determined by a linear map $Mp$ iff $\operatorname{row} D \subseteq \operatorname{row}[M; \mathbf{1}^\top]$, giving minimal linear dimension
   $$r_{\text{exact}} = \operatorname{rank}[D; \mathbf{1}^\top] - 1 = \operatorname{rank}(D(I - \mathbf{1}\mathbf{1}^\top / m)).$$
   Under equal-cost exact match, $d_a = \mathbf{1}[\text{repair}] - \mathbf{1}[\text{break}]$. Equal observable answers at equal cost satisfy $d_a = 0$ (allowing relative-value inference to be deleted), which breaks under provenance surcharges, top-$k$ list losses, or differing future capabilities.
2. **Winning-action sufficiency (linear vs universal):** With frozen priority order (incumbent first) and tie-broken winning regions $R_a$,
   $$r_{\text{act,lin}} = (m - 1) - \max\{\dim K : K \le H,\; K \cap (R_a - R_b) = \varnothing\ \forall a \neq b\},$$
   whereas the universal (nonlinear) lower bound is $|A_{\text{active}}|$ distinct codes ($\lceil \log_2 |A_{\text{active}}| \rceil$ bits). Linear dimension bounds do not lower-bound arbitrary nonlinear encodings, nor do discrete code counts preserve calibration or transfer.
3. **Two algebraic failure modes of static linear compression:**
   - **Cost change ($L \mapsto L'$):** fails for values iff $\operatorname{row} D' \not\subseteq \operatorname{row}[M; \mathbf{1}^\top]$. Nested binary hierarchy: forced symmetric choice needs 1D $\Delta = r - b$; adding abstention needs 2D $(e_0, e_1)$; varying break penalty $\lambda$ + abstention needs 3D $(r, b, n)$ (while a single fixed $\lambda$ needs only 2D $(e_0, e_1 + \lambda b)$).
   - **Future observation ($Y$):** preserving branch masses and unnormalized scores on static fibers requires $\operatorname{diag}(\ell_y) K_D \subseteq K_D$ for every outcome $y$ (Krylov/PSR closure). Violations allow two statically equivalent histories to flip optimal actions and EVSIs after observing $Y$.
4. **EVSI and free-observation monotonicity:** Charging $c_q$ once outside the expectation, optional free observations cannot worsen optimal loss under a well-specified model. Violations diagnose forced updates, miscalibrated models, or evaluator bugs (checked via fixed-policy mass conservation first, policy inclusion second, channel calibration third).

## Independent reference & verification

- `reference.py` shares **zero** posterior, Bellman, or rank code with `foundations.py`; it enumerates deterministic visible-history policy trees and accumulates raw world-by-path losses, minimizing only after summing across worlds.
- `foundations.py` verifies every finite-world case, linear/nonlinear separation, cost/sequential break, free-observation diagnostic, three planted false victories (leaking oracle, always-abstain cheat, free-silence cheat), and exercises the real Flexion flat grammar via `target/release/examples/lab_challenge` under Applications A, B, and C.
- **Wave 1 budgets:** two independent read-only specialist roles (`c6c31518` Claude Opus 5.5, `db63ba02` GPT-6.3 Astra), one hosted `decision-foundations.yml` run ($\le 15$ min) + workspace CI, at most two diagnosed repairs if needed. Stop Wave 1 once all exact cross-checks and negative controls pass on Actions.
