"""Independent paired grader for wave 2 (benchmarks/inference/competition.md).

grade(blocks) takes 80 family blocks. Each block holds 240 records: 60 joint
trials for each of the four validity x badge conditions. A record is a dict

    {'valid': bool, 'high': bool, 'linked': bool,
     'arms': {arm_name: (bool, bool, bool)}}

where each arm tuple holds top-1 correctness for the three targets of the
joint request. The result contains aggregates only: no records, predictions or
per-family values.

Unique decisions: each original source-target decision occurs in six joint
requests, and those requests share its source report, so they share a stratum
(valid, high, linked). Unique counts are cell counts divided by six. The grader
checks that every cell-level count (cells, correct cells, cell fixes and cell
losses) is divisible by six within each family and stratum. It raises
ValueError if one is not. Weights are integers and depend only on the stratum,
so weighted unique counts stay integral.
"""

import math
import random

FAMILIES = 80
RECORDS = 240
PER_CONDITION = 60
WIDTH = 3
OCCURRENCES = 6
DRAWS = 2000
SEED = "flexion-pilot-v1"
REQUIRED_ARMS = ("noisy", "badge", "trust", "ignore")
REFERENCE = "badge"
FOCUS = "noisy"
CONDITIONS = ((True, True), (True, False), (False, True), (False, False))


def _channel(key):
    valid, high, _ = key
    return 3 if valid == high else 1


def _reverse(key):
    valid, high, _ = key
    return 1 if valid == high else 3


def _uniform(key):
    return 1


# (name, stratum filter, stratum weight); a stratum key is (valid, high, linked).
SLICES = (
    ("weighted", lambda k: True, _channel),
    ("reversed", lambda k: True, _reverse),
    ("clean", lambda k: k[0], _uniform),
    ("linked_false", lambda k: k[2] and not k[0], _channel),
    ("unlinked_false", lambda k: not k[2] and not k[0], _channel),
    ("linked_true", lambda k: k[2] and k[0], _channel),
    ("unlinked_true", lambda k: not k[2] and k[0], _channel),
)

CELL_FIELDS = ("cells", "cell_correct", "cell_fix", "cell_loss")


def _check_bool(value, where):
    if type(value) is not bool:
        raise ValueError(f"{where}: expected bool, got {type(value).__name__}")


def _validate(blocks):
    if len(blocks) != FAMILIES:
        raise ValueError(f"expected {FAMILIES} family blocks, got {len(blocks)}")
    arms = None
    for f, block in enumerate(blocks):
        if len(block) != RECORDS:
            raise ValueError(f"family {f}: expected {RECORDS} records, got {len(block)}")
        conditions = {c: 0 for c in CONDITIONS}
        for i, record in enumerate(block):
            where = f"family {f} record {i}"
            for field in ("valid", "high", "linked"):
                _check_bool(record[field], f"{where} {field}")
            conditions[(record["valid"], record["high"])] += 1
            names = frozenset(record["arms"])
            if arms is None:
                missing = [a for a in REQUIRED_ARMS if a not in names]
                if missing:
                    raise ValueError(f"missing required arms: {missing}")
                arms = names
            elif names != arms:
                raise ValueError(f"{where}: arm set differs: {sorted(names ^ arms)}")
            for arm, outcome in record["arms"].items():
                if len(outcome) != WIDTH:
                    raise ValueError(f"{where} arm {arm!r}: expected {WIDTH} outcomes")
                for j, hit in enumerate(outcome):
                    _check_bool(hit, f"{where} arm {arm!r} target {j}")
        for condition, count in conditions.items():
            if count != PER_CONDITION:
                raise ValueError(
                    f"family {f} condition valid={condition[0]} high={condition[1]}: "
                    f"expected {PER_CONDITION} records, got {count}"
                )
    return sorted(arms)


def _tally(block, arms, f):
    """Unweighted per-stratum counts for one family."""
    strata = {}
    for record in block:
        key = (record["valid"], record["high"], record["linked"])
        t = strata.get(key)
        if t is None:
            t = strata[key] = {
                "records": 0,
                "cells": 0,
                "arms": {
                    a: dict.fromkeys(
                        ("triple_correct", "cell_correct", "triple_fix",
                         "triple_loss", "cell_fix", "cell_loss"), 0)
                    for a in arms
                },
            }
        t["records"] += 1
        t["cells"] += WIDTH
        ref = record["arms"][REFERENCE]
        ref_whole = all(ref)
        for a in arms:
            out = record["arms"][a]
            c = t["arms"][a]
            whole = all(out)
            c["triple_correct"] += whole
            c["cell_correct"] += sum(out)
            c["triple_fix"] += whole and not ref_whole
            c["triple_loss"] += ref_whole and not whole
            c["cell_fix"] += sum(1 for x, r in zip(out, ref) if x and not r)
            c["cell_loss"] += sum(1 for x, r in zip(out, ref) if r and not x)
    for key, t in strata.items():
        checks = [("cells", t["cells"])]
        for a in arms:
            for field in ("cell_correct", "cell_fix", "cell_loss"):
                checks.append((f"{a}.{field}", t["arms"][a][field]))
        for name, value in checks:
            if value % OCCURRENCES:
                raise ValueError(
                    f"family {f} stratum valid={key[0]} high={key[1]} linked={key[2]}: "
                    f"{name}={value} is not divisible by {OCCURRENCES}"
                )
    return strata


def _points(numerator, denominator):
    return None if denominator == 0 else 100.0 * numerator / denominator


def _rate(numerator, denominator):
    return None if denominator == 0 else numerator / denominator


def _interval(net, den):
    rng = random.Random(SEED)
    n = len(net)
    values = []
    for _ in range(DRAWS):
        draw = [rng.randrange(n) for _ in range(n)]
        d = sum(den[i] for i in draw)
        if d == 0:
            continue
        values.append(100.0 * sum(net[i] for i in draw) / d)
    values.sort()
    k = len(values)
    if k == 0:
        return None, None, 0
    lo = max(0, math.ceil(0.025 * k) - 1)
    hi = max(lo, math.floor(0.975 * k) - 1)
    return values[lo], values[hi], k


def grade(blocks):
    arms = _validate(blocks)
    tallies = [_tally(block, arms, f) for f, block in enumerate(blocks)]
    others = [a for a in arms if a != REFERENCE]
    slices = {}
    for name, keep, weight in SLICES:
        den = {"records": 0, "triples_weight": 0, "cells": 0,
               "cells_weight": 0, "unique": 0, "unique_weight": 0}
        per_arm = {a: {"triples": 0, "cells": 0, "unique": 0} for a in arms}
        paired = {
            a: {level: {"fix": 0, "loss": 0} for level in ("triple", "cell", "unique")}
            for a in others
        }
        family_net = []
        family_den = []
        for strata in tallies:
            f_net = 0
            f_den = 0
            for key, t in strata.items():
                if not keep(key):
                    continue
                w = weight(key)
                den["records"] += t["records"]
                den["triples_weight"] += w * t["records"]
                den["cells"] += t["cells"]
                den["cells_weight"] += w * t["cells"]
                den["unique"] += t["cells"] // OCCURRENCES
                den["unique_weight"] += w * (t["cells"] // OCCURRENCES)
                f_den += w * t["records"]
                for a in arms:
                    c = t["arms"][a]
                    per_arm[a]["triples"] += w * c["triple_correct"]
                    per_arm[a]["cells"] += w * c["cell_correct"]
                    per_arm[a]["unique"] += w * (c["cell_correct"] // OCCURRENCES)
                    if a == REFERENCE:
                        continue
                    p = paired[a]
                    p["triple"]["fix"] += w * c["triple_fix"]
                    p["triple"]["loss"] += w * c["triple_loss"]
                    p["cell"]["fix"] += w * c["cell_fix"]
                    p["cell"]["loss"] += w * c["cell_loss"]
                    p["unique"]["fix"] += w * (c["cell_fix"] // OCCURRENCES)
                    p["unique"]["loss"] += w * (c["cell_loss"] // OCCURRENCES)
                    if a == FOCUS:
                        f_net += w * (c["triple_fix"] - c["triple_loss"])
            family_net.append(f_net)
            family_den.append(f_den)
        level_den = {"triple": den["triples_weight"], "cell": den["cells_weight"],
                     "unique": den["unique_weight"]}
        for a in others:
            for level, p in paired[a].items():
                p["net"] = p["fix"] - p["loss"]
                p["net_points"] = _points(p["net"], level_den[level])
        for a in arms:
            r = per_arm[a]
            r["triple_rate"] = _rate(r["triples"], den["triples_weight"])
            r["cell_rate"] = _rate(r["cells"], den["cells_weight"])
            r["unique_rate"] = _rate(r["unique"], den["unique_weight"])
        total_net = sum(family_net)
        total_den = sum(family_den)
        best = max(range(len(family_net)), key=lambda i: (family_net[i], -i))
        lower, upper, valid = _interval(family_net, family_den)
        slices[name] = {
            "denominators": den,
            "arms": per_arm,
            "paired": {"reference": REFERENCE, "arms": paired},
            "noisy_vs_badge": {
                "measure": "weighted whole-triple net, percentage points",
                "point": _points(total_net, total_den),
                "lower": lower,
                "upper": upper,
                "draws": DRAWS,
                "valid": valid,
                "seed": SEED,
                "net_without_best": _points(
                    total_net - family_net[best], total_den - family_den[best]),
            },
        }
    return {"families": len(blocks), "arms": arms, "slices": slices}
