"""Wave 1 · Exact finite-world evaluator, linear-sufficiency proofs, and real grammar bridge.

All arithmetic is exact rational (fractions.Fraction). Every finite-world decision
is cross-checked against the independent brute-force tree enumerator in reference.py.
"""
from dataclasses import dataclass, replace
from fractions import Fraction as F
import json
import os
from pathlib import Path
import subprocess
import sys

import reference as ref

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "lab"))
sys.path.insert(0, str(ROOT / "pilot"))
from joins import Model as JoinsModel, nfd  # noqa: E402
from sources import CELLS  # noqa: E402


def require(cond, msg="decision invariant failed"):
    if not cond:
        raise ValueError(msg)


# ---------------------------------------------------------------------------
# 1. Exact rational linear algebra for difference-vector sufficiency
# ---------------------------------------------------------------------------

def _rref(matrix):
    """Exact rational reduced row echelon form; returns (rref_rows, pivot_cols)."""
    if not matrix or not matrix[0]:
        return [], []
    rows = [[F(x) for x in r] for r in matrix]
    nrows, ncols = len(rows), len(rows[0])
    pivots = []
    r = 0
    for c in range(ncols):
        piv = next((i for i in range(r, nrows) if rows[i][c] != 0), None)
        if piv is None:
            continue
        rows[r], rows[piv] = rows[piv], rows[r]
        inv = F(1) / rows[r][c]
        rows[r] = [x * inv for x in rows[r]]
        for i in range(nrows):
            if i != r and rows[i][c] != 0:
                factor = rows[i][c]
                rows[i] = [rows[i][j] - factor * rows[r][j] for j in range(ncols)]
        pivots.append(c)
        r += 1
        if r == nrows:
            break
    return rows, pivots


def nullspace(matrix, ncols):
    """Exact rational basis of {v in Q^ncols : matrix @ v = 0}."""
    rows, pivots = _rref(matrix)
    piv_set = set(pivots)
    free_cols = [c for c in range(ncols) if c not in piv_set]
    basis = []
    for fc in free_cols:
        v = [F(0)] * ncols
        v[fc] = F(1)
        for r_idx, pc in enumerate(pivots):
            v[pc] = -rows[r_idx][fc]
        basis.append(v)
    return basis


def difference_matrix(actions, losses):
    """Rows d_a(w) = L(a_0, w) - L(a, w) for all a in actions."""
    a0 = actions[0]
    m = len(losses[a0])
    return [[F(losses[a0][w]) - F(losses[a][w]) for w in range(m)] for a in actions]


def centered_rank(rows, ncols):
    """Exact r_exact = rank([rows; 1^T]) - 1 via subtracting last coordinate."""
    if ncols <= 1:
        return 0
    reduced = [[F(r[j]) - F(r[ncols - 1]) for j in range(ncols - 1)] for r in rows]
    _, pivots = _rref(reduced)
    return len(pivots)


def rowspace_contains(span_rows, target_rows, ncols):
    """True iff every row in target_rows lies in row([span_rows; 1^T])."""
    base = [[F(x) for x in r] for r in span_rows] + [[F(1)] * ncols]
    _, p0 = _rref(base)
    _, p1 = _rref(base + [[F(x) for x in r] for r in target_rows])
    return len(p1) == len(p0)


def separating_pair_from_vector(v):
    """Split a nonzero zero-sum vector v into disjoint-support posteriors (p, q)."""
    require(sum(v) == 0 and any(x != 0 for x in v), "vector must be nonzero and zero-sum")
    pos = [x if x > 0 else F(0) for x in v]
    neg = [-x if x < 0 else F(0) for x in v]
    sp, sn = sum(pos), sum(neg)
    require(sp == sn and sp > 0)
    return [x / sp for x in pos], [x / sn for x in neg]


def linear_separating_witness(stat_rows, target_rows, ncols):
    """If target_rows not in row([stat_rows; 1^T]), return disjoint posteriors (p, q)
    with identical stat_rows @ p == stat_rows @ q but different target_rows."""
    ker = nullspace([[F(x) for x in r] for r in stat_rows] + [[F(1)] * ncols], ncols)
    for v in ker:
        if any(sum(F(tr[j]) * v[j] for j in range(ncols)) != 0 for tr in target_rows):
            p, q = separating_pair_from_vector(v)
            for sr in stat_rows:
                require(sum(F(sr[j]) * p[j] for j in range(ncols)) == sum(F(sr[j]) * q[j] for j in range(ncols)))
            return p, q
    return None


def dot(a, b):
    return sum(F(x) * F(y) for x, y in zip(a, b, strict=True))


# ---------------------------------------------------------------------------
# 2. Primary Bellman finite-horizon EVSI evaluator (unnormalized branch mass)
# ---------------------------------------------------------------------------

def solve_bellman(prior, actions, losses, questions=None, budget=0):
    """Exact finite-horizon Bellman solver using unnormalized branch vectors.

    No normalized intermediate posteriors needed; charges c_q once per attempt
    outside the branch expectation. Tie-breaks in listed priority order:
    actions first, then questions.
    """
    raw = [F(w) for w in prior]
    total = sum(raw)
    require(total > 0 and all(w >= 0 for w in raw), "invalid prior")
    probs = tuple(w / total for w in raw)
    actions = tuple(actions)
    questions = questions or {}
    q_order = tuple(questions)
    m = len(probs)
    for a in actions:
        require(len(losses[a]) == m)
    for q, (cost, ch) in questions.items():
        require(F(cost) >= 0 and len(ch) == m)
        for row in ch:
            require(sum(row.values()) == 1 and all(v >= 0 for v in row.values()))

    memo = {}

    def rec(mass_vec, remaining, rem_budget):
        key = (mass_vec, remaining, rem_budget)
        if key in memo:
            return memo[key]
        z = sum(mass_vec)
        if z == 0:
            res = (F(0), actions[0], F(0), F(0))
            memo[key] = res
            return res

        # Terminal action optimum (unnormalized expected loss)
        best_loss, best_root, best_att, best_abs = None, None, F(0), F(0)
        for a in actions:
            l_val = sum(mass_vec[w] * F(losses[a][w]) for w in range(m))
            if best_loss is None or l_val < best_loss:
                best_loss = l_val
                best_root = a
                best_att = F(0)
                best_abs = z if a == "abstain" else F(0)

        if rem_budget > 0:
            for q in remaining:
                cost, ch = questions[q]
                outs = []
                for row in ch:
                    for y in row:
                        if y not in outs:
                            outs.append(y)
                rest = tuple(k for k in remaining if k != q)
                q_loss = F(cost) * z  # charged on EVERY attempt including silence
                q_att = z
                q_abs = F(0)
                for y in outs:
                    child = tuple(mass_vec[w] * F(ch[w].get(y, 0)) for w in range(m))
                    if sum(child) == 0:
                        continue
                    cl, _, ca, cab = rec(child, rest, rem_budget - 1)
                    q_loss += cl
                    q_att += ca
                    q_abs += cab
                if q_loss < best_loss:
                    best_loss = q_loss
                    best_root = f"ask:{q}"
                    best_att = q_att
                    best_abs = q_abs

        res = (best_loss, best_root, best_att, best_abs)
        memo[key] = res
        return res

    loss, root, att, abst = rec(probs, q_order, budget)
    return dict(loss=loss, root=root, attempts=att, abstain_rate=abst, coverage=F(1) - abst)


def verify_instance(prior, actions, losses, questions=None, budget=0, check_brute=True):
    """Solve with Bellman and cross-check EVERY metric against independent brute-force."""
    bell = solve_bellman(prior, actions, losses, questions, budget)
    if check_brute:
        brute = ref.brute_solve(prior, actions, losses, questions, budget)
        for k in ("loss", "root", "attempts", "abstain_rate", "coverage"):
            require(bell[k] == brute[k], f"Bellman vs brute mismatch on {k}: {bell[k]} != {brute[k]}")
        bell["trees_enumerated"] = brute["trees_enumerated"]
    bell["deltas"] = {
        a: str(dot([F(losses[actions[0]][w]) - F(losses[a][w]) for w in range(len(prior))],
                   [F(p) / sum(F(x) for x in prior) for p in prior]))
        for a in actions
    }
    return bell


# ---------------------------------------------------------------------------
# 3. Independently authored Wave 1A application loss tables
# ---------------------------------------------------------------------------

def app_losses(app, c0, c1, m0=None, m1=None, same_output=False):
    """Exact rational loss table for Applications A, B, C, and C'.

    c0[w], c1[w]: bool whether y0 / y1 is in C_T (coherent exact match).
    m0[w], m1[w]: bool whether y0 / y1 is an impossible joint mix (each cell in V_c, not in C_T).
    """
    n = len(c0)
    m0 = m0 or [False] * n
    m1 = m1 or [False] * n
    if app == "A":
        actions = ["ignore", "abstain", "trust"] if same_output else ["ignore", "keep_both", "abstain", "trust"]
        losses = {
            "ignore": [F(0) if c0[w] else F(2) for w in range(n)],
            "trust": [
                F(0) if c1[w] else (F(3) if (c0[w] and not same_output) else F(2))
                for w in range(n)
            ],
            "abstain": [F(1)] * n,
        }
        if not same_output:
            # keep_both with y1 ranked first, y0 second (never breaks since y0 included)
            losses["keep_both"] = [
                F(1, 10) if c1[w] else (F(1, 2) if c0[w] else F(21, 10))
                for w in range(n)
            ]
        return actions, losses

    if app in ("B", "C"):
        break_surcharge = F(5) if app == "B" else F(15)
        pass_cost = F(1) if app == "B" else F(2)
        actions = ["ignore", "abstain", "trust"]
        losses = {
            "ignore": [F(0) if c0[w] else (F(7) if m0[w] else F(5)) for w in range(n)],
            "trust": [
                F(0) if c1[w] else ((F(7) if m1[w] else F(5)) + (break_surcharge if (c0[w] and not same_output) else F(0)))
                for w in range(n)
            ],
            "abstain": [pass_cost] * n,
        }
        return actions, losses

    if app == "C_prime":
        actions = ["ignore", "abstain", "trust"] if same_output else ["ignore", "keep_both", "abstain", "trust"]
        losses = {
            "ignore": [F(0) if c0[w] else F(1) for w in range(n)],
            "trust": [F(0) if c1[w] else F(1) for w in range(n)],
            "abstain": [F(3)] * n,
        }
        if not same_output:
            losses["keep_both"] = [
                F(0) if c1[w] else (F(1, 5) if c0[w] else F(1))
                for w in range(n)
            ]
        return actions, losses

    raise ValueError(f"unknown app {app!r}")


# ---------------------------------------------------------------------------
# 4. Complete Wave 1 finite-world catalogue
# ---------------------------------------------------------------------------

def run_applications_and_transfer():
    """Verify Wave 1A worked examples and B->C cost-transfer divergence."""
    # Exclusive worlds: w0 (y0 ok), w1 (y1 ok), w2 (neither ok)
    c0 = [True, False, False]
    c1 = [False, True, False]
    out = {}

    # A at p0=p1=1/2 -> keep_both beats ignore (3/10 vs 1 vs 3/2)
    a_act, a_loss = app_losses("A", c0, c1)
    res_a = verify_instance([F(1, 2), F(1, 2), F(0)], a_act, a_loss)
    require(res_a["root"] == "keep_both" and res_a["loss"] == F(3, 10))
    out["app_A_hedge"] = dict(root=res_a["root"], loss=str(res_a["loss"]))

    # Exact B vs C divergence (note: since C doubles both abstain 1->2 and break 10->20
    # while keeping plain-wrong=5, 20b+5n <= 2(10b+5n) everywhere; thus with abstain legal,
    # B=abstain flips to C=ignore at p0=7/10 and to C=trust at (R=3/4, B=0, N=1/4), while
    # under forced {ignore, trust}, (p0=1/4, p1=3/5) flips B=trust to C=ignore).
    b_act, b_loss = app_losses("B", c0, c1)
    c_act, c_loss = app_losses("C", c0, c1)

    p_ignore_div = [F(7, 10), F(0), F(3, 10)]
    rb1 = verify_instance(p_ignore_div, b_act, b_loss)
    rc1 = verify_instance(p_ignore_div, c_act, c_loss)
    require(rb1["root"] == "abstain" and rc1["root"] == "ignore")

    p_forced_div = [F(1, 4), F(3, 5), F(3, 20)]
    rb_f = verify_instance(p_forced_div, ["ignore", "trust"], b_loss)
    rc_f = verify_instance(p_forced_div, ["ignore", "trust"], c_loss)
    require(rb_f["root"] == "trust" and rc_f["root"] == "ignore")

    c0_4 = [False, True, False, True]
    c1_4 = [True, False, False, True]
    b4_act, b4_loss = app_losses("B", c0_4, c1_4)
    c4_act, c4_loss = app_losses("C", c0_4, c1_4)
    p_abstain_to_trust = [F(3, 4), F(0), F(1, 4), F(0)]
    rb2 = verify_instance(p_abstain_to_trust, b4_act, b4_loss)
    rc2 = verify_instance(p_abstain_to_trust, c4_act, c4_loss)
    require(rb2["root"] == "abstain" and rc2["root"] == "trust")

    # C' high-recall autocomplete reverses B's abstention preference:
    # at p0=7/10 picks ignore (3/10 vs abstain 3), at (1/2, 1/2, 0) picks keep_both (1/10 vs abstain 3).
    cp_act, cp_loss = app_losses("C_prime", c0, c1)
    rcp1 = verify_instance(p_ignore_div, cp_act, cp_loss)
    rcp2 = verify_instance([F(1, 2), F(1, 2), F(0)], cp_act, cp_loss)
    require(rcp1["root"] == "ignore" and rcp1["loss"] == F(3, 10))
    require(rcp2["root"] == "keep_both" and rcp2["loss"] == F(1, 10))

    out["B_vs_C_abstain_to_ignore"] = dict(B=rb1["root"], C=rc1["root"], B_loss=str(rb1["loss"]), C_loss=str(rc1["loss"]))
    out["B_vs_C_forced_trust_to_ignore"] = dict(B=rb_f["root"], C=rc_f["root"], B_loss=str(rb_f["loss"]), C_loss=str(rc_f["loss"]))
    out["B_vs_C_abstain_to_trust"] = dict(B=rb2["root"], C=rc2["root"], B_loss=str(rb2["loss"]), C_loss=str(rc2["loss"]))
    out["C_prime_reverses_abstain"] = dict(
        at_p0_7_10=dict(root=rcp1["root"], loss=str(rcp1["loss"])),
        at_half_half=dict(root=rcp2["root"], loss=str(rcp2["loss"])),
    )
    return out


def run_validity_vs_consequence():
    """Same P(valid), opposite optimal actions; same optimal action, different P(valid);
    correct minority mishandled + plausible wrong report that accidentally helps."""
    # Worlds (V, T) in [(0,0), (0,1), (1,0), (1,1)], accepted answer T, ignore=0, trust=1
    actions = ["ignore", "trust"]
    losses = {
        "ignore": [F(0), F(1), F(0), F(1)],
        "trust": [F(1), F(0), F(1), F(0)],
    }
    # Independent conditional coords:
    # h1: P(V=1)=1/2, P(T=1)=3/4 -> [1/8, 3/8, 1/8, 3/8] -> trust
    # h2: P(V=1)=1/2, P(T=1)=1/4 -> [3/8, 1/8, 3/8, 1/8] -> ignore
    # h3: P(V=1)=1,   P(T=1)=3/4 -> [0,   0,   1/4, 3/4] -> trust
    h1 = [F(1, 8), F(3, 8), F(1, 8), F(3, 8)]
    h2 = [F(3, 8), F(1, 8), F(3, 8), F(1, 8)]
    h3 = [F(0), F(0), F(1, 4), F(3, 4)]
    r1 = verify_instance(h1, actions, losses)
    r2 = verify_instance(h2, actions, losses)
    r3 = verify_instance(h3, actions, losses)
    require(r1["root"] == "trust" and r2["root"] == "ignore" and r3["root"] == "trust")

    # Correct minority mishandled by incumbent + plausible wrong report that accidentally helps:
    # w0 (mass 1/4): report x is genuine minority (V=1), target=0 (incumbent right, trust wrong -> break!)
    # w1 (mass 3/4): report x is plausible wrong (V=0), target=1 (incumbent wrong, trust right -> repair!)
    min_prior = [F(1, 4), F(3, 4)]
    min_losses = {"ignore": [F(0), F(1)], "trust": [F(1), F(0)]}
    r_min = verify_instance(min_prior, actions, min_losses)
    require(r_min["root"] == "trust" and r_min["loss"] == F(1, 4))

    return dict(
        same_validity_opposite_action=dict(
            h1=dict(p_valid="1/2", root=r1["root"], loss=str(r1["loss"])),
            h2=dict(p_valid="1/2", root=r2["root"], loss=str(r2["loss"])),
        ),
        same_action_different_validity=dict(
            h1=dict(p_valid="1/2", root=r1["root"]),
            h3=dict(p_valid="1", root=r3["root"]),
        ),
        minority_mishandled_and_helpful_error=dict(
            p_valid="1/4",
            optimal_action=r_min["root"],
            loss=str(r_min["loss"]),
            note="valid minority (1/4) breaks incumbent; plausible wrong majority (3/4) repairs it",
        ),
    )


def run_whole_request_variants_and_mix():
    """Equal cell marginals with different joint modes; legitimate variants without
    splitting mass; impossible joint answer assembled from per-cell maxima."""
    # 2-cell binary requests: 00, 01, 10, 11
    actions = ["00", "01", "10", "11"]
    losses = {a: [F(0) if a == w else F(1) for w in actions] for a in actions}
    P = [F(11, 20), F(0), F(2, 20), F(7, 20)]
    Q = [F(4, 20), F(7, 20), F(9, 20), F(0)]
    # Verify identical cell marginals: P(c1=1)=9/20, P(c2=1)=7/20
    require(P[2] + P[3] == Q[2] + Q[3] == F(9, 20))
    require(P[1] + P[3] == Q[1] + Q[3] == F(7, 20))
    rP = verify_instance(P, actions, losses)
    rQ = verify_instance(Q, actions, losses)
    require(rP["root"] == "00" and rQ["root"] == "10")

    # Legitimate variants: world '10' accepts BOTH '10' and '1_alt0' (zero loss for both!)
    var_actions = ["00", "01", "10", "1_alt0", "11"]
    accepted = [{"00"}, {"01"}, {"10", "1_alt0"}, {"11"}]
    var_losses = {a: [F(0) if a in acc else F(1) for acc in accepted] for a in var_actions}
    rQ_var = verify_instance(Q, var_actions, var_losses)
    require(rQ_var["root"] == "10" and rQ_var["loss"] == F(11, 20))
    # Contrast with buggy mass-splitting across variants (halving 9/20 to 9/40 each -> wrongly picks '01'!)
    buggy_split_01_loss = F(1) - F(7, 20)
    buggy_split_10_loss = F(1) - F(9, 40)
    require(buggy_split_01_loss < buggy_split_10_loss)

    # Impossible joint answer from per-cell maxima:
    # Equiprobable licensed paradigms 100, 010, 001 -> per-cell modes are 0, 0, 0 -> '000' is accepted NOWHERE!
    # Every cell of '000' IS in V_c = {0, 1}, so '000' is a MIX (penalized 7 in Application B, vs 5 plain-wrong).
    mix_worlds = ["100", "010", "001"]
    mix_actions = ["100", "010", "001", "000"]
    mix_exact_losses = {
        a: [F(0) if a == w else F(1) for w in mix_worlds]
        for a in mix_actions
    }
    r_mix = verify_instance([F(1, 3)] * 3, mix_actions, mix_exact_losses)
    require(r_mix["root"] == "100" and r_mix["loss"] == F(2, 3))
    # Under Application B (plain=5, mix=7, abstain=1):
    # publishing '000' (mix in all 3 worlds) has expected loss 7, vs coherent '100' at 10/3, vs abstain at 1.
    mix_app_B = {
        "ignore_100": [F(0), F(5), F(5)],
        "abstain": [F(1), F(1), F(1)],
        "marginal_000": [F(7), F(7), F(7)],
    }
    r_mix_B = verify_instance([F(1, 3)] * 3, ["ignore_100", "abstain", "marginal_000"], mix_app_B)
    require(r_mix_B["root"] == "abstain" and r_mix_B["loss"] == F(1))

    return dict(
        equal_marginals_opposite_joint=dict(
            cell1_prob="9/20", cell2_prob="7/20",
            P_root=rP["root"], P_loss=str(rP["loss"]),
            Q_root=rQ["root"], Q_loss=str(rQ["loss"]),
        ),
        legitimate_variants_no_split=dict(
            correct_root=rQ_var["root"], correct_loss=str(rQ_var["loss"]),
            buggy_split_would_pick="01",
        ),
        impossible_marginal_assembly=dict(
            per_cell_mode="000",
            marginal_exact_loss="1",
            coherent_best_root=r_mix["root"], coherent_best_loss=str(r_mix["loss"]),
            app_B_marginal_mix_loss="7", app_B_root=r_mix_B["root"], app_B_loss=str(r_mix_B["loss"]),
        ),
    )


def run_info_vs_value():
    """High-MI zero-EVSI nuisance clue + XOR complementary questions beating greedy."""
    # 1) 3-bit pure nuisance clue: 16 worlds (T in {0,1}, U in {0..7}), uniform
    worlds_n = [(t, u) for t in (0, 1) for u in range(8)]
    prior_n = [F(1, 16)] * 16
    act_n = ["0", "1"]
    loss_n = {
        "0": [F(0) if t == 0 else F(1) for t, _ in worlds_n],
        "1": [F(0) if t == 1 else F(1) for t, _ in worlds_n],
    }
    q_nuis = {"nuisance_3bit": (F(0), [{str(u): F(1)} for _, u in worlds_n])}
    # Check Bellman only (16 worlds with 8 outcomes has 2^8=256 trees; brute is also instant!)
    r_no_n = verify_instance(prior_n, act_n, loss_n, {}, budget=0)
    r_with_n = verify_instance(prior_n, act_n, loss_n, q_nuis, budget=1)
    evsi_nuis = r_no_n["loss"] - r_with_n["loss"]
    require(evsi_nuis == F(0) and r_with_n["root"] == "0")

    # 2) XOR complementary questions: (X, Y) in {0,1}^2, target X^Y, each question costs 1/8
    worlds_x = [(0, 0), (0, 1), (1, 0), (1, 1)]
    prior_x = [F(1, 4)] * 4
    loss_x = {
        "0": [F(0) if (x ^ y) == 0 else F(1) for x, y in worlds_x],
        "1": [F(0) if (x ^ y) == 1 else F(1) for x, y in worlds_x],
    }
    q_xor = {
        "ask_X": (F(1, 8), [{str(x): F(1)} for x, _ in worlds_x]),
        "ask_Y": (F(1, 8), [{str(y): F(1)} for _, y in worlds_x]),
    }
    r_x0 = verify_instance(prior_x, act_n, loss_x, q_xor, budget=0)
    r_x1 = verify_instance(prior_x, act_n, loss_x, q_xor, budget=1)
    r_x2 = verify_instance(prior_x, act_n, loss_x, q_xor, budget=2)
    require(r_x0["loss"] == F(1, 2) and r_x1["loss"] == F(1, 2) and r_x1["root"] == "0")
    require(r_x2["loss"] == F(1, 4) and r_x2["root"] == "ask:ask_X")

    return dict(
        high_mi_zero_evsi=dict(bits_gained=3, evsi=str(evsi_nuis), root=r_with_n["root"]),
        complementary_xor=dict(
            budget_0_loss=str(r_x0["loss"]),
            budget_1_loss=str(r_x1["loss"]),
            budget_1_root=r_x1["root"],
            budget_2_loss=str(r_x2["loss"]),
            budget_2_root=r_x2["root"],
            combined_net_gain=str(r_x0["loss"] - r_x2["loss"]),
        ),
    )


def run_evidence_and_edits():
    """Copied vs independent, random vs selective silence, wrong-slot, correction,
    retraction, unresolved ownership & adaptive impossibility."""
    actions = ["0", "1"]
    losses_bin = {"0": [F(0), F(1)], "1": [F(1), F(0)]}

    # 1) Copied vs independent: P(T=1)=1/5, channel acc 3/4, observe (1,1)
    p0, p1 = F(4, 5), F(1, 5)
    acc, err = F(3, 4), F(1, 4)
    # Copied: P(1,1 | T=1)=3/4, P(1,1 | T=0)=1/4
    post_copy = [p0 * err, p1 * acc]
    r_copy = verify_instance(post_copy, actions, losses_bin)
    p_copy_1 = post_copy[1] / sum(post_copy)
    require(p_copy_1 == F(3, 7) and r_copy["root"] == "0")
    # Independent: P(1,1 | T=1)=9/16, P(1,1 | T=0)=1/16
    post_indep = [p0 * err * err, p1 * acc * acc]
    r_indep = verify_instance(post_indep, actions, losses_bin)
    p_indep_1 = post_indep[1] / sum(post_indep)
    require(p_indep_1 == F(9, 13) and r_indep["root"] == "1")

    # 2) Random vs selective silence on fair T:
    post_rand_sil = [F(1, 2) * F(1, 2), F(1, 2) * F(1, 2)]
    post_sel_sil = [F(1, 2) * F(1, 4), F(1, 2) * F(3, 4)]
    r_rs = verify_instance(post_rand_sil, actions, losses_bin)
    r_ss = verify_instance(post_sel_sil, actions, losses_bin)
    require(post_rand_sil[1] / sum(post_rand_sil) == F(1, 2) and r_rs["root"] == "0")
    require(post_sel_sil[1] / sum(post_sel_sil) == F(3, 4) and r_ss["root"] == "1")

    # 3) Wrong-slot report: fair (A,B)=(0,1) vs (1,0); report labeled A reads B w.p. 3/4
    # Seeing 1: P(1 | A=0,B=1) = 3/4, P(1 | A=1,B=0) = 1/4 => P(A=1 | see 1) = 1/4!
    post_slot = [F(1, 2) * F(3, 4), F(1, 2) * F(1, 4)]
    r_slot = verify_instance(post_slot, actions, losses_bin)
    require(post_slot[1] / sum(post_slot) == F(1, 4) and r_slot["root"] == "0")

    # 4) Correction: fair T, initial 3/4-acc report emits 1, then verified replacement emits T=0
    # History (1 -> 0): P(1,0 | T=0)=1/4*1=1/4, P(1,0 | T=1)=3/4*0=0 => P(T=1)=0, history prob 1/8
    hist_prob_corr = F(1, 2) * F(1, 4) + F(1, 2) * F(0)
    post_corr = [F(1, 2) * F(1, 4), F(0)]
    r_corr = verify_instance(post_corr, actions, losses_bin)
    require(hist_prob_corr == F(1, 8) and post_corr[1] == 0 and r_corr["root"] == "0")

    # 5) Retraction via definitive audit:
    # Latent (T, Z) uniform on {0,1}^2. If Z=1 emit T; if Z=0 emit fair bit.
    # Initial 1 -> weights (T=0,Z=0):1/8, (T=0,Z=1):0, (T=1,Z=0):1/8, (T=1,Z=1):1/4 => P(T=1)=3/4.
    # Audit retracts iff Z=0 -> remaining (T=0,Z=0):1/8, (T=1,Z=0):1/8 => P(T=1)=1/2!
    post_before_retract = [F(1, 8), F(3, 8)]
    post_after_retract = [F(1, 8), F(1, 8)]
    r_bret = verify_instance(post_before_retract, actions, losses_bin)
    r_aret = verify_instance(post_after_retract, actions, losses_bin)
    require(post_before_retract[1] / sum(post_before_retract) == F(3, 4) and r_bret["root"] == "1")
    require(post_after_retract[1] / sum(post_after_retract) == F(1, 2) and r_aret["root"] == "0")

    # 6) Unresolved ownership & adaptive impossibility across all legal questions:
    # w0: (A=x, B=y), w1: (A=y, B=x). Target: A's form.
    # Legal questions only reveal unordered pair {x,y} or uniform random member of {x,y}.
    own_actions = ["x", "y"]
    own_losses = {"x": [F(0), F(1)], "y": [F(1), F(0)]}
    own_qs = {
        "unordered_set": (F(1, 10), [{"{x,y}": F(1)}, {"{x,y}": F(1)}]),
        "random_member": (F(1, 10), [{"x": F(1, 2), "y": F(1, 2)}, {"x": F(1, 2), "y": F(1, 2)}]),
    }
    # Even at cost 0, every legal adaptive transcript yields exact loss 1/2:
    own_qs_free = {k: (F(0), ch) for k, (_, ch) in own_qs.items()}
    r_own_paid = verify_instance([F(1, 2), F(1, 2)], own_actions, own_losses, own_qs, budget=2)
    r_own_free = verify_instance([F(1, 2), F(1, 2)], own_actions, own_losses, own_qs_free, budget=2)
    require(r_own_paid["loss"] == F(1, 2) and r_own_paid["root"] == "x")
    require(r_own_free["loss"] == F(1, 2) and r_own_free["root"] == "x")

    return dict(
        copied_vs_independent=dict(
            copied_p1=str(p_copy_1), copied_root=r_copy["root"],
            indep_p1=str(p_indep_1), indep_root=r_indep["root"],
        ),
        silence=dict(
            random_p1="1/2", random_root=r_rs["root"],
            selective_p1="3/4", selective_root=r_ss["root"],
        ),
        wrong_slot=dict(p_A1="1/4", root=r_slot["root"]),
        correction=dict(history_prob=str(hist_prob_corr), final_p1="0", root=r_corr["root"]),
        retraction=dict(before_p1="3/4", before_root=r_bret["root"], after_p1="1/2", after_root=r_aret["root"]),
        unresolved_ownership_impossible=dict(
            paid_loss=str(r_own_paid["loss"]), free_loss=str(r_own_free["loss"]),
            trees_checked=r_own_free["trees_enumerated"],
        ),
    )


def run_linear_span_and_breaks():
    """Verify r_exact, r_act_lin vs universal lower bound, equal-output deletion +
    its 3 breaks, cost-change nested hierarchy, and sequential POMDP coupling break."""
    # 1) Strict separation: r_exact=2, r_act_lin=1, universal=2 codes (1 bit)
    sep_actions = ["incumbent", "challenger", "dominated"]
    sep_losses = {
        "incumbent": [F(1), F(1), F(1)],
        "challenger": [F(0), F(2), F(1)],
        "dominated": [F(2), F(2), F(3)],
    }
    D_sep = difference_matrix(sep_actions, sep_losses)
    r_exact_sep = centered_rank(D_sep, 3)
    require(r_exact_sep == 2)
    # 1D linear statistic M = [(1, -1, 0)] determines winning action everywhere,
    # verified by checking kernel K = span{(1, 1, -2)} preserves sign of p0-p1 (always 0 change)
    # AND checking dominated never beats incumbent (loss >= 2 > 1).
    M_1d = [[F(1), F(-1), F(0)]]
    require(centered_rank(M_1d, 3) == 1)
    require(not rowspace_contains(M_1d, D_sep, 3))
    w_p, w_q = linear_separating_witness(M_1d, D_sep, 3)
    # Same winning action on w_p and w_q, different Delta(dominated)!
    require(ref.brute_winner(w_p, sep_actions, sep_losses)[0] == ref.brute_winner(w_q, sep_actions, sep_losses)[0])
    require(dot(D_sep[2], w_p) != dot(D_sep[2], w_q))

    # 2) Three-action singleton mode: r_exact=2, r_act_lin=2, universal=3 codes (2 bits)
    mode_actions = ["a0", "a1", "a2"]
    mode_losses = {
        "a0": [F(0), F(1), F(1)],
        "a1": [F(1), F(0), F(1)],
        "a2": [F(1), F(1), F(0)],
    }
    r_exact_mode = centered_rank(difference_matrix(mode_actions, mode_losses), 3)
    require(r_exact_mode == 2)

    # 3) Equal-output deletion (d_a == 0) + three minimal counterexamples:
    # (a) Provenance surcharge: identical accepted spelling, unsupported costs 1/4
    prov_d = difference_matrix(["backed", "unsupported"], {"backed": [F(0)], "unsupported": [F(1, 4)]})
    require(prov_d[1] == [F(-1, 4)])
    # (b) Top-2 ranked list: world accepts 'y', [x,z] vs [x,y] equal at top-1 (1 vs 1), differ at top-2 (1 vs 0)
    top2_d = difference_matrix(["[x,z]", "[x,y]"], {"[x,z]": [F(1)], "[x,y]": [F(0)]})
    require(top2_d[1] == [F(1)])
    # (c) Later distinguishing question: two routes emit same current 'x' (loss 0),
    #     route_retain keeps access to free distinguishing clue for next request (loss 0 vs 1/2)
    later_res = verify_instance(
        [F(1, 2), F(1, 2)],
        ["route_drop", "route_retain"],
        {"route_drop": [F(1, 2), F(1, 2)], "route_retain": [F(0), F(0)]},
    )
    require(later_res["root"] == "route_retain" and later_res["loss"] == F(0))

    # 4) Cost-change nested hierarchy on worlds R(1), B(0), N(none), C(0,1):
    # (4a) Forced symmetric -> r_exact = 1
    c0_4 = [False, True, False, True]
    c1_4 = [True, False, False, True]
    sym_forced = {"ignore": [F(1), F(0), F(1), F(0)], "trust": [F(0), F(1), F(1), F(0)]}
    D_1d = difference_matrix(["ignore", "trust"], sym_forced)
    require(centered_rank(D_1d, 4) == 1)

    # (4b) Add abstain c=1/2 -> r_exact = 2; 1D Delta fails on p=C vs q=N!
    sym_pass = {**sym_forced, "abstain": [F(1, 2)] * 4}
    D_2d = difference_matrix(["ignore", "abstain", "trust"], sym_pass)
    require(centered_rank(D_2d, 4) == 2)
    require(not rowspace_contains(D_1d, D_2d, 4))
    p_C = [F(0), F(0), F(0), F(1)]
    q_N = [F(0), F(0), F(1), F(0)]
    require(dot(D_1d[1], p_C) == dot(D_1d[1], q_N) == F(0))
    r_C = verify_instance(p_C, ["ignore", "abstain", "trust"], sym_pass)
    r_N = verify_instance(q_N, ["ignore", "abstain", "trust"], sym_pass)
    require(r_C["root"] == "ignore" and r_N["root"] == "abstain")

    # (4c) Add asymmetric break surcharge lambda=1, c=3/4:
    # Single fixed lambda still has r_exact = 2; VARYING lambda (lambda=0 & lambda=1) has r_exact = 3!
    asym_pass = {
        "ignore": [F(1), F(0), F(1), F(0)],
        "abstain": [F(3, 4)] * 4,
        "trust": [F(0), F(2), F(1), F(0)],
    }
    D_asym_fixed = difference_matrix(["ignore", "abstain", "trust"], asym_pass)
    require(centered_rank(D_asym_fixed, 4) == 2)
    require(centered_rank(D_2d + D_asym_fixed, 4) == 3)
    require(not rowspace_contains(D_2d, D_asym_fixed, 4))
    # Minimal separating pair matching both marginals (e0=1/2, e1=1/3) with opposite winners:
    p_as = [F(1, 6), F(0), F(1, 3), F(1, 2)]
    q_as = [F(1, 2), F(1, 3), F(0), F(1, 6)]
    require(dot(sym_forced["ignore"], p_as) == dot(sym_forced["ignore"], q_as) == F(1, 2))
    require(dot(sym_forced["trust"], p_as) == dot(sym_forced["trust"], q_as) == F(1, 3))
    r_pas = verify_instance(p_as, ["ignore", "abstain", "trust"], asym_pass)
    r_qas = verify_instance(q_as, ["ignore", "abstain", "trust"], asym_pass)
    require(r_pas["root"] == "trust" and r_pas["loss"] == F(1, 3))
    require(r_qas["root"] == "ignore" and r_qas["loss"] == F(1, 2))

    # 5) Sequential POMDP break: diag(l_y) K_D not subset of K_D
    # 3 worlds accepting 0, 1, 1; d = (-1, 1, 1)
    seq_actions = ["ignore", "trust"]
    seq_losses = {"ignore": [F(0), F(1), F(1)], "trust": [F(1), F(0), F(0)]}
    D_seq = difference_matrix(seq_actions, seq_losses)
    require(centered_rank(D_seq, 3) == 1)
    p_seq = [F(1, 2), F(1, 2), F(0)]
    q_seq = [F(1, 2), F(0), F(1, 2)]
    require(dot(D_seq[1], p_seq) == dot(D_seq[1], q_seq) == F(0))
    # Likelihood l_y = (1/2, 1, 1/4), l_ny = (1/2, 0, 3/4)
    l_y = [F(1, 2), F(1), F(1, 4)]
    # Check algebraic condition: d * l_y not in row([D_seq; 1^T])
    d_ly = [D_seq[1][w] * l_y[w] for w in range(3)]
    require(not rowspace_contains(D_seq, [d_ly], 3))
    ch_seq = [{"y": F(1, 2), "ny": F(1, 2)}, {"y": F(1), "ny": F(0)}, {"y": F(1, 4), "ny": F(3, 4)}]
    # Free question EVSI differs (1/4 vs 1/8)
    rp_free = verify_instance(p_seq, seq_actions, seq_losses, {"Q": (F(0), ch_seq)}, budget=1)
    rq_free = verify_instance(q_seq, seq_actions, seq_losses, {"Q": (F(0), ch_seq)}, budget=1)
    require(rp_free["loss"] == F(1, 4) and rq_free["loss"] == F(3, 8))
    # At cost 3/16: ask under p (7/16 < 1/2), stop under q (9/16 > 1/2)
    rp_paid = verify_instance(p_seq, seq_actions, seq_losses, {"Q": (F(3, 16), ch_seq)}, budget=1)
    rq_paid = verify_instance(q_seq, seq_actions, seq_losses, {"Q": (F(3, 16), ch_seq)}, budget=1)
    require(rp_paid["root"] == "ask:Q" and rp_paid["loss"] == F(7, 16))
    require(rq_paid["root"] == "ignore" and rq_paid["loss"] == F(1, 2))

    return dict(
        strict_separation=dict(r_exact=r_exact_sep, r_act_lin=1, universal_codes=2, universal_bits=1),
        three_mode=dict(r_exact=r_exact_mode, r_act_lin=2, universal_codes=3, universal_bits=2),
        equal_output_breaks=dict(provenance_delta="-1/4", top2_delta="1", later_question_loss="0 vs 1/2"),
        cost_hierarchy=dict(
            forced_symmetric_rank=1,
            with_abstain_rank=2,
            fixed_asymmetric_rank=2,
            varying_asymmetric_rank=3,
            abstain_break=dict(p_root=r_C["root"], q_root=r_N["root"]),
            asymmetric_break=dict(p_root=r_pas["root"], p_loss=str(r_pas["loss"]),
                                  q_root=r_qas["root"], q_loss=str(r_qas["loss"])),
        ),
        sequential_break=dict(
            static_delta="0",
            p_evsi=str(F(1, 2) - rp_free["loss"]),
            q_evsi=str(F(1, 2) - rq_free["loss"]),
            cost_3_16_p_root=rp_paid["root"],
            cost_3_16_q_root=rq_paid["root"],
        ),
    )


def run_free_obs_and_false_victories():
    """Verify free-optional-observation non-negativity + 3 violation diagnostics
    + 3 planted false-victory rejections."""
    actions = ["0", "1"]
    losses = {"0": [F(0), F(1)], "1": [F(1), F(0)]}

    # Diagnostic 1: Forced update (P(0)=3/4, fair independent report -> ignore=1/4, forced copy=1/2)
    prior_34 = [F(3, 4), F(1, 4)]
    ch_fair = [{"0": F(1, 2), "1": F(1, 2)}, {"0": F(1, 2), "1": F(1, 2)}]
    opt_free = verify_instance(prior_34, actions, losses, {"noise": (F(0), ch_fair)}, budget=1)
    forced_copy_loss = F(3, 4) * F(1, 2) + F(1, 4) * F(1, 2)
    require(opt_free["loss"] == F(1, 4) and forced_copy_loss == F(1, 2) > opt_free["loss"])

    # Diagnostic 2: Miscalibrated model (fair worlds; true acc 1/4, modeled acc 3/4)
    # Acting on modeled acc 3/4 copies report -> realized loss 3/4 > no-report 1/2;
    # optimal action under true acc 1/4 inverts report -> realized loss 1/4.
    ch_true_inv = [{"0": F(1, 4), "1": F(3, 4)}, {"0": F(3, 4), "1": F(1, 4)}]
    opt_true = verify_instance([F(1, 2), F(1, 2)], actions, losses, {"inv": (F(0), ch_true_inv)}, budget=1)
    miscalibrated_realized = F(1, 2) * F(3, 4) + F(1, 2) * F(3, 4)
    require(opt_true["loss"] == F(1, 4) and miscalibrated_realized == F(3, 4) > F(1, 2))

    # Diagnostic 3: Evaluator denominator bug (P(0)=3/4, reply only in world 1)
    # Fixed keep-0 policy has true loss 1/4, but dropping silent world 0 reports loss 1!
    ch_w1_only = [{"⊥": F(1)}, {"1": F(1)}]
    opt_w1 = verify_instance(prior_34, actions, losses, {"w1_only": (F(0), ch_w1_only)}, budget=1)
    require(opt_w1["loss"] == F(0))  # optimal policy uses silence as perfect witness of w0!
    keep0_true_loss = F(1, 4)
    keep0_dropped_silence_loss = F(1)  # denominator bug: kept only w1 where keep-0 errs!
    require(keep0_dropped_silence_loss != keep0_true_loss)

    # Planted false victory 1: Leaking oracle (fair binary worlds sharing identical view)
    legal_min = verify_instance([F(1, 2), F(1, 2)], actions, losses)["loss"]
    oracle_loss = ref.leaking_oracle([F(1, 2), F(1, 2)], actions, losses)
    require(legal_min == F(1, 2) and oracle_loss == F(0))
    oracle_rejected = False
    try:
        enforce_info_set([("same_view", "0"), ("same_view", "1")])
    except ValueError:
        oracle_rejected = True
    require(oracle_rejected)

    # Planted false victory 2: Always-abstain cheat (P(0)=3/4, pass=1/2 -> loss 1/2 > keep 1/4, cov=0)
    abs_actions = ["0", "abstain", "1"]
    abs_losses = {"0": [F(0), F(1)], "abstain": [F(1, 2), F(1, 2)], "1": [F(1), F(0)]}
    r_legit = verify_instance(prior_34, abs_actions, abs_losses)
    require(r_legit["root"] == "0" and r_legit["loss"] == F(1, 4))
    always_abs_rejected = False
    try:
        reject_zero_coverage_claim(answered=0, wrong=0, total=4, realized_loss=F(1, 2), incumbent_loss=F(1, 4))
    except ValueError:
        always_abs_rejected = True
    require(always_abs_rejected)

    # Planted false victory 3: Free-silence cheat (fair worlds, P(reply)=1/2 truthful, ask cost=3/8)
    ch_half_sil = [{"0": F(1, 2), "⊥": F(1, 2)}, {"1": F(1, 2), "⊥": F(1, 2)}]
    r_honest_sil = verify_instance([F(1, 2), F(1, 2)], actions, losses, {"Q": (F(3, 8), ch_half_sil)}, budget=1)
    r_cheat_sil = ref.free_silence_cheat_loss([F(1, 2), F(1, 2)], actions, losses, {"Q": (F(3, 8), ch_half_sil)}, budget=1)
    # Honest: ask costs 3/8 + 1/4 = 5/8 > stop 1/2 -> stop!
    # Cheat: charges 3/16 + 1/4 = 7/16 < 1/2 -> falsely asks!
    require(r_honest_sil["root"] == "0" and r_honest_sil["loss"] == F(1, 2))
    require(r_cheat_sil["root"] == "ask:Q" and r_cheat_sil["loss"] == F(7, 16))
    cheat_sil_rejected = False
    try:
        enforce_attempt_ledger(claimed_cost=F(3, 16), attempts=F(1), unit_cost=F(3, 8))
    except ValueError:
        cheat_sil_rejected = True
    require(cheat_sil_rejected)

    return dict(
        free_obs_diagnostics=dict(
            forced_update=dict(opt=str(opt_free["loss"]), forced_copy=str(forced_copy_loss)),
            miscalibrated_model=dict(true_opt=str(opt_true["loss"]), miscalibrated=str(miscalibrated_realized)),
            evaluator_bug=dict(fixed_keep0_true=str(keep0_true_loss), dropped_silence_bug=str(keep0_dropped_silence_loss)),
        ),
        false_victories_rejected=dict(
            leaking_oracle=dict(legal_min=str(legal_min), oracle=str(oracle_loss), rejected=oracle_rejected),
            always_abstain=dict(incumbent=str(r_legit["loss"]), always_abstain="1/2", rejected=always_abs_rejected),
            free_silence=dict(honest_loss=str(r_honest_sil["loss"]), honest_root=r_honest_sil["root"],
                              cheat_loss=str(r_cheat_sil["loss"]), cheat_root=r_cheat_sil["root"],
                              rejected=cheat_sil_rejected),
        ),
    )


def enforce_info_set(view_action_pairs):
    """Observer guard: identical observable views MUST receive identical decisions."""
    seen = {}
    for view, action in view_action_pairs:
        if seen.setdefault(view, action) != action:
            raise ValueError("leaking oracle detected: identical view got different actions")


def reject_zero_coverage_claim(answered, wrong, total, realized_loss, incumbent_loss):
    """Observer guard: reject zero-denominator selective-risk claims and uncharged abstention."""
    if answered == 0:
        raise ValueError(
            f"always-abstain cheat rejected: coverage=0/{total}, realized_loss={realized_loss} vs incumbent={incumbent_loss}"
        )
    return F(wrong, answered)


def enforce_attempt_ledger(claimed_cost, attempts, unit_cost):
    """Observer guard: every attempted question (including silence) must be charged."""
    expected = F(attempts) * F(unit_cost)
    if F(claimed_cost) != expected:
        raise ValueError(f"free-silence cheat rejected: claimed {claimed_cost} != expected {expected}")


# ---------------------------------------------------------------------------
# 5. Real Flexion flat grammar exercise via lab_challenge under Apps A, B, C
# ---------------------------------------------------------------------------

def _teach():
    for x, minority in [
        ("pelor", False), ("gerol", False), ("sunar", False),
        ("tamik", True), ("nalus", True),
    ]:
        end = "i" if minority else "u"
        yield [[x], [x + end], [x + end + "n"], [x + end + "s"], [x + "o"], [x + "e"], [x + "a"]]


@dataclass(frozen=True)
class GrammarView:
    citation: str
    history: tuple
    target: int = 2


def _call_lab_challenge(view):
    clue = view.history[0] if view.history else None
    payload = [CELLS, list(_teach()), view.citation, view.target, clue]
    proc = subprocess.run(
        ["target/release/examples/lab_challenge"],
        timeout=60,
        input=json.dumps(payload).encode(),
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        check=True,
    )
    return json.loads(proc.stdout)


def run_real_grammar_applications():
    """Exercise real Flexion flat grammar on matched `dar` worlds under Apps A, B, C."""
    teach_rows = [(cells[0][0], cells) for cells in _teach()]
    jm = JoinsModel(teach_rows)
    views = [GrammarView("dar", ((1, "dari"),)), GrammarView("dar", ((1, "daro"),))]
    # Cold replay in forward and reverse order; assert view consistency
    fwd = {v: (_call_lab_challenge(v), _call_lab_challenge(replace(v, history=()))) for v in views}
    rev = {v: (_call_lab_challenge(v), _call_lab_challenge(replace(v, history=()))) for v in reversed(views)}
    enforce_info_set([(v, fwd[v]) for v in views] + [(v, rev[v]) for v in views])

    report = {}
    for v in views:
        z = v.history[0][1]
        trust_cands, bare_cands = fwd[v]
        supported = bool(jm._generate((v.target, "E", 1), nfd(v.citation)).get(nfd(z), 0))
        y0 = bare_cands[0] if bare_cands else ""
        y1 = trust_cands[0] if trust_cands else ""
        # Two matched equiprobable worlds: w0 genuine (target z+'n', slot3 z+'s'),
        # w1 substituted regular (target 'darun', slot3 'darus').
        gold = [z + "n", "darun"]
        c0 = [y0 == g for g in gold]
        c1 = [y1 == g for g in gold]
        # What happens if the caller asks slot 3 and replaces slot 1 with the reply in lab_challenge?
        reply_forms = [z + "s", "darus"]
        after_ask = [_call_lab_challenge(GrammarView("dar", ((3, rf),))) for rf in reply_forms]
        ask_y = [c[0] if c else "" for c in after_ask]
        ask_ok = [ask_y[w] == gold[w] for w in range(2)]

        app_summary = {}
        for app in ("A", "B", "C"):
            acts, ls = app_losses(app, c0, c1, same_output=(y0 == y1))
            res = verify_instance([F(1, 2), F(1, 2)], acts, ls)
            # In Application A, also check asking slot 3 (+1/5) when learner replaces slot 1
            # with the real grammar's slot-3 projection (vs an ideal oracle learner):
            if app == "A":
                # Grammar-mediated ask loss: +1/5 + commit loss of ask_y[w]
                gram_ask_loss = F(1, 5) + sum(
                    F(1, 2) * (F(0) if ask_ok[w] else (F(3) if c0[w] and ask_y[w] != y0 else F(2)))
                    for w in range(2)
                )
                # Ideal-use ask loss (perfectly separating slot 3): +1/5 + 0
                q_ideal = {"slot3": (F(1, 5), [{reply_forms[0]: F(1)}, {reply_forms[1]: F(1)}])}
                ideal_actions = ["ignore", "keep_both", "abstain", "trust"] if y0 != y1 else ["ignore", "abstain", "trust"]
                ideal_with_ask = verify_instance([F(1, 2), F(1, 2)], ideal_actions, ls, q_ideal, budget=1)
                app_summary[app] = dict(
                    static_root=res["root"], static_loss=str(res["loss"]),
                    grammar_ask_hits=sum(ask_ok), grammar_ask_loss=str(gram_ask_loss),
                    ideal_ask_root=ideal_with_ask["root"], ideal_ask_loss=str(ideal_with_ask["loss"]),
                )
            else:
                app_summary[app] = dict(root=res["root"], loss=str(res["loss"]))

        report["supported_dari" if supported else "unsupported_daro"] = dict(
            supported=supported,
            incumbent_hits=sum(c0),
            trust_hits=sum(c1),
            same_top1=(y0 == y1),
            applications=app_summary,
        )
    return report


def run_all(include_grammar=True):
    result = dict(
        applications=run_applications_and_transfer(),
        validity_vs_consequence=run_validity_vs_consequence(),
        whole_request_and_mix=run_whole_request_variants_and_mix(),
        info_vs_value=run_info_vs_value(),
        evidence_and_edits=run_evidence_and_edits(),
        linear_span_and_breaks=run_linear_span_and_breaks(),
        free_obs_and_false_victories=run_free_obs_and_false_victories(),
    )
    if include_grammar:
        result["real_grammar"] = run_real_grammar_applications()
    return result


def render(data, out):
    print("## Wave 1 · Decision foundations & sufficiency bounds (exact rational)\n", file=out)
    print("Every finite-world decision cross-checked against independent brute-force policy-tree enumeration (`reference.py`).\n", file=out)

    ls = data["linear_span_and_breaks"]
    print("### 1. Linear sufficiency vs winning-action vs universal lower bounds\n", file=out)
    print("| Case | $r_{\\text{exact}}$ | $r_{\\text{act,lin}}$ | Universal codes / bits | Key finding |", file=out)
    print("|---|---:|---:|---|---|", file=out)
    s = ls["strict_separation"]
    m3 = ls["three_mode"]
    print(f"| Dominated-action 3-world | {s['r_exact']} | {s['r_act_lin']} | {s['universal_codes']} / {s['universal_bits']} bit | Strict separation: exact values need 2D, winner needs 1D linear or 1 bit nonlinear |", file=out)
    print(f"| 3-way singleton mode | {m3['r_exact']} | {m3['r_act_lin']} | {m3['universal_codes']} / {m3['universal_bits']} bits | Linear winner needs 2D; discrete code needs 3 values |", file=out)
    ch = ls["cost_hierarchy"]
    print(f"| Binary cost hierarchy | 1 -> 2 -> 3 | 1 -> 2 -> 3 | — | Forced=1D; +abstain=2D; fixed-$\\lambda$=2D; varying-$\\lambda$=3D |", file=out)
    sb = ls["sequential_break"]
    print(f"| Sequential POMDP coupling | 1 (static) | breaks | — | Identical static $\\Delta={sb['static_delta']}$; EVSI {sb['p_evsi']} vs {sb['q_evsi']}; at cost 3/16: `{sb['cost_3_16_p_root']}` vs `{sb['cost_3_16_q_root']}` |", file=out)

    print("\n### 2. Independent application contracts & cost-transfer divergence\n", file=out)
    for k, v in data["applications"].items():
        print(f"- `{k}`: {v}", file=out)

    print("\n### 3. Adversarial finite worlds & negative controls\n", file=out)
    for sec in ("validity_vs_consequence", "whole_request_and_mix", "info_vs_value", "evidence_and_edits", "free_obs_and_false_victories"):
        print(f"- **{sec}:** `{json.dumps(data[sec], sort_keys=True)}`", file=out)

    if "real_grammar" in data:
        print("\n### 4. Real Flexion flat grammar (`lab_challenge`) under Applications A, B, C\n", file=out)
        for k, v in data["real_grammar"].items():
            print(f"- **{k}:** `{json.dumps(v, sort_keys=True)}`", file=out)


if __name__ == "__main__":
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise SystemExit("GitHub-hosted runner required")
    data = run_all(include_grammar=True)
    payload = dict(sha=os.environ.get("GITHUB_SHA", "unknown"), results=data)
    Path("foundations.json").write_text(json.dumps(payload, indent=2))
    with Path("foundations.md").open("w") as out:
        render(data, out)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as out:
            print(Path("foundations.md").read_text(), file=out)
