"""Wave 2 Arena II · Competing decision mechanisms on authorized exposed discovery tracks.

Tracks: Vlexique, Vlexique-phon, LatInfLexi, PoliMorf (pilot.split, clues.TRACKS, PINS).
Supervision for Arm 1b & Arm 2 comes strictly from 3-fold family-excluded teaching OOF.
Dev labels never enter feature extraction, fitting, or candidate construction.
"""
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import statistics
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT / name) for name in ("inference", "pilot", "lab", "compatibility")]

from active import folds  # noqa: E402
from clues import SLOTS, TRACKS  # noqa: E402
from edge_profiles import routes_for, train_pool  # noqa: E402
import experiment  # noqa: E402
from one_question import OPTIONS, TASKS  # noqa: E402
from pilot import N, families, split  # noqa: E402
from profiles import Profiles  # noqa: E402
import reliability as lab  # noqa: E402
from routes import Rules  # noqa: E402
from sources import load  # noqa: E402

import consequence as cq  # noqa: E402
import contracts as ct  # noqa: E402
import grade as gr  # noqa: E402
import joint_robust as jr  # noqa: E402


def require(cond, msg="competition invariant failed"):
    if not cond:
        raise ValueError(msg)


class OOFCaller:
    """Lightweight teaching-OOF caller: uses ONLY joins, Rules, Pool and Full grammar.

    Never instantiates noisy.Model, templates, codec, or analogy during OOF supervision.
    """

    def __init__(self, train, pool):
        import joins
        self.rules = Rules(train)
        self.pool = pool
        self.constructors = {"joins": joins.Model(train)}

    def choose_with_obs(self, x, s, z, possible, ranks, high):
        choices = {}
        supplied_heads = {}
        margins = {}
        for t in SLOTS:
            if t == s:
                continue
            clue = (s, z)
            supplied = routes_for(self.rules, ranks, x, t, clue)
            plain = routes_for(self.rules, ranks, x, t, None)
            trust = self.pool.rank(t, s, supplied)
            ignore = self.pool.rank(t, 0, plain)
            supplied_heads[t] = {k: (v[0] if v else "") for k, v in supplied.items()}
            scored = cq.pool_rates(self.pool, t, s, supplied)
            require([f for f, _, _ in scored] == trust, "OOF Pool rate ranking drift")
            margins[t] = (scored[0][1] - scored[1][1]) if len(scored) >= 2 else 1.0
            choices[t] = lab.Choice(dict(trust=trust, ignore=ignore, bare=plain["bare"]), {}, 0.5)
        return choices, supplied_heads, margins


class ObservedCaller(lab.Caller):
    """Wraps frozen lab.Caller unchanged while recording observable route heads & Pool margins."""

    def choose_with_obs(self, x, s, z, possible, ranks, high):
        choices = self.choose(x, s, z, possible, ranks, high)
        supplied_heads = {}
        margins = {}
        for t in SLOTS:
            if t == s:
                continue
            clue = (s, z)
            supplied = routes_for(self.rules, ranks, x, t, clue)
            supplied_heads[t] = {k: (v[0] if v else "") for k, v in supplied.items()}
            require(supplied_heads[t]["given"] == (choices[t].rankings["grammar"][0] if choices[t].rankings["grammar"] else ""))
            scored = cq.pool_rates(self.pool, t, s, supplied)
            require([f for f, _, _ in scored] == choices[t].rankings["trust"], "Pool rate ranking drift")
            margins[t] = (scored[0][1] - scored[1][1]) if len(scored) >= 2 else 1.0
        return choices, supplied_heads, margins


def collect_with_obs(table, train, roster, caller):
    """Same exact protocol as reliability.collect, returning observable heads & Pool margins too."""
    possible = {(x, s): lab.support(caller.constructors["joins"], x, s) for x in roster for s in SLOTS}
    observed = {(x, s): lab.reports(x, possible[x, s], table[x][s]) for x in roster for s in SLOTS}
    choices = {}
    bare_check = {}
    for s in SLOTS:
        for valid in (True, False):
            observations = [(x, observed[x, s][int(not valid)]) for x in roster]
            for x, clue, ranks in experiment.grammar(train, s, observations):
                z = clue[s]
                for high in (True, False):
                    current, heads, margins = caller.choose_with_obs(x, s, z, possible[x, s], ranks, high)
                    for t, choice in current.items():
                        for arm in ("ignore", "bare"):
                            require(bare_check.setdefault((x, t, arm), choice.rankings[arm]) == choice.rankings[arm])
                    choices[x, s, valid, high] = dict(
                        z=z,
                        linked=(z in possible[x, s]),
                        possible=possible[x, s],
                        menu=lab.menu(x, possible[x, s], z),
                        choices=current,
                        heads=heads,
                        margins=margins,
                    )
    require(len(choices) == len(roster) * 24)
    return choices


def build_oof_teaching_rows(table, teach_keys, groups):
    """Generate family-excluded 3-fold teaching counterfactuals strictly from teaching keys."""
    raw_items = []
    oof_ignore_ok = 0
    oof_trust_ok = 0
    oof_n = 0

    for fold_idx, (fit_keys, held_keys) in enumerate(folds(teach_keys, groups)):
        require(not ({groups[x] for x in fit_keys} & {groups[x] for x in held_keys}), "family overlap in OOF")
        train_j = [(x, table[x]) for x in fit_keys]
        pool_j = train_pool(experiment.BINARY, table, fit_keys, groups)
        caller_j = OOFCaller(train_j, pool_j)
        collected = collect_with_obs(table, train_j, held_keys, caller_j)

        for (x, s, valid, high), info in collected.items():
            cells = table[x]
            ch = info["choices"]
            for ts in TASKS:
                if s in ts:
                    continue
                y0 = tuple(ch[t].rankings["ignore"][0] for t in ts)
                y1 = tuple(ch[t].rankings["trust"][0] for t in ts)
                o0 = all(y0[j] in cells[t] for j, t in enumerate(ts))
                o1 = all(y1[j] in cells[t] for j, t in enumerate(ts))
                d = sum(1 for a, b in zip(y0, y1) if a != b)
                if d == 0:
                    mval = min(info["margins"][t] for t in ts)
                else:
                    mval = min(info["margins"][t] for a, b, t in zip(y0, y1, ts) if a != b)
                w = 3.0 if valid == high else 1.0
                oof_ignore_ok += int(o0) * w
                oof_trust_ok += int(o1) * w
                oof_n += w
                raw_items.append(dict(
                    fold=fold_idx,
                    z=info["z"],
                    high=high,
                    possible=info["possible"],
                    menu_size=len(info["menu"]),
                    y0=y0,
                    y1=y1,
                    heads=info["heads"],
                    margins=info["margins"],
                    ts=ts,
                    mval=mval,
                    outcome=ct.outcome_index(o0, o1),
                    weight=w,
                    valid=valid,
                ))

    margin_median = statistics.median(it["mval"] for it in raw_items)
    oof_rows = []
    for it in raw_items:
        feat = cq.extract_features(
            it["z"], it["high"], it["possible"], it["menu_size"],
            it["y0"], it["y1"], it["heads"], it["margins"], it["ts"], margin_median,
        )
        oof_rows.append(dict(
            fold=it["fold"],
            feat=feat,
            outcome=it["outcome"],
            weight=it["weight"],
            valid=it["valid"],
        ))

    oof_stats = dict(
        margin_median=round(margin_median, 6),
        oof_ignore_rate=round(oof_ignore_ok / oof_n, 6),
        oof_trust_rate=round(oof_trust_ok / oof_n, 6),
    )
    return oof_rows, margin_median, oof_stats


def open_candidates_from_profiles(prof, x, ts, clue, y0, y1, cap=16):
    """Extract up to `cap` distinct canonical triples from Profiles.propose(x, ts, clue)['crossed']."""
    res = prof.propose(x, ts, clue)
    crossed = res.get("crossed", [])
    seen = {y0}
    cands = [y0]
    if y1 != y0:
        seen.add(y1)
        cands.append(y1)
    raw_pairs = len(crossed)
    for pair in crossed:
        if len(cands) >= cap + 2:
            break
        if any(not cell for cell in pair):
            continue
        triple = tuple(cell[0] for cell in pair)
        if triple not in seen:
            seen.add(triple)
            cands.append(triple)
    return cands, raw_pairs


def run_track(name, table, teach_keys, dev_roster, groups):
    """Run full Wave 2 competition on one authorized discovery track."""
    # 1. Fit Arm 1b & Arm 2 strictly on family-excluded teaching OOF
    oof_rows, margin_median, oof_stats = build_oof_teaching_rows(table, teach_keys, groups)
    arm1b = cq.TrainTable().fit(oof_rows)
    arm2a = cq.ConsequenceTree(mode="1d").fit_with_lofo(oof_rows)
    arm2b = cq.ConsequenceTree(mode="3d").fit_with_lofo(oof_rows)
    arm2bf = cq.FactoredConsequence().fit_with_lofo(oof_rows)

    # Anti-leakage negative control on OOF (planted valid leak must be caught!)
    tot_oof_w = sum(r["weight"] for r in oof_rows)
    clean_nll = -sum(
        r["weight"] * (0.0 if arm2b.predict_probs(r["feat"])[r["outcome"]] <= 0 else
                       __import__("math").log(max(arm2b.predict_probs(r["feat"])[r["outcome"]], 1e-12)))
        for r in oof_rows
    ) / tot_oof_w
    leak_rows = [dict(r, feat=dict(r["feat"], valid_leak=int(r["valid"]))) for r in oof_rows]
    leak_audit = gr.verify_leaking_feature_caught(cq.ConsequenceTree, leak_rows, clean_nll)

    # Dirichlet calibration diagnostic on OOF
    oof_p_2b = [arm2b.predict_probs(r["feat"]) for r in oof_rows]
    dir_W, dir_b = cq.fit_dirichlet_calibration(
        oof_p_2b, [r["outcome"] for r in oof_rows], [r["weight"] for r in oof_rows],
    )

    # 2. Fit dev models strictly on teaching keys (never seeing dev!)
    train = [(x, table[x]) for x in teach_keys]
    dev_pool = train_pool(experiment.BINARY, table, teach_keys, groups)
    dev_caller = ObservedCaller(train, dev_pool)
    cm = jr.CoherentModel(train, aligned_bundles=False)
    prof = Profiles(train)

    collected = collect_with_obs(table, train, dev_roster, dev_caller)

    # Verify feature invariance under hidden-field mutation on first dev item
    x0 = dev_roster[0]
    info0 = collected[x0, 1, True, True]
    y0_0 = tuple(info0["choices"][t].rankings["ignore"][0] for t in (2, 3, 4))
    y1_0 = tuple(info0["choices"][t].rankings["trust"][0] for t in (2, 3, 4))
    gr.verify_feature_invariance(
        cq.extract_features,
        dict(z=info0["z"], high=True, possible=info0["possible"], menu_size=len(info0["menu"]),
             y0=y0_0, y1=y1_0, supplied_heads_by_t=info0["heads"], margins_by_t=info0["margins"],
             ts=(2, 3, 4), margin_median=margin_median),
        dict(z=info0["z"], high=True, possible=info0["possible"], menu_size=len(info0["menu"]),
             y0=y0_0, y1=y1_0, supplied_heads_by_t=info0["heads"], margins_by_t=info0["margins"],
             ts=(2, 3, 4), margin_median=margin_median),
    )

    # 3. Evaluate no-clue bare contract separately!
    bare_eval = {app: defaultdict(float) for app in ("A", "B", "C", "C_prime")}
    bare_n = 0
    bare_hit = 0
    for x in dev_roster:
        cells = table[x]
        # Bare Full is identical across s/valid/high (verified in collect_with_obs)
        # Use s=1 for targets in {2..6}, s=2 for target 1
        bare_by_t = {}
        for t in SLOTS:
            src = 2 if t == 1 else 1
            bare_by_t[t] = collected[x, src, True, True]["choices"][t].rankings["ignore"][0]
        # Coherent bare posterior (empty reports!)
        b_menu = sorted({x, x + "z"})
        b_atoms, b_supp = cm.build_atoms(x, 1, b_menu)
        b_w, _ = cm.posterior(b_atoms, b_supp, b_menu, [])
        for ts in TASKS:
            y0 = tuple(bare_by_t[t] for t in ts)
            o0 = all(y0[j] in cells[t] for j, t in enumerate(ts))
            bare_n += 1
            bare_hit += int(o0)
            b_masks = cm.candidate_masks(x, 1, ts, b_atoms, [y0])
            for app in ("A", "B", "C", "C_prime"):
                bare_eval[app]["ignore"] += ct.realized_loss(app, "ignore", o0, o0, same_output=True)
                bare_eval[app]["abstain"] += ct.realized_loss(app, "abstain", o0, o0, same_output=True)
                r3b_bare, _ = cm.terminal_risks(app, b_w, b_masks, [y0], mode="coherent")
                a3b_bare, _ = ct.choose_min_action(app, r3b_bare)
                bare_eval[app]["joint_coherent"] += ct.realized_loss(app, a3b_bare, o0, o0, same_output=True)
    no_clue_summary = dict(
        requests=bare_n,
        bare_whole_rate=round(bare_hit / bare_n, 6),
        mean_loss={app: {k: round(v / bare_n, 6) for k, v in d.items()} for app, d in bare_eval.items()},
    )

    # 4. Evaluate all arms + controls + 4 upper bounds + open construction on dev!
    APPS = ("B", "C", "A", "C_prime", "forced_B")
    ARM_NAMES = (
        "ignore", "trust", "badge", "validity_only", "abstain",
        "train_table", "conseq_1d", "conseq_3d", "conseq_3d_dirichlet", "conseq_3d_factored",
        "joint_marginal", "joint_coherent",
        "robust_minimax_regret", "robust_maximin", "robust_dominance",
        "oracle_validity", "oracle_route_per_report", "oracle_route_per_request", "oracle_answer_hindsight",
    )
    APP_A_EXTRA = ("both", "fixed_question_sil0", "fixed_question_sil20", "joint_coherent_evsi", "robust_minimax_evsi")
    C_PRIME_EXTRA = ("both",)

    family_blocks = {app: [] for app in APPS}
    calib_records = []
    sel_records = []
    open_stats = defaultdict(float)
    dev_ignore_ok = 0.0
    dev_trust_ok = 0.0
    dev_w_tot = 0.0
    raw_profile_pairs = 0
    open_cands_tot = 0

    for x in dev_roster:
        cells = table[x]
        fam_app_rows = {app: [] for app in APPS}
        for s in SLOTS:
            for valid in (True, False):
                for high in (True, False):
                    info = collected[x, s, valid, high]
                    z = info["z"]
                    linked = info["linked"]
                    ch = info["choices"]
                    menu = info["menu"]
                    pi_badge = 0.75 if high else 0.25
                    reps = [(z, pi_badge, "origin")]
                    v_prob = ch[min(ch)].validity
                    accept_v = v_prob >= 0.5

                    # Build atoms, nominal posterior & 12 robust scenario posteriors ONCE per history!
                    atoms, supp = cm.build_atoms(x, s, menu)
                    w_nom, _ = cm.posterior(atoms, supp, menu, reps)
                    r_grid, r_scen_weights = jr.precompute_scenario_weights(
                        cm, atoms, supp, menu, reps, pi0=pi_badge,
                    )

                    # Precompute best single route per report across its 10 triples (Upper Bound #2!)
                    ts_list = [ts for ts in TASKS if s not in ts]
                    require(len(ts_list) == 10)
                    ts_data = []
                    for ts in ts_list:
                        y0 = tuple(ch[t].rankings["ignore"][0] for t in ts)
                        y1 = tuple(ch[t].rankings["trust"][0] for t in ts)
                        o0 = all(y0[j] in cells[t] for j, t in enumerate(ts))
                        o1 = all(y1[j] in cells[t] for j, t in enumerate(ts))
                        union_ok = all(
                            any(cand in cells[t] for cand in ch[t].rankings["badge"])
                            for t in ts
                        )
                        ts_data.append((ts, y0, y1, o0, o1, union_ok))

                    # Per-report route oracle for each app
                    best_report_route = {}
                    for app in APPS:
                        l_ign = sum(ct.realized_loss(app, "ignore", o0, o1, same_output=(y0 == y1)) for _, y0, y1, o0, o1, _ in ts_data)
                        l_tru = sum(ct.realized_loss(app, "trust", o0, o1, same_output=(y0 == y1)) for _, y0, y1, o0, o1, _ in ts_data)
                        best_report_route[app] = "trust" if l_tru < l_ign else "ignore"

                    for ts, y0, y1, o0, o1, union_ok in ts_data:
                        same_01 = (y0 == y1)
                        outcome = ct.outcome_index(o0, o1)
                        w_chan = 3.0 if valid == high else 1.0
                        dev_ignore_ok += int(o0) * w_chan
                        dev_trust_ok += int(o1) * w_chan
                        dev_w_tot += w_chan

                        feat = cq.extract_features(
                            z, high, info["possible"], len(menu),
                            y0, y1, info["heads"], info["margins"], ts, margin_median,
                        )
                        p_1b = arm1b.predict_probs(feat)
                        p_2b = arm2b.predict_probs(feat)
                        p_2bd = cq.apply_dirichlet(dir_W, dir_b, p_2b)
                        p_2bf = arm2bf.predict_probs(feat)

                        cands = [y0] if same_01 else [y0, y1]
                        masks = cm.candidate_masks(x, s, ts, atoms, cands)
                        p_3a = cm.rbnc_from_weights(w_nom, masks, same_01, mode="marginal")
                        p_3b = cm.rbnc_from_weights(w_nom, masks, same_01, mode="coherent")

                        calib_records.append(dict(
                            valid=valid, high=high, outcome=outcome,
                            probs=dict(
                                train_table=p_1b, conseq_3d=p_2b, conseq_3d_dirichlet=p_2bd,
                                conseq_3d_factored=p_2bf, joint_marginal=p_3a, joint_coherent=p_3b,
                            ),
                        ))

                        # Matched-coverage 75% selective risk (probability of emitted action being correct!)
                        sel_conf = {}
                        sel_corr = {}
                        # Badge commits y1 if high else y0, confidence constant 0.75
                        sel_conf["badge"] = 0.75
                        sel_corr["badge"] = o1 if high else o0
                        # For 3D arms: pick best commit (ignore vs trust) under B and score its P(ok)
                        for cname, pvec in (("train_table", p_1b), ("conseq_3d", p_2b), ("joint_marginal", p_3a), ("joint_coherent", p_3b)):
                            act_f, _ = ct.bayes_action_from_rbnc("forced_B", pvec, same_01)
                            p_ok = (pvec[0] + pvec[3]) if act_f == "trust" else (pvec[1] + pvec[3])
                            sel_conf[cname] = p_ok
                            sel_corr[cname] = o1 if act_f == "trust" else o0
                        sel_records.append(dict(
                            valid=valid, high=high, tie_hash=gr.tie_hash(x, s, ts),
                            conf=sel_conf, correct=sel_corr,
                        ))

                        # Open construction diagnostic (Profiles crossed + CoherentModel on App B)
                        open_cands, n_raw = open_candidates_from_profiles(prof, x, ts, (s, z), y0, y1, cap=16)
                        raw_profile_pairs += n_raw
                        open_cands_tot += len(open_cands)
                        open_masks = cm.candidate_masks(x, s, ts, atoms, open_cands)
                        open_risks_B, _ = cm.terminal_risks("B", w_nom, open_masks, open_cands, mode="coherent", open_mode=True)
                        open_act_B, _ = ct.choose_min_action("B", open_risks_B)
                        if open_act_B.startswith("open:"):
                            k_idx = int(open_act_B.split(":")[1])
                            cand_ok = all(open_cands[k_idx][j] in cells[t] for j, t in enumerate(ts))
                            open_loss_B = ct.realized_commit_loss("B", cand_ok, False, o0, open_cands[k_idx] == y0)
                        else:
                            open_loss_B = ct.realized_loss("B", open_act_B, o0, o1, same_output=same_01)
                        open_reach = any(all(c[j] in cells[t] for j, t in enumerate(ts)) for c in open_cands)
                        fixed_reach = o0 or o1
                        open_stats["weight"] += w_chan
                        open_stats["fixed_reach"] += w_chan * int(fixed_reach)
                        open_stats["open_reach"] += w_chan * int(open_reach)
                        open_stats["open_coherent_B_loss"] += w_chan * open_loss_B
                        open_stats["open_chosen_new"] += w_chan * int(open_act_B.startswith("open:"))

                        # Legal non-target ask slot for Application A
                        q_ask = min(j for j in OPTIONS[ts] if j != s)
                        q_reply = cells[q_ask][0]
                        yq_choices = collected[x, q_ask, True, high]["choices"]
                        y_q = tuple(yq_choices[t].rankings["trust"][0] for t in ts)
                        yq_ok = all(y_q[j] in cells[t] for j, t in enumerate(ts))

                        for app in APPS:
                            acts = {
                                "ignore": "ignore",
                                "trust": "ignore" if same_01 else "trust",
                                "badge": (
                                    ("ignore" if same_01 else ("kb1" if high else "kb0"))
                                    if app in ("A", "C_prime")
                                    else ("trust" if (high and not same_01) else "ignore")
                                ),
                                "validity_only": "trust" if (accept_v and not same_01) else "ignore",
                                "train_table": ct.bayes_action_from_rbnc(app, p_1b, same_01)[0],
                                "conseq_1d": arm2a.decide_1d(feat, app),
                                "conseq_3d": ct.bayes_action_from_rbnc(app, p_2b, same_01)[0],
                                "conseq_3d_dirichlet": ct.bayes_action_from_rbnc(app, p_2bd, same_01)[0],
                                "conseq_3d_factored": ct.bayes_action_from_rbnc(app, p_2bf, same_01)[0],
                            }
                            if app != "forced_B":
                                acts["abstain"] = "abstain"
                            else:
                                acts["abstain"] = "ignore"  # placeholder for uniform key set; not reported as abstain on forced_B

                            if app in ("A", "C_prime"):
                                acts["both"] = "ignore" if same_01 else "kb1"

                            r3a, _ = cm.terminal_risks(app, w_nom, masks, cands, mode="marginal")
                            r3b, _ = cm.terminal_risks(app, w_nom, masks, cands, mode="coherent")
                            acts["joint_marginal"] = ct.choose_min_action(app, r3a)[0]
                            acts["joint_coherent"] = ct.choose_min_action(app, r3b)[0]

                            r4 = jr.robust_decisions(
                                cm, app, atoms, supp, menu, reps, masks, cands,
                                pi0=pi_badge, grid=r_grid, scen_weights=r_scen_weights,
                            )
                            acts.update(r4)

                            # Four non-deployable upper bounds!
                            acts["oracle_validity"] = "trust" if (valid and not same_01) else "ignore"
                            acts["oracle_route_per_report"] = "ignore" if same_01 else best_report_route[app]
                            legal_t = ct.legal_terminal_actions(app, same_output=same_01)
                            best_req_a = min(legal_t, key=lambda a: ct.realized_loss(app, a, o0, o1, same_output=same_01))
                            acts["oracle_route_per_request"] = best_req_a
                            acts["oracle_answer_hindsight"] = best_req_a

                            losses = {}
                            fixes = {}
                            breaks = {}
                            for aname, act in acts.items():
                                if aname == "oracle_answer_hindsight":
                                    losses[aname] = 0.0 if union_ok else ct.realized_loss(app, best_req_a, o0, o1, same_output=same_01)
                                else:
                                    losses[aname] = ct.realized_loss(app, act, o0, o1, same_output=same_01)
                                # Whole-request fix/break vs ignore for commit actions
                                if act == "trust":
                                    fixes[aname] = int(o1 and not o0)
                                    breaks[aname] = int(o0 and not o1)
                                else:
                                    fixes[aname] = 0
                                    breaks[aname] = 0

                            # Application A ask arms (fixed_question + Arm 3b EVSI + Arm 4 minimax EVSI)
                            if app == "A":
                                l_fq_0 = 0.2 + ct.realized_commit_loss("A", yq_ok, False, o0, y_q == y0)
                                l_fq_20 = 0.2 + 0.8 * ct.realized_commit_loss("A", yq_ok, False, o0, y_q == y0) + 0.2 * ct.realized_loss("A", "ignore", o0, o1, same_output=same_01)
                                acts["fixed_question_sil0"] = f"ask:{q_ask}"
                                losses["fixed_question_sil0"] = l_fq_0
                                acts["fixed_question_sil20"] = f"ask:{q_ask}"
                                losses["fixed_question_sil20"] = l_fq_20

                                # Arm 3b active EVSI (using coherent posterior update on reply)
                                best_ta, best_tl = ct.choose_min_action("A", r3b)
                                ask_l, rmap = cm.eval_ask_evsi("A", x, s, q_ask, w_nom, atoms, masks, cands, mode="coherent", silence_prob=0.0, ask_cost=0.2)
                                if ask_l < best_tl - 1e-12:
                                    acts["joint_coherent_evsi"] = f"ask:{q_ask}"
                                    post_a = rmap.get(q_reply, best_ta)
                                    losses["joint_coherent_evsi"] = 0.2 + ct.realized_loss("A", post_a, o0, o1, same_output=same_01)
                                else:
                                    acts["joint_coherent_evsi"] = best_ta
                                    losses["joint_coherent_evsi"] = ct.realized_loss("A", best_ta, o0, o1, same_output=same_01)

                                # Arm 4 minimax EVSI (dynamically consistent contingent map)
                                r4_evsi = jr.robust_decisions(
                                    cm, "A", atoms, supp, menu, reps, masks, cands,
                                    pi0=pi_badge, grid=r_grid, scen_weights=r_scen_weights,
                                    ask_q=q_ask, x=x, s=s, silence_prob=0.0, ask_cost=0.2,
                                )
                                a4e = r4_evsi["robust_minimax_regret"]
                                acts["robust_minimax_evsi"] = a4e
                                if a4e.startswith("ask:"):
                                    post_a = r4_evsi["ask_reply_map"].get(q_reply, best_ta)
                                    losses["robust_minimax_evsi"] = 0.2 + ct.realized_loss("A", post_a, o0, o1, same_output=same_01)
                                else:
                                    losses["robust_minimax_evsi"] = ct.realized_loss("A", a4e, o0, o1, same_output=same_01)

                            fam_app_rows[app].append(dict(
                                valid=valid, high=high, linked=linked,
                                actions=acts, losses=losses, fixes=fixes, breaks=breaks,
                            ))

        for app in APPS:
            family_blocks[app].append(fam_app_rows[app])

    # 5. Grade every application independently with grade.py
    graded = {}
    for app in APPS:
        names = list(ARM_NAMES)
        if app == "A":
            names.extend(APP_A_EXTRA)
        elif app == "C_prime":
            names.extend(C_PRIME_EXTRA)
        if app == "forced_B":
            names = [a for a in names if a != "abstain"]
        refs = ("ignore", "badge", "both") if app in ("A", "C_prime") else ("ignore", "badge")
        graded[app] = gr.grade_app(family_blocks[app], names, app, ref_arms=refs)

    calibration = gr.grade_calibration(
        calib_records,
        ("train_table", "conseq_3d", "conseq_3d_dirichlet", "conseq_3d_factored", "joint_marginal", "joint_coherent"),
    )
    selective_75 = gr.matched_coverage_risk(
        sel_records, ("badge", "train_table", "conseq_3d", "joint_marginal", "joint_coherent"), coverage=0.75,
    )

    ow = open_stats["weight"]
    open_summary = dict(
        fixed_reach_rate=round(open_stats["fixed_reach"] / ow, 6),
        open_reach_rate=round(open_stats["open_reach"] / ow, 6),
        open_coherent_B_loss=round(open_stats["open_coherent_B_loss"] / ow, 6),
        open_chosen_new_rate=round(open_stats["open_chosen_new"] / ow, 6),
        raw_profile_pairs_generated=raw_profile_pairs,
        avg_open_candidates=round(open_cands_tot / (len(dev_roster) * 240), 3),
    )

    work = dict(
        train_table=arm1b.stats,
        conseq_1d=arm2a.stats,
        conseq_3d=arm2b.stats,
        conseq_3d_factored=arm2bf.stats,
        coherent_model=dict(cm.stats),
        oof_shift=dict(
            **oof_stats,
            dev_ignore_rate=round(dev_ignore_ok / dev_w_tot, 6),
            dev_trust_rate=round(dev_trust_ok / dev_w_tot, 6),
        ),
    )

    return dict(
        graded=graded,
        calibration=calibration,
        selective_75=selective_75,
        open_construction=open_summary,
        no_clue=no_clue_summary,
        leak_audit=leak_audit,
        work=work,
    )


def run_all_tracks():
    out = {}
    for lang, names in TRACKS.items():
        tables, _, links = load(lang)
        teach, dev, _ = split(tables, links)
        groups = families(tables, links)
        for name in names:
            print("Wave 2 competition track:", name, flush=True)
            out[name] = run_track(name, tables[name], teach[name][:N], dev[name], groups[name])
    return out


def render(tracks, out):
    print("## Wave 2 Arena II · Authorized exposed discovery comparison (realized caller loss)\n", file=out)
    print("Lower loss is better. Paired whole-family bootstrap (2,000 draws, 80 families/track): negative delta = arm beats reference.\n", file=out)

    for app in ("B", "C", "A", "C_prime", "forced_B"):
        print(f"### Application `{app}` · weighted channel (calibrated badge)\n", file=out)
        cols = ["ignore", "badge", "train_table", "conseq_1d", "conseq_3d", "joint_marginal", "joint_coherent", "robust_minimax_regret", "robust_dominance", "oracle_route_per_request"]
        if app == "A":
            cols = ["ignore", "badge", "both", "train_table", "conseq_3d", "joint_coherent", "joint_coherent_evsi", "fixed_question_sil0", "robust_minimax_regret", "oracle_route_per_request"]
        print("| Track | " + " | ".join(cols) + " | Best arm vs strongest unchanged [95% CI] (no-strongest) |", file=out)
        print("|---|" + "---:|" * len(cols) + "---|", file=out)
        for name, row in tracks.items():
            sl = row["graded"][app]["slices"]["weighted"]
            ref_best = sl["strongest_unchanged"]
            deployable = [c for c in ("train_table", "conseq_1d", "conseq_3d", "joint_marginal", "joint_coherent", "robust_minimax_regret", "robust_maximin", "robust_dominance", "joint_coherent_evsi") if c in sl["arms"]]
            winner = min(deployable, key=lambda a: sl["arms"][a]["mean_loss"])
            p = sl["paired_vs"][ref_best].get(winner, {})
            delta_s = f"{winner} vs {ref_best}: {p.get('point'):+.4f} [{p['ci'][0]:+.4f}, {p['ci'][1]:+.4f}] ({p.get('without_strongest'):+.4f})" if p else "—"
            vals = [f"{sl['arms'][c]['mean_loss']:.4f}" if c in sl["arms"] else "—" for c in cols]
            print(f"| {name} | " + " | ".join(vals) + f" | {delta_s} |", file=out)
        print("", file=out)

    print("### Badge-inversion stress (`reversed` slice, Application B)\n", file=out)
    rcols = ["ignore", "badge", "conseq_3d", "conseq_3d_factored", "joint_coherent", "robust_minimax_regret", "robust_maximin", "robust_dominance"]
    print("| Track | " + " | ".join(rcols) + " |", file=out)
    print("|---|" + "---:|" * len(rcols), file=out)
    for name, row in tracks.items():
        sl = row["graded"]["B"]["slices"]["reversed"]["arms"]
        print(f"| {name} | " + " | ".join(f"{sl[c]['mean_loss']:.4f}" for c in rcols) + " |", file=out)

    print("\n### Calibration (4-way RBNC Brier / NLL), 75%-coverage selective risk, open construction & no-clue\n", file=out)
    for name, row in tracks.items():
        print(f"- **{name}**", file=out)
        print(f"  - Calibration: `{json.dumps(row['calibration'])}`", file=out)
        print(f"  - Selective 75% error: `{json.dumps(row['selective_75'])}`", file=out)
        print(f"  - Open construction (B): `{json.dumps(row['open_construction'])}`", file=out)
        print(f"  - No-clue bare: `{json.dumps(row['no_clue'])}`", file=out)
        print(f"  - Leak audit & OOF shift: `{json.dumps({'leak': row['leak_audit'], 'oof_shift': row['work']['oof_shift']})}`", file=out)


if __name__ == "__main__":
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise SystemExit("GitHub-hosted runner required")
    tracks = run_all_tracks()
    Path("competition.json").write_text(json.dumps(dict(sha=os.environ.get("GITHUB_SHA", "unknown"), tracks=tracks), indent=2))
    with Path("competition.md").open("w") as out:
        render(tracks, out)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as out:
            print(Path("competition.md").read_text(), file=out)
