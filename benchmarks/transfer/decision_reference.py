"""Independent, aggregate-only reconstruction of one transfer track."""

from itertools import combinations
from random import Random


def reconstruct(roster, table, predictions):
    """Return counts and track-local gates; the caller combines primary tracks."""
    roster = tuple(roster)
    if len(roster) != 80 or len(set(roster)) != 80:
        raise ValueError("expected 80 distinct family citations")
    cells = range(1, 7)
    models = ("relation", "simple", "full")
    unique = dict.fromkeys(models, 0)
    triples = dict.fromkeys(models, 0)
    comparators = models[1:]
    fixes = dict.fromkeys(comparators, 0)
    breaks = dict.fromkeys(comparators, 0)
    family_nets = {model: [] for model in comparators}

    for citation in roster:
        hits = {model: {} for model in models}
        accepted = {target: set(table[citation][target]) for target in cells}
        for source in cells:
            for target in cells:
                if source == target:
                    continue
                orders = predictions[citation, source, target]
                for model in models:
                    order = orders[model]
                    hit = bool(order) and order[0] in accepted[target]
                    hits[model][source, target] = hit
                    unique[model] += hit

        nets = dict.fromkeys(comparators, 0)
        for targets in combinations(cells, 3):
            for source in cells:
                if source in targets:
                    continue
                complete = {
                    model: all(hits[model][source, target] for target in targets)
                    for model in models
                }
                for model in models:
                    triples[model] += complete[model]
                for model in comparators:
                    fixed = complete["relation"] and not complete[model]
                    broken = complete[model] and not complete["relation"]
                    fixes[model] += fixed
                    breaks[model] += broken
                    nets[model] += fixed - broken
        for model in comparators:
            family_nets[model].append(nets[model])

    points_per_trial = 100 / (len(roster) * 60)
    rng = Random("flexion-pilot-v1")
    samples = {model: [] for model in comparators}
    families = range(len(roster))
    for _ in range(2000):
        draw = rng.choices(families, k=len(roster))
        for model in comparators:
            samples[model].append(sum(family_nets[model][i] for i in draw))

    result = {"unique": unique, "triples": triples}
    for model in comparators:
        net = fixes[model] - breaks[model]
        ordered = sorted(samples[model])
        result[model] = {
            "fix": fixes[model],
            "break": breaks[model],
            "points": net * points_per_trial,
            "ci": [ordered[i] * points_per_trial for i in (49, 1949)],
            "net_without_best": net - max(0, max(family_nets[model])),
        }

    simple = result["simple"]
    result["advance"] = (
        simple["points"] >= 1
        and simple["ci"][0] > 0
        and simple["net_without_best"] > 0
    )
    result["replace"] = (
        result["advance"]
        and result["full"]["ci"][0] > -1
        and all(unique["relation"] >= unique[model] for model in comparators)
    )
    return result
