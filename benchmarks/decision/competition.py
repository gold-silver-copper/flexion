"""Wave 2 Arena II · Competing decision mechanisms on authorized exposed discovery tracks.

Tracks: Vlexique, Vlexique-phon, LatInfLexi, PoliMorf (pilot.split, clues.TRACKS, PINS).
Supervision for Arm 1b & Arm 2 comes strictly from 3-fold family-excluded teaching OOF.
Dev labels never enter feature extraction, fitting, or candidate construction.
"""
from collections import defaultdict
import json
import math
import os
from pathlib import Path
import statistics
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
for _dir in ("inference", "pilot", "lab", "compatibility"):
    _p = str(ROOT / _dir)
    if _p not in sys.path:
        sys.path.append(_p)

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

# Re-pin decision directory at sys.path[0] AFTER frozen imports (which mutate sys.path)
# so `grade`, `contracts`, `consequence`, `joint_robust` NEVER shadow compatibility/grade.py!
if sys.path[0] != str(HERE):
    sys.path.insert(0, str(HERE))
import consequence as cq  # noqa: E402
import contracts as ct  # noqa: E402
import grade as gr  # noqa: E402
import joint_robust as jr  # noqa: E402

for _mod in (cq, ct, gr, jr):
    if Path(_mod.__file__).resolve().parent != HERE:
        raise ImportError(f"module path shadowing detected: {_mod.__file__}")

# Aggregate anchor check from frozen utility.py (badge & noisy triples). Never used to rank.
REPLAY_ANCHOR = {
    "Vlexique": (33123, 30002),
    "Vlexique-phon": (32040, 24597),
    "LatInfLexi": (32648, 29814),
    "PoliMorf": (32424, 20952),
}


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


def _singles_projections(train, held_obs):
    """Call frozen evidence_census --singles on an outer 3-fold teaching split (len=300).

    `held_obs`: list of (x, {slot: observed_spelling}) for slots 1..6.
    """
    from edge_profiles import align
    from sources import CELLS
    inputs = [(x, [[]] + [[(s, z_map[s])] for s in SLOTS]) for x, z_map in held_obs]
    rows = experiment.process(
        [experiment.BINARY, "--singles"],
        [CELLS, [cells for _, cells in train], inputs],
    )
    return {x: align(r) for (x, _), r in zip(held_obs, rows, strict=True)}


def build_oof_teaching_rows(table, teach_keys, groups):
    """Generate family-excluded 3-fold teaching counterfactuals strictly from teaching keys.

    Uses frozen evidence_census --singles on the 3 outer family-disjoint folds
    (fit + held == 300). Each fold's Pool is fitted strictly on the OTHER two folds' clean
    OOF projections so neither the grammar, Rules, joins, nor Pool ever sees held families.
    """
    import joins
    from routes import Pool

    fold_splits = list(folds(teach_keys, groups))
    fold_data = []
    for fold_idx, (fit_keys, held_keys) in enumerate(fold_splits):
        require(not ({groups[x] for x in fit_keys} & {groups[x] for x in held_keys}), "family overlap in OOF")
        train_j = [(x, table[x]) for x in fit_keys]
        rules_j = Rules(train_j)
        joins_j = joins.Model(train_j)
        possible = {(x, s): lab.support(joins_j, x, s) for x in held_keys for s in SLOTS}
        observed = {(x, s): lab.reports(x, possible[x, s], table[x][s]) for x in held_keys for s in SLOTS}
        true_obs = [(x, {s: observed[x, s][0] for s in SLOTS}) for x in held_keys]
        false_obs = [(x, {s: observed[x, s][1] for s in SLOTS}) for x in held_keys]
        ranks_true = _singles_projections(train_j, true_obs)
        ranks_false = _singles_projections(train_j, false_obs)
        fold_data.append(dict(
            fold=fold_idx, held_keys=held_keys, rules=rules_j,
            possible=possible, observed=observed,
            ranks_true=ranks_true, ranks_false=ranks_false,
        ))

    raw_items = []
    oof_ignore_ok = 0.0
    oof_trust_ok = 0.0
    oof_n = 0.0

    for fd in fold_data:
        fold_idx = fd["fold"]
        # Fit Pool strictly on the OTHER two folds' clean OOF projections (zero family leakage!)
        pool_j = Pool()
        for other in fold_data:
            if other["fold"] == fold_idx:
                continue
            r_other = other["rules"]
            for x in other["held_keys"]:
                cells = table[x]
                ranked = other["ranks_true"][x]
                for t in SLOTS:
                    for s in range(7):
                        if t != s:
                            clue = (s, cells[s][0]) if s else None
                            pool_j.observe(t, s, routes_for(r_other, ranked, x, t, clue), cells[t])

        rules_j = fd["rules"]
        for x in fd["held_keys"]:
            cells = table[x]
            for s in SLOTS:
                poss = fd["possible"][x, s]
                for valid in (True, False):
                    z = fd["observed"][x, s][int(not valid)]
                    ranks = fd["ranks_true"][x] if valid else fd["ranks_false"][x]
                    menu_size = len(lab.menu(x, poss, z))
                    heads = {}
                    margins = {}
                    y0_by_t = {}
                    y1_by_t = {}
                    for t in SLOTS:
                        if t == s:
                            continue
                        supplied = routes_for(rules_j, ranks, x, t, (s, z))
                        plain = routes_for(rules_j, ranks, x, t, None)
                        trust = pool_j.rank(t, s, supplied)
                        ignore = pool_j.rank(t, 0, plain)
                        heads[t] = {k: (v[0] if v else "") for k, v in supplied.items()}
                        scored = cq.pool_rates(pool_j, t, s, supplied)
                        require([f for f, _, _ in scored] == trust, "OOF Pool rate ranking drift")
                        margins[t] = (scored[0][1] - scored[1][1]) if len(scored) >= 2 else 1.0
                        y0_by_t[t] = ignore[0]
                        y1_by_t[t] = trust[0]
                    for ts in TASKS:
                        if s in ts:
                            continue
                        y0 = tuple(y0_by_t[t] for t in ts)
                        y1 = tuple(y1_by_t[t] for t in ts)
                        o0 = all(y0[j] in cells[t] for j, t in enumerate(ts))
                        o1 = all(y1[j] in cells[t] for j, t in enumerate(ts))
                        d = sum(1 for a, b in zip(y0, y1) if a != b)
                        mval = min(margins[t] for t in ts) if d == 0 else min(margins[t] for a, b, t in zip(y0, y1, ts) if a != b)
                        for high in (True, False):
                            w = 3.0 if valid == high else 1.0
                            oof_ignore_ok += int(o0) * w
                            oof_trust_ok += int(o1) * w
                            oof_n += w
                            raw_items.append(dict(
                                fold=fold_idx,
                                z=z,
                                high=high,
                                possible=poss,
                                menu_size=menu_size,
                                y0=y0,
                                y1=y1,
                                heads=heads,
                                margins=margins,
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


def open_candidates_from_crossed(crossed, y0, y1, cap=16):
    """Build [y0, y1, ...open_triples] ALWAYS preserving index 0=y0 and index 1=y1.

    Even when y0 == y1, cands[1] stays y1 so terminal_risks detects same_01 properly
    and new open proposals only appear at index >= 2 (`open:k`).
    """
    cands = [y0, y1]
    seen = {y0, y1}
    for pair in crossed:
        if len(cands) >= cap + 2:
            break
        if any(not cell for cell in pair):
            continue
        triple = tuple(cell[0] for cell in pair)
        if triple not in seen:
            seen.add(triple)
            cands.append(triple)
    return cands


def precompute_profiles_for_lexeme(prof, x, collected):
    """Call Profiles.propose grouped by `ts` outermost so `_rank` runs once per (x, ts)
    instead of 240x per lexeme (12x speedup, bit-identical outputs!)."""
    cache = {}
    raw_pairs = 0
    for ts in TASKS:
        for s in SLOTS:
            if s in ts:
                continue
            for valid in (True, False):
                z = collected[x, s, valid, True]["z"]
                res = prof.propose(x, ts, (s, z))
                crossed = res.get("crossed", [])
                raw_pairs += len(crossed)
                cache[(s, valid, ts)] = crossed
    return cache, raw_pairs


def run_track(name, table, teach_keys, dev_roster, groups):
    """Run full Wave 2 competition on one authorized discovery track."""
    t0 = time.monotonic()
    require(len(set(teach_keys)) == N, f"expected {N} teaching keys")
    require(len(dev_roster) == 80, f"expected 80 dev lexemes, got {len(dev_roster)}")
    require(len({groups[x] for x in dev_roster}) == 80, "expected 80 distinct dev families")
    require(not ({groups[x] for x in teach_keys} & {groups[x] for x in dev_roster}), "teach/dev family overlap")

    # 1. Fit Arm 1b & Arm 2 strictly on family-excluded teaching OOF
    oof_rows, margin_median, oof_stats = build_oof_teaching_rows(table, teach_keys, groups)
    t_oof = time.monotonic()
    arm1b = cq.TrainTable().fit(oof_rows)
    arm2a = cq.ConsequenceTree(mode="1d", target_app="B").fit_with_lofo(oof_rows)
    arm2a_C = cq.ConsequenceTree(mode="1d", target_app="C").fit_with_lofo(oof_rows)
    arm2b = cq.ConsequenceTree(mode="3d").fit_with_lofo(oof_rows)
    arm2bf = cq.FactoredConsequence().fit_with_lofo(oof_rows)

    tot_oof_w = sum(r["weight"] for r in oof_rows)
    clean_nll = -sum(
        r["weight"] * math.log(max(arm2b.predict_probs(r["feat"])[r["outcome"]], 1e-12))
        for r in oof_rows
    ) / tot_oof_w
    leak_rows = [dict(r, feat=dict(r["feat"], valid_leak=int(r["valid"]))) for r in oof_rows]
    leak_audit = gr.verify_leaking_feature_caught(
        cq.ConsequenceTree, leak_rows, clean_nll, base_features=cq.FEATURE_NAMES,
    )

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
    t_dev_collect = time.monotonic()

    # 3. Evaluate no-clue bare contract separately with paired whole-family bootstrap!
    bare_fam_blocks = {app: [] for app in ("A", "B", "C", "C_prime")}
    bare_hit = 0
    bare_n = 0
    for x in dev_roster:
        cells = table[x]
        bare_by_t = {
            t: collected[x, (2 if t == 1 else 1), True, True]["choices"][t].rankings["ignore"][0]
            for t in SLOTS
        }
        b_atoms, b_supp = cm.build_bare_atoms(x)
        b_w, _ = cm.posterior(b_atoms, b_supp, [], [])
        fam_bare = {app: [] for app in ("A", "B", "C", "C_prime")}
        for ts in TASKS:
            y0 = tuple(bare_by_t[t] for t in ts)
            o0 = all(y0[j] in cells[t] for j, t in enumerate(ts))
            bare_n += 1
            bare_hit += int(o0)
            b_masks = cm.candidate_masks(x, 1, ts, b_atoms, [y0])
            for app in ("A", "B", "C", "C_prime"):
                r3b_bare, _ = cm.terminal_risks(app, b_w, b_masks, [y0], mode="coherent")
                a3b_bare, _ = ct.choose_min_action(app, r3b_bare)
                fam_bare[app].append(dict(
                    valid=True, high=True, linked=False,
                    actions={"ignore": "ignore", "abstain": "abstain", "joint_coherent": a3b_bare},
                    losses={
                        "ignore": ct.realized_loss(app, "ignore", o0, o0, same_output=True),
                        "abstain": ct.realized_loss(app, "abstain", o0, o0, same_output=True),
                        "joint_coherent": ct.realized_loss(app, a3b_bare, o0, o0, same_output=True),
                    },
                ))
        for app in ("A", "B", "C", "C_prime"):
            bare_fam_blocks[app].append(fam_bare[app])

    no_clue_summary = dict(
        requests=bare_n,
        bare_whole_rate=round(bare_hit / bare_n, 6),
        by_app={
            app: gr.grade_app(bare_fam_blocks[app], ("ignore", "abstain", "joint_coherent"), app, ref_arms=("ignore",))["slices"]["weighted"]
            for app in ("A", "B", "C", "C_prime")
        },
    )

    # 4. Evaluate all arms + controls + 4 upper bounds + open construction on dev!
    APPS = ("B", "C", "A", "C_prime", "forced_B")
    ARM_NAMES = (
        "ignore", "trust", "badge", "validity_only", "abstain",
        "train_table", "conseq_1d", "conseq_1d_C", "conseq_3d", "conseq_3d_dirichlet", "conseq_3d_factored",
        "joint_marginal", "joint_coherent",
        "robust_minimax_regret", "robust_maximin", "robust_dominance",
        "oracle_validity", "oracle_route_per_report", "oracle_route_per_request", "oracle_answer_hindsight",
    )
    APP_A_EXTRA = (
        "both", "fixed_question_sil0", "fixed_question_sil20",
        "joint_coherent_evsi", "joint_coherent_evsi_sil20",
        "robust_minimax_evsi", "robust_minimax_evsi_sil20",
    )
    C_PRIME_EXTRA = ("both",)

    family_blocks = {app: [] for app in APPS}
    calib_records = []
    validity_records = []
    sel_records = []
    open_stats = defaultdict(float)
    dev_ignore_ok = 0.0
    dev_trust_ok = 0.0
    dev_w_tot = 0.0
    raw_profile_pairs = 0
    open_cands_tot = 0
    replay_badge_triples = 0
    replay_noisy_triples = 0

    for x in dev_roster:
        cells = table[x]
        prof_cache, x_raw_pairs = precompute_profiles_for_lexeme(prof, x, collected)
        raw_profile_pairs += x_raw_pairs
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
                    validity_records.append(dict(valid=valid, high=high, badge=pi_badge, posterior=v_prob))

                    atoms, supp = cm.build_atoms(x, s, menu)
                    w_nom, _ = cm.posterior(atoms, supp, menu, reps)
                    r_grid, r_scen_weights = jr.precompute_scenario_weights(
                        cm, atoms, supp, menu, reps, pi0=pi_badge,
                    )

                    ts_list = [ts for ts in TASKS if s not in ts]
                    require(len(ts_list) == 10)
                    ts_data = []
                    for ts in ts_list:
                        y0 = tuple(ch[t].rankings["ignore"][0] for t in ts)
                        y1 = tuple(ch[t].rankings["trust"][0] for t in ts)
                        o0_cells = tuple(y0[j] in cells[t] for j, t in enumerate(ts))
                        o1_cells = tuple(y1[j] in cells[t] for j, t in enumerate(ts))
                        o0 = all(o0_cells)
                        o1 = all(o1_cells)
                        w_anchor = 3 if valid == high else 1
                        b_ok = all(ch[t].rankings["badge"][0] in cells[t] for t in ts)
                        n_ok = all(ch[t].rankings["noisy"][0] in cells[t] for t in ts)
                        replay_badge_triples += w_anchor * int(b_ok)
                        replay_noisy_triples += w_anchor * int(n_ok)

                        union_ok = all(
                            any(cand in cells[t] for cand in ch[t].rankings["badge"])
                            for t in ts
                        )
                        ts_data.append((ts, y0, y1, o0, o1, o0_cells, o1_cells, union_ok))

                    best_report_route = {}
                    for app in APPS:
                        l_ign = sum(ct.realized_loss(app, "ignore", o0, o1, same_output=(y0 == y1)) for _, y0, y1, o0, o1, _, _, _ in ts_data)
                        l_tru = sum(ct.realized_loss(app, "trust", o0, o1, same_output=(y0 == y1)) for _, y0, y1, o0, o1, _, _, _ in ts_data)
                        best_report_route[app] = "trust" if l_tru < l_ign else "ignore"

                    for ts, y0, y1, o0, o1, o0_cells, o1_cells, union_ok in ts_data:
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
                        p_2bd = cq.apply_dirichlet(dir_W, dir_b, p_2b, same_output=same_01)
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

                        sel_conf = {"badge": 0.75}
                        sel_corr = {"badge": o1 if high else o0}
                        for cname, pvec in (("train_table", p_1b), ("conseq_3d", p_2b), ("joint_marginal", p_3a), ("joint_coherent", p_3b)):
                            act_f, _ = ct.bayes_action_from_rbnc("forced_B", pvec, same_01)
                            p_ok = (pvec[0] + pvec[3]) if act_f == "trust" else (pvec[1] + pvec[3])
                            sel_conf[cname] = p_ok
                            sel_corr[cname] = o1 if act_f == "trust" else o0
                        sel_records.append(dict(
                            valid=valid, high=high, tie_hash=gr.tie_hash(x, s, ts),
                            conf=sel_conf, correct=sel_corr,
                        ))

                        open_cands = open_candidates_from_crossed(prof_cache[(s, valid, ts)], y0, y1, cap=16)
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

                        q_ask = min(j for j in OPTIONS[ts] if j != s)
                        q_reply = cells[q_ask][0]
                        yq_choices = collected[x, q_ask, True, high]["choices"]
                        y_q = tuple(yq_choices[t].rankings["trust"][0] for t in ts)
                        yq_cells = tuple(y_q[j] in cells[t] for j, t in enumerate(ts))
                        yq_ok = all(yq_cells)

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
                                "conseq_1d_C": arm2a_C.decide_1d(feat, app),
                                "conseq_3d": ct.bayes_action_from_rbnc(app, p_2b, same_01)[0],
                                "conseq_3d_dirichlet": ct.bayes_action_from_rbnc(app, p_2bd, same_01)[0],
                                "conseq_3d_factored": ct.bayes_action_from_rbnc(app, p_2bf, same_01)[0],
                            }
                            if app != "forced_B":
                                acts["abstain"] = "abstain"
                            else:
                                acts["abstain"] = "ignore"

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

                            acts["oracle_validity"] = "trust" if (valid and not same_01) else "ignore"
                            acts["oracle_route_per_report"] = "ignore" if same_01 else best_report_route[app]
                            legal_t = ct.legal_terminal_actions(app, same_output=same_01)
                            best_req_a = min(legal_t, key=lambda a: ct.realized_loss(app, a, o0, o1, same_output=same_01))
                            acts["oracle_route_per_request"] = best_req_a
                            acts["oracle_answer_hindsight"] = best_req_a

                            losses = {}
                            fixes = {}
                            breaks = {}
                            cell_fixes = {}
                            cell_breaks = {}
                            c_fix_1 = sum(1 for a, b in zip(o0_cells, o1_cells) if b and not a)
                            c_brk_1 = sum(1 for a, b in zip(o0_cells, o1_cells) if a and not b)
                            for aname, act in acts.items():
                                if aname == "oracle_answer_hindsight":
                                    losses[aname] = 0.0 if union_ok else ct.realized_loss(app, best_req_a, o0, o1, same_output=same_01)
                                else:
                                    losses[aname] = ct.realized_loss(app, act, o0, o1, same_output=same_01)
                                if act in ("trust", "kb1"):
                                    fixes[aname] = int(o1 and not o0)
                                    breaks[aname] = int(o0 and not o1) if act == "trust" else 0
                                    cell_fixes[aname] = c_fix_1
                                    cell_breaks[aname] = c_brk_1 if act == "trust" else 0
                                else:
                                    fixes[aname] = 0
                                    breaks[aname] = 0
                                    cell_fixes[aname] = 0
                                    cell_breaks[aname] = 0

                            if app == "A":
                                l_fq_0 = 0.2 + ct.realized_commit_loss("A", yq_ok, False, o0, y_q == y0)
                                l_fq_20 = 0.2 + 0.8 * ct.realized_commit_loss("A", yq_ok, False, o0, y_q == y0) + 0.2 * ct.realized_loss("A", "ignore", o0, o1, same_output=same_01)
                                acts["fixed_question_sil0"] = f"ask:{q_ask}"
                                losses["fixed_question_sil0"] = l_fq_0
                                fixes["fixed_question_sil0"] = int(yq_ok and not o0)
                                breaks["fixed_question_sil0"] = int(o0 and not yq_ok)
                                cell_fixes["fixed_question_sil0"] = sum(1 for a, b in zip(o0_cells, yq_cells) if b and not a)
                                cell_breaks["fixed_question_sil0"] = sum(1 for a, b in zip(o0_cells, yq_cells) if a and not b)

                                acts["fixed_question_sil20"] = f"ask:{q_ask}"
                                losses["fixed_question_sil20"] = l_fq_20
                                fixes["fixed_question_sil20"] = 0
                                breaks["fixed_question_sil20"] = 0
                                cell_fixes["fixed_question_sil20"] = 0
                                cell_breaks["fixed_question_sil20"] = 0

                                best_ta, best_tl = ct.choose_min_action("A", r3b)
                                for sil_tag, sil_p in (("", 0.0), ("_sil20", 0.2)):
                                    ask_l, rmap = cm.eval_ask_evsi(
                                        "A", x, s, q_ask, w_nom, atoms, masks, cands,
                                        mode="coherent", silence_prob=sil_p, ask_cost=0.2,
                                    )
                                    k3 = f"joint_coherent_evsi{sil_tag}"
                                    if ask_l < best_tl - 1e-12:
                                        acts[k3] = f"ask:{q_ask}"
                                        post_a = rmap.get(q_reply, rmap.get("<UNK>", best_ta))
                                        sil_a = rmap.get("⊥", best_ta)
                                        losses[k3] = 0.2 + (1.0 - sil_p) * ct.realized_loss("A", post_a, o0, o1, same_output=same_01) + sil_p * ct.realized_loss("A", sil_a, o0, o1, same_output=same_01)
                                    else:
                                        acts[k3] = best_ta
                                        losses[k3] = ct.realized_loss("A", best_ta, o0, o1, same_output=same_01)
                                    fixes[k3] = 0
                                    breaks[k3] = 0
                                    cell_fixes[k3] = 0
                                    cell_breaks[k3] = 0

                                    r4_evsi = jr.robust_decisions(
                                        cm, "A", atoms, supp, menu, reps, masks, cands,
                                        pi0=pi_badge, grid=r_grid, scen_weights=r_scen_weights,
                                        ask_q=q_ask, x=x, s=s, silence_prob=sil_p, ask_cost=0.2,
                                    )
                                    a4e = r4_evsi["robust_minimax_regret"]
                                    k4 = f"robust_minimax_evsi{sil_tag}"
                                    acts[k4] = a4e
                                    if a4e.startswith("ask:"):
                                        rmap4 = r4_evsi["ask_reply_map"]
                                        post_a = rmap4.get(q_reply, rmap4.get("<UNK>", best_ta))
                                        sil_a = rmap4.get("⊥", best_ta)
                                        losses[k4] = 0.2 + (1.0 - sil_p) * ct.realized_loss("A", post_a, o0, o1, same_output=same_01) + sil_p * ct.realized_loss("A", sil_a, o0, o1, same_output=same_01)
                                    else:
                                        losses[k4] = ct.realized_loss("A", a4e, o0, o1, same_output=same_01)
                                    fixes[k4] = 0
                                    breaks[k4] = 0
                                    cell_fixes[k4] = 0
                                    cell_breaks[k4] = 0

                            fam_app_rows[app].append(dict(
                                valid=valid, high=high, linked=linked,
                                actions=acts, losses=losses, fixes=fixes, breaks=breaks,
                                cell_fixes=cell_fixes, cell_breaks=cell_breaks,
                            ))

        for app in APPS:
            family_blocks[app].append(fam_app_rows[app])

    if name in REPLAY_ANCHOR:
        require(
            (replay_badge_triples, replay_noisy_triples) == REPLAY_ANCHOR[name],
            f"replay anchor drift on {name}: {(replay_badge_triples, replay_noisy_triples)} != {REPLAY_ANCHOR[name]}",
        )

    t_done = time.monotonic()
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
    validity_brier = gr.grade_validity_brier(validity_records)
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
        conseq_1d_C=arm2a_C.stats,
        conseq_3d=arm2b.stats,
        conseq_3d_factored=arm2bf.stats,
        coherent_model=dict(cm.stats),
        replay_anchor_verified=True,
        stage_seconds=dict(
            oof=round(t_oof - t0, 1),
            dev_collect=round(t_dev_collect - t_oof, 1),
            eval=round(t_done - t_dev_collect, 1),
        ),
        oof_shift=dict(
            **oof_stats,
            dev_ignore_rate=round(dev_ignore_ok / dev_w_tot, 6),
            dev_trust_rate=round(dev_trust_ok / dev_w_tot, 6),
        ),
    )

    return dict(
        graded=graded,
        calibration=calibration,
        validity_brier=validity_brier,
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


def render(tracks, gate, out):
    print("## Wave 2 Arena II · Authorized exposed discovery comparison (realized caller loss)\n", file=out)
    print("Lower loss is better. Paired whole-family bootstrap (2,000 draws, 80 families/track): negative delta = arm beats reference. Realized mix surcharge is 0 on these tracks (`aligned_bundles=False`).\n", file=out)

    print("### Pre-locked screening gate verdict (`grade.evaluate_gate`)\n", file=out)
    for app in ("B", "A"):
        print(f"- **Application `{app}`:**", file=out)
        for arm, res in gate[app].items():
            print(f"  - `{arm}`: passed=`{res['passed']}`, passing_languages=`{res['passing_languages']}`, clean_regression=`{res['clean_regression']}`", file=out)
    print("", file=out)

    for app in ("B", "C", "A", "C_prime", "forced_B"):
        print(f"### Application `{app}` · weighted channel (calibrated badge)\n", file=out)
        cols = ["ignore", "badge", "train_table", "conseq_1d", "conseq_1d_C", "conseq_3d", "joint_marginal", "joint_coherent", "robust_minimax_regret", "robust_dominance", "oracle_route_per_request"]
        if app == "A":
            cols = ["ignore", "badge", "both", "train_table", "conseq_3d", "joint_coherent", "joint_coherent_evsi", "fixed_question_sil0", "robust_minimax_regret", "oracle_route_per_request"]
        print("| Track | " + " | ".join(cols) + " | Descriptive lowest-loss arm vs strongest unchanged [unadjusted 95% CI] (no-strongest) |", file=out)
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

    print("\n### Calibration, validity Brier, 75%-coverage selective risk, open construction & no-clue\n", file=out)
    for name, row in tracks.items():
        print(f"- **{name}**", file=out)
        print(f"  - RBNC calibration: `{json.dumps(row['calibration'])}`", file=out)
        print(f"  - Validity Brier: `{json.dumps(row['validity_brier'])}`", file=out)
        print(f"  - Selective 75% error: `{json.dumps(row['selective_75'])}`", file=out)
        print(f"  - Open construction (B): `{json.dumps(row['open_construction'])}`", file=out)
        print(f"  - No-clue bare (B): `{json.dumps(row['no_clue']['by_app']['B']['arms'])}`", file=out)
        print(f"  - Leak sensitivity, timings & OOF shift: `{json.dumps({'leak': row['leak_audit'], 'stage_seconds': row['work']['stage_seconds'], 'oof_shift': row['work']['oof_shift']})}`", file=out)


if __name__ == "__main__":
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise SystemExit("GitHub-hosted runner required")
    tracks = run_all_tracks()
    gate = gr.evaluate_gate(tracks)
    Path("competition.json").write_text(json.dumps(dict(sha=os.environ.get("GITHUB_SHA", "unknown"), gate=gate, tracks=tracks), indent=2))
    with Path("competition.md").open("w") as out:
        render(tracks, gate, out)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as out:
            print(Path("competition.md").read_text(), file=out)
