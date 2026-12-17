"""Wave 2 Arena I · Controlled invented families, counterexample exchange verification,
and counterfactual log-unidentifiability quantification.

Varies report accuracy independently of error severity (Apps A, B, C, C') and
question cost/silence, including supported misinformation, genuine unsupported
evidence, correlated mistakes with multi-alternative paradigm bundles (nonzero
mix rate!), and badge inversion.
"""
from collections import defaultdict
from fractions import Fraction as F
import json
import math
import os
from pathlib import Path
import random

import consequence as cq
import contracts as ct
import grade as gr
import joint_robust as jr


def require(cond, msg="synthetic invariant failed"):
    if not cond:
        raise ValueError(msg)


# ---------------------------------------------------------------------------
# 1. Executable verification of ALL 2A & 2B counterexamples from exchange
# ---------------------------------------------------------------------------

def verify_counterexamples():
    """Verify every counterexample exchanged between Inventors 2A and 2B before coding."""
    out = {}

    # 2B -> 2A #1: Full Application B risk vector fails transfer to C
    # Outcomes in (R, B, N, C) order:
    # P: (C=0, R=0.75, B=0.10, N=0.15) -> (0.75, 0.10, 0.15, 0.0)
    # Q: (C=0.10, R=0.55, B=0.0, N=0.35) -> (0.55, 0.0, 0.35, 0.10)
    P = (0.75, 0.10, 0.15, 0.0)
    Q = (0.55, 0.0, 0.35, 0.10)
    lB_P = ct.expected_losses_from_rbnc("B", P)
    lB_Q = ct.expected_losses_from_rbnc("B", Q)
    for k in ("ignore", "abstain", "trust"):
        require(math.isclose(lB_P[k], lB_Q[k], abs_tol=1e-12), f"B risk mismatch on {k}")
    aC_P, lC_P = ct.bayes_action_from_rbnc("C", P)
    aC_Q, lC_Q = ct.bayes_action_from_rbnc("C", Q)
    require(aC_P == "abstain" and aC_Q == "trust")
    out["2B_vs_2A_full_B_risk_fails_C"] = dict(
        B_risks={k: round(v, 4) for k, v in lB_P.items()},
        C_P_action=aC_P, C_P_loss=round(lC_P, 4),
        C_Q_action=aC_Q, C_Q_loss=round(lC_Q, 4),
    )

    # 2B -> 1 #2: Identical terminal stats, opposite optimal A question
    # Exclusive 1/2 each: keep_both = 0.30. Ask costs 0.20, silence 0.20.
    # H separates when answered -> ask = 0.20 + 0.20*0.30 = 0.26 < 0.30.
    # J uninformative -> ask = 0.20 + 0.30 = 0.50 > 0.30.
    term_loss = ct.expected_losses_from_rbnc("A", (0.5, 0.5, 0.0, 0.0))["kb0"]
    require(math.isclose(term_loss, 0.3, abs_tol=1e-12))
    ask_H = 0.2 + 0.2 * term_loss
    ask_J = 0.2 + term_loss
    require(ask_H < term_loss < ask_J)
    out["2B_vs_1_terminal_bucket_fails_ask"] = dict(
        terminal_kb=round(term_loss, 4), ask_H=round(ask_H, 4), ask_J=round(ask_J, 4),
    )

    # 2A -> 3 #3: Misspecified corruption channel at zrank=0
    # True: P(zrank=0|valid)=0.3, P(zrank=0|invalid)=0.7, prior=0.75 -> p_valid = 9/16 = 0.5625
    # Misspecified diffuse channel: q_valid=0.6 vs q_invalid=0.25 -> p_hat = 0.878049
    # Forced B (trust iff p_R > 2/3): misspecified trusts (true loss 4.375), true/2b ignores (2.8125)
    p_true = (0.75 * 0.3) / (0.75 * 0.3 + 0.25 * 0.7)
    p_miss = (0.75 * 0.6) / (0.75 * 0.6 + 0.25 * 0.25)
    a_true, _ = ct.bayes_action_from_rbnc("forced_B", (p_true, 1.0 - p_true, 0.0, 0.0))
    a_miss, _ = ct.bayes_action_from_rbnc("forced_B", (p_miss, 1.0 - p_miss, 0.0, 0.0))
    true_loss_of_true = ct.expected_losses_from_rbnc("forced_B", (p_true, 1.0 - p_true, 0.0, 0.0))[a_true]
    true_loss_of_miss = ct.expected_losses_from_rbnc("forced_B", (p_true, 1.0 - p_true, 0.0, 0.0))[a_miss]
    require(a_true == "ignore" and a_miss == "trust" and true_loss_of_miss > true_loss_of_true + 1.5)
    out["2A_vs_3_misspecified_channel"] = dict(
        p_true=round(p_true, 4), p_miss=round(p_miss, 4),
        true_action=a_true, true_loss=round(true_loss_of_true, 4),
        miss_action=a_miss, miss_realized_loss=round(true_loss_of_miss, 4),
        regret=round(true_loss_of_miss - true_loss_of_true, 4),
    )

    # 2A -> 4 #4: Fréchet conservatism on Application C (m0=0.6, m1=0.8, true pB=0)
    # Marginals leave pB in [0, 0.2]. Losses in C: ignore=2, abstain=2, trust=1+15*pB in [1, 4].
    # Minimax regret over pB in [0, 0.2]:
    #   trust max regret = 4 - 2 = 2 (at pB=0.2); ignore/abstain max regret = 2 - 1 = 1 (at pB=0).
    # So Fréchet minimax picks ignore (realized loss 2) vs true optimal trust (realized loss 1)!
    frechet_lo, frechet_hi = max(0.0, 0.6 - 0.8), min(0.6, 1.0 - 0.8)
    require(math.isclose(frechet_lo, 0.0) and math.isclose(frechet_hi, 0.2))
    reg_trust = max((1.0 + 15.0 * pb) - min(2.0, 1.0 + 15.0 * pb) for pb in (frechet_lo, frechet_hi))
    reg_ignore = max(2.0 - min(2.0, 1.0 + 15.0 * pb) for pb in (frechet_lo, frechet_hi))
    require(reg_ignore < reg_trust)
    out["2A_vs_4_frechet_conservatism"] = dict(
        frechet_pB_bounds=[round(frechet_lo, 4), round(frechet_hi, 4)],
        frechet_regret_ignore=round(reg_ignore, 4),
        frechet_regret_trust=round(reg_trust, 4),
        frechet_realized_C_loss=2.0,
        true_joint_C_loss=1.0,
        log_unidentifiability_penalty=1.0,
    )

    # 2A preregistered 1D failure: same Delta_B = 0.5, opposite Delta_C (-0.5 vs +0.3)
    b1 = (0.3, 0.1, 0.0, 0.6)
    b2 = (0.14, 0.02, 0.0, 0.84)
    dB1 = 5 * b1[0] - 10 * b1[1]
    dB2 = 5 * b2[0] - 10 * b2[1]
    dC1 = 5 * b1[0] - 20 * b1[1]
    dC2 = 5 * b2[0] - 20 * b2[1]
    require(math.isclose(dB1, 0.5) and math.isclose(dB2, 0.5))
    require(dC1 < 0 < dC2)
    out["2A_preregistered_1D_sign_flip"] = dict(
        delta_B=[round(dB1, 4), round(dB2, 4)], delta_C=[round(dC1, 4), round(dC2, 4)],
    )
    return out


# ---------------------------------------------------------------------------
# 2. Controlled invented morphological families with multi-alternative bundles
# ---------------------------------------------------------------------------

def _make_invented_dataset(seed=2026, n_train=180, n_dev=120):
    """Build synthetic 7-cell morphological families with:
      - Majority regular class (60%)
      - Minority supported class (22%)
      - Multi-alternative coupled bundle class (12%) where two aligned paradigms
        coexist (a0/b0/c0 vs a1/b1/c1) so crossing them creates a REAL `mix`!
      - Genuine unsupported rare class (6%, unseen in training support)
    Each family has 3 lexemes sharing stem structure; train & dev are family-disjoint.
    """
    rng = random.Random(seed)
    vowels = ("a", "e", "o", "u")
    cons = ("b", "d", "g", "k", "m", "n", "p", "r", "s", "t")

    def make_stem(idx):
        return (
            cons[idx % len(cons)]
            + vowels[(idx // 3) % len(vowels)]
            + cons[(idx // 7 + 2) % len(cons)]
            + vowels[(idx // 11 + 1) % len(vowels)]
            + cons[(idx // 17 + 4) % len(cons)]
        )

    def make_entry(x, cls):
        # 7 cells: [citation, slot1, slot2, slot3, slot4, slot5, slot6]
        if cls == "maj":
            cells = [[x], [x + "u"], [x + "un"], [x + "us"], [x + "um"], [x + "ur"], [x + "ul"]]
            alts = [tuple(c[0] for c in cells[1:])]
        elif cls == "min":
            cells = [[x], [x + "i"], [x + "in"], [x + "is"], [x + "im"], [x + "ir"], [x + "il"]]
            alts = [tuple(c[0] for c in cells[1:])]
        elif cls == "bundle":
            # Two coherent paradigms: (e, en, es, em, er, el) and (a, an, as, am, ar, al)
            # Notice slot-wise V_c = {x+e, x+a}, so (x+en, x+as, x+em) is an IMPOSSIBLE MIX!
            cells = [
                [x],
                [x + "e", x + "a"],
                [x + "en", x + "an"],
                [x + "es", x + "as"],
                [x + "em", x + "am"],
                [x + "er", x + "ar"],
                [x + "el", x + "al"],
            ]
            alts = [
                (x + "e", x + "en", x + "es", x + "em", x + "er", x + "el"),
                (x + "a", x + "an", x + "as", x + "am", x + "ar", x + "al"),
            ]
        else:  # rare unsupported
            cells = [[x], [x + "y"], [x + "yn"], [x + "ys"], [x + "ym"], [x + "yr"], [x + "yl"]]
            alts = [tuple(c[0] for c in cells[1:])]
        return dict(x=x, cls=cls, cells=cells, alts=alts)

    def draw_cls():
        u = rng.random()
        if u < 0.60:
            return "maj"
        if u < 0.82:
            return "min"
        if u < 0.94:
            return "bundle"
        return "rare"

    train = []
    dev = []
    for i in range(n_train):
        # Rare class excluded from training so it is genuinely unsupported!
        c = draw_cls()
        if c == "rare":
            c = "maj"
        train.append(make_entry(make_stem(i) + f"t{i % 5}", c))
    for i in range(n_dev):
        dev.append(make_entry(make_stem(n_train + i) + f"d{i % 5}", draw_cls()))
    return train, dev


def run_invented_sweep():
    """Vary report accuracy pi independently of cost table (A, B, C, C') and question cost/silence,
    comparing Arm 1 (ignore/badge/table), Arm 2 (1d/3d), Arm 3 (marginal/coherent), and Arm 4 (robust)."""
    train_entries, dev_entries = _make_invented_dataset()
    train_rows = [(e["x"], e["cells"]) for e in train_entries]
    # Build coherent model WITH aligned_bundles=True so Arm 3b can detect mixes!
    cm = jr.CoherentModel(train_rows, aligned_bundles=True)

    # Target triple ts = (2, 3, 4), reported slot s = 1, askable slot q = 5
    s, ts, q = 1, (2, 3, 4), 5

    def incumbent_y0(x):
        return (x + "un", x + "us", x + "um")

    def supplied_y1(x, z):
        # Simple suffix transfer from reported slot 1 ending
        end = z[len(x):]
        if end in ("u", "i", "e", "a", "y"):
            return (x + end + "n", x + end + "s", x + end + "m")
        return incumbent_y0(x)

    def is_coherent(entry, y):
        return any(all(y[j] == alt[t - 1] for j, t in enumerate(ts)) for alt in entry["alts"])

    def is_mix(entry, y):
        if is_coherent(entry, y):
            return False
        return all(y[j] in entry["cells"][t] for j, t in enumerate(ts))

    # Build teaching OOF rows (3 folds) for Arm 1b & Arm 2 under nominal 75/25 badge channel
    oof_rows = []
    for idx, e in enumerate(train_entries):
        x = e["x"]
        y0 = incumbent_y0(x)
        possible = [x + "u", x + "i", x + "e", x + "a"]
        true_z = e["cells"][s][0]
        wrong_z = next(p for p in possible if p not in e["cells"][s])
        for valid, z in ((True, true_z), (False, wrong_z)):
            y1 = supplied_y1(x, z)
            o0 = is_coherent(e, y0)
            o1 = is_coherent(e, y1)
            for high in (True, False):
                w = 3.0 if valid == high else 1.0
                feat = {
                    "d": sum(1 for a, b in zip(y0, y1) if a != b),
                    "high": int(high),
                    "zrank": str(possible.index(z)) if z in possible and possible.index(z) < 2 else ("2+" if z in possible else "absent"),
                    "menu_big": 1,
                    "route_sign": 1 if y1 != y0 else 0,
                    "pmargin_hi": int(z in possible),
                }
                oof_rows.append(dict(fold=idx % 3, feat=feat, outcome=ct.outcome_index(o0, o1), weight=w, valid=valid))

    arm1b = cq.TrainTable().fit(oof_rows)
    arm2a = cq.ConsequenceTree(mode="1d", min_leaf_weight=40.0).fit_with_lofo(oof_rows)
    arm2b = cq.ConsequenceTree(mode="3d", min_leaf_weight=40.0).fit_with_lofo(oof_rows)
    arm2bf = cq.FactoredConsequence().fit_with_lofo(oof_rows)

    # Sweep across regimes:
    # 1) calibrated_75 (true pi matches badge 0.75 / 0.25)
    # 2) low_acc_25    (true pi = 0.25 even when badge says high — adversarial shift!)
    # 3) high_acc_90   (true pi = 0.90)
    # 4) inverted      (badge inverted: high -> 0.25, low -> 0.75)
    regimes = {
        "calibrated_75_25": {True: 0.75, False: 0.25},
        "low_acc_25": {True: 0.25, False: 0.25},
        "high_acc_90": {True: 0.90, False: 0.90},
        "inverted_badge": {True: 0.25, False: 0.75},
    }

    sweep_results = {}
    for rname, pi_map in regimes.items():
        totals = {app: defaultdict(float) for app in ("A", "B", "C", "C_prime", "forced_B")}
        tot_w = 0.0
        for e in dev_entries:
            x = e["x"]
            y0 = incumbent_y0(x)
            possible = [x + "u", x + "i", x + "e", x + "a"]
            true_z = e["cells"][s][0]
            wrong_z = next(p for p in possible if p not in e["cells"][s])
            for high in (True, False):
                pi_true = pi_map[high]
                pi_badge = 0.75 if high else 0.25
                for valid, z, p_v in ((True, true_z, pi_true), (False, wrong_z, 1.0 - pi_true)):
                    w = 0.5 * p_v
                    tot_w += w
                    y1 = supplied_y1(x, z)
                    same_01 = (y0 == y1)
                    o0, o1 = is_coherent(e, y0), is_coherent(e, y1)
                    m0, m1 = is_mix(e, y0), is_mix(e, y1)
                    # Add a deliberate impossible mix candidate when bundle class!
                    mix_cand = (x + "en", x + "as", x + "em")
                    feat = {
                        "d": sum(1 for a, b in zip(y0, y1) if a != b),
                        "high": int(high),
                        "zrank": str(possible.index(z)) if z in possible and possible.index(z) < 2 else ("2+" if z in possible else "absent"),
                        "menu_big": 1,
                        "route_sign": 1 if y1 != y0 else 0,
                        "pmargin_hi": int(z in possible),
                    }
                    menu = sorted({x, z, *possible})
                    atoms, supp = cm.build_atoms(x, s, menu)
                    reps = [(z, pi_badge, "orig")]
                    weights, _ = cm.posterior(atoms, supp, menu, reps)
                    cands = [y0] if same_01 else [y0, y1]
                    masks = cm.candidate_masks(x, s, ts, atoms, cands)

                    p_1b = arm1b.predict_probs(feat)
                    p_2b = arm2b.predict_probs(feat)
                    p_2bf = arm2bf.predict_probs(feat)

                    for app in ("A", "B", "C", "C_prime", "forced_B"):
                        acts = {
                            "ignore": "ignore",
                            "trust": "ignore" if same_01 else "trust",
                            "badge": ("ignore" if same_01 else ("kb1" if high else "kb0")) if app in ("A", "C_prime") else ("trust" if (high and not same_01) else "ignore"),
                            "train_table": ct.bayes_action_from_rbnc(app, p_1b, same_01)[0],
                            "conseq_1d": arm2a.decide_1d(feat, app),
                            "conseq_3d": ct.bayes_action_from_rbnc(app, p_2b, same_01)[0],
                            "conseq_3d_factored": ct.bayes_action_from_rbnc(app, p_2bf, same_01)[0],
                        }
                        if app in ("A", "B", "C", "C_prime"):
                            acts["abstain"] = "abstain"
                        # Arm 3a (marginal) & Arm 3b (coherent)
                        r3a, _ = cm.terminal_risks(app, weights, masks, cands, mode="marginal")
                        r3b, _ = cm.terminal_risks(app, weights, masks, cands, mode="coherent")
                        acts["joint_marginal"] = ct.choose_min_action(app, r3a)[0]
                        acts["joint_coherent"] = ct.choose_min_action(app, r3b)[0]
                        # Arm 4 (robust)
                        r4 = jr.robust_decisions(cm, app, atoms, supp, menu, reps, masks, cands, pi0=pi_badge)
                        acts.update(r4)

                        for aname, act in acts.items():
                            totals[app][aname] += w * ct.realized_loss(app, act, o0, o1, m0=m0, m1=m1, same_output=same_01)

                        # Application A: active 1-question EVSI vs fixed_question (with silence sensitivity!)
                        if app == "A":
                            reply = e["cells"][q][0]
                            # Fixed question commits based on slot 5 reply
                            y_q = supplied_y1(x, x + reply[len(x):-1])
                            yq_ok = is_coherent(e, y_q)
                            yq_loss_0 = 0.2 + ct.realized_commit_loss("A", yq_ok, False, o0, y_q == y0)
                            yq_loss_sil20 = 0.2 + 0.8 * ct.realized_commit_loss("A", yq_ok, False, o0, y_q == y0) + 0.2 * ct.realized_loss("A", "ignore", o0, o1, same_output=same_01)
                            totals["A"]["fixed_question_sil0"] += w * yq_loss_0
                            totals["A"]["fixed_question_sil20"] += w * yq_loss_sil20

                            # Arm 3b active EVSI (silence=0)
                            best_term_a, best_term_l = ct.choose_min_action("A", r3b)
                            ask_l, reply_map = cm.eval_ask_evsi("A", x, s, q, weights, atoms, masks, cands, mode="coherent", silence_prob=0.0, ask_cost=0.2)
                            if ask_l < best_term_l - 1e-12:
                                post_act = reply_map.get(reply, best_term_a)
                                real_l = 0.2 + ct.realized_loss("A", post_act, o0, o1, same_output=same_01)
                            else:
                                real_l = ct.realized_loss("A", best_term_a, o0, o1, same_output=same_01)
                            totals["A"]["joint_coherent_evsi"] += w * real_l

        sweep_results[rname] = {
            app: {k: round(v / tot_w, 4) for k, v in sorted(d.items())}
            for app, d in totals.items()
        }

    # Explicit bundle mix discrimination check: Arm 3b detects impossible mix (m_y > 0) while Arm 3a gives m_y == 0!
    bundle_entry = next(e for e in dev_entries if e["cls"] == "bundle")
    bx = bundle_entry["x"]
    mix_triple = (bx + "en", bx + "as", bx + "em")
    coh_triple = (bx + "en", bx + "es", bx + "em")
    bmenu = sorted({bx, bx + "e", bx + "a", bx + "u", bx + "i"})
    batoms, bsupp = cm.build_atoms(bx, s, bmenu)
    bw, _ = cm.posterior(batoms, bsupp, bmenu, [(bx + "e", 0.75, "orig")])
    bmasks = cm.candidate_masks(bx, s, ts, batoms, [coh_triple, mix_triple])
    mom_3a = cm.moments_from_weights(bw, bmasks, [coh_triple, mix_triple], mode="marginal")
    mom_3b = cm.moments_from_weights(bw, bmasks, [coh_triple, mix_triple], mode="coherent")
    require(mom_3a[1][2] == 0.0 and mom_3b[1][2] > 0.0, "Arm 3b must detect nonzero mix mass while Arm 3a misses it")

    # Singleton ambiguity identity check: Arm 4a/4b/4c == Arm 3b when |Theta| == 1
    r3b_sing, _ = cm.terminal_risks("B", bw, bmasks, [coh_triple, mix_triple], mode="coherent")
    a3b_sing, _ = ct.choose_min_action("B", r3b_sing)
    r4_sing = jr.robust_decisions(
        cm, "B", batoms, bsupp, bmenu, [(bx + "e", 0.75, "orig")],
        bmasks, [coh_triple, mix_triple], pi0=0.75, grid=[(0.75, 0.5, 0.25)],
    )
    require(all(v == a3b_sing for v in r4_sing.values()), f"singleton robust mismatch: {r4_sing} vs {a3b_sing}")

    return dict(
        counterexamples=verify_counterexamples(),
        mix_detection=dict(
            marginal_mix_prob=round(mom_3a[1][2], 6),
            coherent_mix_prob=round(mom_3b[1][2], 6),
            coherent_mix_p_ok=round(mom_3b[1][0], 6),
            marginal_false_p_ok=round(mom_3a[1][0], 6),
        ),
        singleton_robust_matches_3b=True,
        regimes=sweep_results,
    )


def render(data, out):
    print("## Wave 2 Arena I · Controlled invented families & counterexamples\n", file=out)
    print("### 1. Counterexample exchange verification\n", file=out)
    for k, v in data["counterexamples"].items():
        print(f"- **{k}:** `{json.dumps(v, sort_keys=True)}`", file=out)
    print(f"\n- **Bundle mix detection (3a vs 3b):** `{json.dumps(data['mix_detection'], sort_keys=True)}`", file=out)
    print(f"- **Singleton ambiguity identity (`Arm 4 == Arm 3b`):** `{data['singleton_robust_matches_3b']}`\n", file=out)

    print("### 2. Controlled regime sweep (mean caller loss)\n", file=out)
    for rname, apps in data["regimes"].items():
        print(f"#### Regime: `{rname}`\n", file=out)
        for app in ("B", "C", "A", "C_prime", "forced_B"):
            row = apps[app]
            items = ", ".join(f"{k}={v:.4f}" for k, v in sorted(row.items(), key=lambda kv: kv[1]))
            print(f"- **{app}:** {items}", file=out)
        print("", file=out)


if __name__ == "__main__":
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise SystemExit("GitHub-hosted runner required")
    data = run_invented_sweep()
    Path("synthetic.json").write_text(json.dumps(dict(sha=os.environ.get("GITHUB_SHA", "unknown"), results=data), indent=2))
    with Path("synthetic.md").open("w") as out:
        render(data, out)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as out:
            print(Path("synthetic.md").read_text(), file=out)
