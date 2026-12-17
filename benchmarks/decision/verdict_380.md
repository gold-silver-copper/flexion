# Track 2 · 380-Family Cross-Fitted Verdict: **`KILL`**

**Decision:** **KILL** — do **not** propose confirmation, do **not** spend any unexposed confirmation cohort, and keep `crates/` and `languages/` free of any learned consequence layer.

- **Hosted Actions run:** [49997760218](https://github.com/gold-silver-copper/flexion/actions/runs/49997760218) (`verdict_380` passed in 30m54s on `ubuntu-latest`, `829651ab127a597ffd3e45f35ed4005d543b6fa6`)
- **Artifact:** `verdict-380-829651ab127a597ffd3e45f35ed4005d543b6fa6-1` (`verdict_380.json`, `verdict_380.md`, `synthetic.json`, `synthetic.md`)
- **CI run:** [49997766191](https://github.com/gold-silver-copper/flexion/actions/runs/49997766191) (6/6 passed)
- **Data boundary:** Zero new data — strictly the 380 exposed lexemes per track (`300` teaching + `80` dev from `pilot.split`), partitioned into family-disjoint outer folds evaluated at full 300-word grammar capacity with 6-fold (250-word) inner OOF following frozen Wave 2 `competition.py` inside `fit_keys` (zero outer family leakage).

---

## 1. Locked Wave 2 Conjunctive Screening Gate Verdict (380-lexeme family-clustered)

Neither `train_table` (8 cells, 32 numbers) nor `conseq_3d` (≤24 leaves) passes the pre-locked conjunctive gate (`App B >= 0.05` AND `App A >= 0.02`, 95% family-cluster CI `< 0`, `without_strongest < 0`, `>= 2` distinct languages, zero clean regression and zero no-clue regression across `B, A, C, C_prime`):

- **`train_table`**: `conjunctive_pass=False` (`pass_B=False`, `pass_A=False`, `clean_reg={'B': True, 'A': True, 'C': True, 'C_prime': True}`, `no_clue_reg={'B': True, 'A': True, 'C': True, 'C_prime': False}`)
- **`conseq_3d`**: `conjunctive_pass=False` (`pass_B=False`, `pass_A=False`, `clean_reg={'B': True, 'A': True, 'C': True, 'C_prime': True}`, `no_clue_reg={'B': True, 'A': True, 'C': True, 'C_prime': False}`)

### Application `B` (bar `>= 0.05`, 2+ languages, zero clean/no-clue regression)
- **`train_table`**: `passing_languages=['French']`, `clean_regression=True`
  - Vlexique (320 families): gain vs `ignore` = `+0.0507`, 95% CI `[-0.0945, -0.0151]`, `without_strongest=-0.0365`, `clean_ok=True`, `track_pass=True`
  - Vlexique-phon (318 families): gain vs `ignore` = `+0.1534`, 95% CI `[-0.3533, +0.0142]`, `without_strongest=-0.0950`, `clean_ok=False`, `track_pass=False`
  - LatInfLexi (274 families): gain vs `ignore` = `+0.1173`, 95% CI `[-0.1755, -0.0618]`, `without_strongest=-0.1051`, `clean_ok=False`, `track_pass=False`
  - PoliMorf (352 families): gain vs `ignore` = `+0.0291`, 95% CI `[-0.0552, -0.0073]`, `without_strongest=-0.0237`, `clean_ok=False`, `track_pass=False`
- **`conseq_3d`**: `passing_languages=['French']`, `clean_regression=True`
  - Vlexique (320 families): gain vs `ignore` = `+0.0759`, 95% CI `[-0.1525, -0.0148]`, `without_strongest=-0.0486`, `clean_ok=True`, `track_pass=True`
  - Vlexique-phon (318 families): gain vs `ignore` = `+0.1599`, 95% CI `[-0.4091, +0.0541]`, `without_strongest=-0.0809`, `clean_ok=False`, `track_pass=False`
  - LatInfLexi (274 families): gain vs `ignore` = `+0.1682`, 95% CI `[-0.2642, -0.0736]`, `without_strongest=-0.1448`, `clean_ok=False`, `track_pass=False`
  - PoliMorf (352 families): gain vs `ignore` = `+0.0353`, 95% CI `[-0.0686, -0.0068]`, `without_strongest=-0.0265`, `clean_ok=False`, `track_pass=False`

### Application `A` (bar `>= 0.02`, 2+ languages, zero clean/no-clue regression)
- **`train_table`**: `passing_languages=[]`, `clean_regression=True` (Vlexique `+0.0111`, Vlexique-phon `+0.0197`, LatInfLexi `+0.0080` CI crosses 0, PoliMorf `+0.0074`)
- **`conseq_3d`**: `passing_languages=[]`, `clean_regression=True` (Vlexique `+0.0162`, Vlexique-phon `+0.0440` `clean_ok=False`, LatInfLexi `+0.0151`, PoliMorf `+0.0104`)

### Why the `KILL` verdict is decisive
1. **Not a power issue:** Expanding from 80 dev families to 274–352 independent families tightened the CIs (clearing zero on 3/4 tracks in App B), yet **neither arm cleared the App A magnitude bar (`0.02`) in even one clean language**, and **both arms still triggered clean regressions on 3/4 tracks and no-clue regressions on B, A, and C**.
2. **Abstention dominates, not clue routing:** On `forced_B` (where abstention is disallowed), `train_table` and `conseq_3d` are nearly indistinguishable from constant `ignore` (`0.2812`/`0.2851` vs `0.2822` on Vlexique; `0.6237`/`0.6177` vs `0.6237` on LatInfLexi), and on `C`, `conseq_3d` (`0.6310`) regresses behind `ignore` (`0.6237`) on LatInfLexi.
3. **OOF capacity shift narrowed, still insufficient:** Moving from 3-fold (200w) to 6-fold (250w) inner OOF cut `Vlexique-phon` Fold 0 ignore-rate shift from +17.9 pp to +9.3 pp (`0.8018` vs `0.8950`), yet `Vlexique-phon` App B CI still crossed zero (`[-0.4091, +0.0541]`).

---

## 2. Per-Track Realized Loss (All 380 Exposed Lexemes, Family-Clustered)

| App | Track | Families | `ignore` | `badge` | `both` | `train_table` | `conseq_3d` | Clean (`ignore` / `train_table` / `conseq_3d`) |
|---|---|---:|---:|---:|---:|---:|---:|---|
| B | Vlexique | 320 | 0.2822 | 1.2136 | — | 0.2316 | 0.2064 | 0.2822 / 0.1866 / 0.1819 |
| B | Vlexique-phon | 318 | 0.8283 | 1.4388 | — | 0.6749 | 0.6684 | 0.8283 / 0.9043 / 0.8057 |
| B | LatInfLexi | 274 | 0.6237 | 1.0383 | — | 0.5064 | 0.4555 | 0.6237 / 0.4091 / 0.5631 |
| B | PoliMorf | 352 | 0.2947 | 1.3232 | — | 0.2656 | 0.2594 | 0.2947 / 0.2382 / 0.2132 |
| A | Vlexique | 320 | 0.1129 | 0.1819 | 0.2952 | 0.1018 | 0.0967 | 0.1129 / 0.0899 / 0.0799 |
| A | Vlexique-phon | 318 | 0.3313 | 0.3243 | 0.4094 | 0.3047 | 0.2804 | 0.3313 / 0.2447 / 0.2489 |
| A | LatInfLexi | 274 | 0.2495 | 0.2149 | 0.2804 | 0.2069 | 0.1998 | 0.2495 / 0.1655 / 0.1654 |
| A | PoliMorf | 352 | 0.1179 | 0.1697 | 0.3002 | 0.1105 | 0.1075 | 0.1179 / 0.0981 / 0.0916 |
| C | Vlexique | 320 | 0.2822 | 2.1632 | — | 0.2485 | 0.2571 | 0.2822 / 0.2151 / 0.2452 |
| C | Vlexique-phon | 318 | 0.8283 | 2.1953 | — | 0.7927 | 0.7814 | 0.8283 / 0.6945 / 0.6763 |
| C | LatInfLexi | 274 | 0.6237 | 1.6281 | — | 0.6121 | 0.6310 | 0.6237 / 0.4961 / 0.6784 |
| C | PoliMorf | 352 | 0.2947 | 2.4314 | — | 0.2727 | 0.2792 | 0.2947 / 0.2525 / 0.2610 |
| C′ | Vlexique | 320 | 0.0564 | 0.0708 | 0.1274 | 0.0524 | 0.0525 | 0.0564 / 0.0484 / 0.0480 |
| C′ | Vlexique-phon | 318 | 0.1657 | 0.1437 | 0.1862 | 0.1366 | 0.1309 | 0.1657 / 0.1010 / 0.0949 |
| C′ | LatInfLexi | 274 | 0.1247 | 0.0922 | 0.1249 | 0.0874 | 0.0864 | 0.1247 / 0.0500 / 0.0473 |
| C′ | PoliMorf | 352 | 0.0589 | 0.0609 | 0.1262 | 0.0414 | 0.0414 | 0.0589 / 0.0239 / 0.0239 |
| `forced_B` | Vlexique | 320 | 0.2822 | 1.2136 | — | 0.2812 | 0.2851 | 0.2822 / 0.2776 / 0.2575 |
| `forced_B` | Vlexique-phon | 318 | 0.8283 | 1.4388 | — | 0.8283 | 0.8080 | 0.8283 / 0.8283 / 0.7213 |
| `forced_B` | LatInfLexi | 274 | 0.6237 | 1.0383 | — | 0.6237 | 0.6177 | 0.6237 / 0.6237 / 0.5622 |
| `forced_B` | PoliMorf | 352 | 0.2947 | 1.3232 | — | 0.2833 | 0.2833 | 0.2947 / 0.2719 / 0.2719 |

---

## 3. Pre-Declared Secondary Test · Application D Refined 6-Class `(R, B, N_gap, N_id, N_other, C)`

Matched identically in feature keys, smoothing (`kappa=10.0`), and tree regularization (`min_leaf_weight=200.0`) to frozen 4-class `TrainTable` and `ConsequenceTree`, extended with explicit `(p_has_gap, p_has_id)` escalation rates and lemma-on-GAP-only surcharge:

- **Exposed 380-lexeme tracks (`N_gap = 0.0` on all 4 tracks; `N_id = 0.0320` on `Vlexique-phon`, `0.0` on the other 3):**
  - On `Vlexique-phon` `Publish_unres` (the one exposed track with nonzero identity targets), `refined6_3d` (`1.8424`) and `refined6_table` (`1.8841`) beat matched 4-class `rbnc_3d` (`1.8622`) and `rbnc_table` (`1.9279`) and `abstain` (`2.0000`).
  - On the 3 tracks with zero `N_gap` and zero `N_id`, `refined6_3d` tracks `rbnc_3d` within `±0.004`.
- **World-consistent controlled GAP + identity stress suite (`gap_30pct`):**
  - `Publish_res`: `ignore=4.9646`, `abstain=2.0000`, `rbnc_4=2.0000`, `refined6_table=2.0000`, **`refined6_tree=1.8308`**
  - `Publish_unres`: `abstain=2.0000`, `rbnc_4=2.0000`, `refined6_table=2.0000`, **`refined6_tree=1.8308`**
  - Confirms mathematically and empirically that `(R, B, N_gap, N_id, N_other, C)` + escalation rates + lemma-on-GAP recovers exact Application D Publish optimality where frozen 4-class RBNC collapses to `abstain`, while remaining strictly a caller-side pattern (not production Flexion machinery).

---

## 4. Deletion Cleanup Completed in This PR

- Deleted discredited `fit_dirichlet_calibration` / `apply_dirichlet` from `consequence.py`, `competition.py`, and `test_competition.py`.
- Deleted unused `OOFCaller` from `competition.py`.
- Deleted redundant `robust_dominance` from `joint_robust.py`, `competition.py`, and `grade.py`.
- Deleted unreachable `else` branch in `J0` computation in `joint_robust.py`.
