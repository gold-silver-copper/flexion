"""Independent Wave 2 grader, paired whole-family bootstrap, calibration & anti-leakage checks.

Completely separate from arm implementations. Accepts structured per-family
records and returns aggregate statistics only (no raw inputs, spellings, or
per-family outputs).
"""
from collections import defaultdict
import hashlib
import math
import random

DRAWS = 2000
SEED = "flexion-pilot-v1"
CONDITIONS = ((True, True), (True, False), (False, True), (False, False))


def _channel_weight(valid, high):
    return 3 if valid == high else 1


def _reverse_weight(valid, high):
    return 1 if valid == high else 3


def _uniform_weight(valid, high):
    return 1


SLICES = (
    ("weighted", lambda r: True, _channel_weight),
    ("reversed", lambda r: True, _reverse_weight),
    ("clean", lambda r: r["valid"], _uniform_weight),
    ("linked_false", lambda r: r["linked"] and not r["valid"], _channel_weight),
    ("unlinked_false", lambda r: (not r["linked"]) and not r["valid"], _channel_weight),
)


def bootstrap_diff(family_deltas, family_weights):
    """Paired whole-family bootstrap (2,000 draws, pilot seed, indices 49/1949).

    Returns (point, ci_lo, ci_hi, valid_draws, without_strongest).
    Here delta = arm_loss - ref_loss, so NEGATIVE is BETTER (lower loss).
    `without_strongest` drops the family most favorable to the observed direction.
    """
    n = len(family_deltas)
    tot_w = sum(family_weights)
    if tot_w <= 0.0:
        return dict(point=None, ci=[None, None], draws=0, without_strongest=None)
    tot_d = sum(family_deltas)
    point = tot_d / tot_w

    rng = random.Random(SEED)
    vals = []
    for _ in range(DRAWS):
        draw = [rng.randrange(n) for _ in range(n)]
        dw = sum(family_weights[i] for i in draw)
        if dw <= 0.0:
            continue
        vals.append(sum(family_deltas[i] for i in draw) / dw)
    vals.sort()
    k = len(vals)
    lo = vals[max(0, math.ceil(0.025 * k) - 1)] if k else None
    hi = vals[max(0, math.floor(0.975 * k) - 1)] if k else None

    # Drop the single family most favorable to the observed sign (most negative if point < 0)
    if point <= 0.0:
        best_i = min(range(n), key=lambda i: (family_deltas[i], i))
    else:
        best_i = max(range(n), key=lambda i: (family_deltas[i], -i))
    rem_w = tot_w - family_weights[best_i]
    without = (tot_d - family_deltas[best_i]) / rem_w if rem_w > 0.0 else None

    return dict(
        point=round(point, 6),
        ci=[round(lo, 6) if lo is not None else None, round(hi, 6) if hi is not None else None],
        draws=k,
        without_strongest=round(without, 6) if without is not None else None,
    )


def grade_app(family_blocks, arm_names, app, ref_arms=("ignore", "badge")):
    """Grade realized caller loss across slices with paired whole-family bootstrap.

    Each record in a family block has:
      - valid: bool
      - high: bool
      - linked: bool
      - losses: {arm_name: float}
      - actions: {arm_name: str}
      - fixes: {arm_name: int}   (whole-request repair vs ignore, optional)
      - breaks: {arm_name: int}  (whole-request break vs ignore, optional)
    """
    if not family_blocks:
        raise ValueError("empty family_blocks")
    slices_out = {}

    for sname, keep, wfn in SLICES:
        fam_w = []
        arm_fam_loss = {a: [] for a in arm_names}
        arm_tot_loss = {a: 0.0 for a in arm_names}
        arm_abstain = {a: 0.0 for a in arm_names}
        arm_ask = {a: 0.0 for a in arm_names}
        arm_fixes = {a: 0.0 for a in arm_names}
        arm_breaks = {a: 0.0 for a in arm_names}
        tot_w = 0.0
        n_rec = 0

        for block in family_blocks:
            fw = 0.0
            fl = {a: 0.0 for a in arm_names}
            for rec in block:
                if not keep(rec):
                    continue
                w = float(wfn(rec["valid"], rec["high"]))
                fw += w
                tot_w += w
                n_rec += 1
                for a in arm_names:
                    lval = rec["losses"][a]
                    fl[a] += w * lval
                    arm_tot_loss[a] += w * lval
                    act = rec["actions"][a]
                    if act == "abstain":
                        arm_abstain[a] += w
                    if act.startswith("ask:"):
                        arm_ask[a] += w
                    if "fixes" in rec and a in rec["fixes"]:
                        arm_fixes[a] += w * rec["fixes"][a]
                    if "breaks" in rec and a in rec["breaks"]:
                        arm_breaks[a] += w * rec["breaks"][a]
            fam_w.append(fw)
            for a in arm_names:
                arm_fam_loss[a].append(fl[a])

        if tot_w == 0.0:
            slices_out[sname] = dict(records=0, weight=0.0, arms={})
            continue

        arms_summary = {}
        for a in arm_names:
            arms_summary[a] = dict(
                mean_loss=round(arm_tot_loss[a] / tot_w, 6),
                abstain_rate=round(arm_abstain[a] / tot_w, 6),
                coverage=round(1.0 - arm_abstain[a] / tot_w, 6),
                ask_rate=round(arm_ask[a] / tot_w, 6),
                fixes=round(arm_fixes[a], 2),
                breaks=round(arm_breaks[a], 2),
            )

        # Strongest admissible unchanged control among ref_arms present
        present_refs = [r for r in ref_arms if r in arms_summary]
        strongest_ref = min(present_refs, key=lambda r: arms_summary[r]["mean_loss"]) if present_refs else None

        paired = {}
        for rname in present_refs:
            paired[rname] = {}
            for a in arm_names:
                if a == rname:
                    continue
                deltas = [arm_fam_loss[a][i] - arm_fam_loss[rname][i] for i in range(len(family_blocks))]
                paired[rname][a] = bootstrap_diff(deltas, fam_w)

        slices_out[sname] = dict(
            records=n_rec,
            weight=tot_w,
            strongest_unchanged=strongest_ref,
            arms=arms_summary,
            paired_vs=paired,
        )

    return dict(app=app, families=len(family_blocks), slices=slices_out)


def grade_calibration(records, prob_arms):
    """Proper scoring rules (multiclass Brier & log-loss) for 4-way (R, B, N, C) predictions."""
    out = {}
    for arm in prob_arms:
        tot_w = 0.0
        brier = 0.0
        nll = 0.0
        for rec in records:
            w = float(_channel_weight(rec["valid"], rec["high"]))
            probs = rec["probs"][arm]
            o = rec["outcome"]
            tot_w += w
            for j in range(4):
                target = 1.0 if j == o else 0.0
                brier += w * (probs[j] - target) ** 2
            nll -= w * math.log(max(probs[o], 1e-12))
        out[arm] = dict(
            brier=round(brier / tot_w, 6) if tot_w else None,
            nll=round(nll / tot_w, 6) if tot_w else None,
        )
    return out


def matched_coverage_risk(records, conf_arms, coverage=0.75):
    """Compare selective whole-request risk at fixed 75% coverage per condition.

    Uses hash-only deterministic label-independent tie-breaking (`rec['tie_hash']`).
    """
    by_cond = defaultdict(list)
    for rec in records:
        by_cond[(rec["valid"], rec["high"])].append(rec)

    out = {}
    for arm in conf_arms:
        tot_w = 0.0
        sel_w = 0.0
        err_w = 0.0
        for (valid, high), rows in sorted(by_cond.items()):
            w = float(_channel_weight(valid, high))
            k = int(len(rows) * coverage)
            ranked = sorted(rows, key=lambda r: (-r["conf"][arm], r["tie_hash"]))
            selected = ranked[:k]
            tot_w += w * len(rows)
            sel_w += w * len(selected)
            err_w += w * sum(1 for r in selected if not r["correct"][arm])
        if sel_w <= 0.0:
            raise ValueError(f"zero coverage denominator for {arm}")
        out[arm] = dict(
            coverage=round(sel_w / tot_w, 6),
            selective_error_rate=round(err_w / sel_w, 6),
        )
    return out


def tie_hash(x, s, ts):
    """Deterministic label-independent content hash for matched-coverage tie-breaking."""
    return hashlib.sha256(f"{x}|{s}|{ts}".encode()).hexdigest()


def verify_feature_invariance(extract_fn, clean_kwargs, mutated_kwargs):
    """Anti-leakage guard: features must be bit-identical when hidden fields are mutated."""
    f1 = extract_fn(**clean_kwargs)
    f2 = extract_fn(**mutated_kwargs)
    if f1 != f2:
        raise ValueError(f"feature leakage detected: {f1} != {f2}")
    return True


def verify_leaking_feature_caught(tree_cls, rows_with_leak, clean_nll):
    """Negative control: a planted `valid` feature drives NLL steeply down and must be rejected."""
    leaked = tree_cls(mode="3d", feature_names=("d", "high", "valid_leak")).fit_with_lofo(rows_with_leak)
    tot_w = sum(r["weight"] for r in rows_with_leak)
    leak_nll = -sum(
        r["weight"] * math.log(max(leaked.predict_probs(r["feat"])[r["outcome"]], 1e-12))
        for r in rows_with_leak
    ) / tot_w
    if not (leak_nll < clean_nll - 0.05):
        raise ValueError(f"planted leak control failed to separate: leak_nll={leak_nll} vs clean={clean_nll}")
    return dict(clean_nll=round(clean_nll, 6), leak_nll=round(leak_nll, 6), detected=True)
