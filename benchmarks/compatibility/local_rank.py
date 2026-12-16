"""Private single-source worker. Neither a grammar nor a label table is an input."""
import json
import math
import sys
import tracemalloc

import analogy
import latent
import reference
import relation
import transducer

ARMS = dict(relation=relation.Model, analogy=analogy.Model, latent=latent.Model,
            transducer=transducer.Model)


def rank(model, x, target, clue, inventory, check=None):
    if target == clue[0] or len(inventory) != len(set(inventory)):
        raise ValueError('invalid request')
    scores = {}
    for y in inventory:
        value = model.score(x, target, clue, y)
        if not value or not all(math.isfinite(v) for v in value):
            raise ValueError('invalid score')
        if check is not None and check.score(x, target, clue, y) != value:
            raise ValueError('independent verifier disagreement')
        scores[y] = value
    # Stable: ties keep the Simple selector's ordering, never oracle order.
    return sorted(inventory, key=scores.get, reverse=True)


def run(train, source, requests, meter):
    if source not in range(1, 7):
        raise ValueError('invalid source')
    answers, costs = {}, {}
    check = reference.Reference(train)
    for name, constructor in ARMS.items():
        if meter:
            tracemalloc.start()
        model = constructor(train)
        stats = model.stats()
        if meter:
            current, peak = tracemalloc.get_traced_memory()
            snapshot = tracemalloc.take_snapshot()
            tracemalloc.stop()
            stats.update(live_blocks=len(snapshot.traces), live_bytes=current, peak_bytes=peak)
            del snapshot
        output = []
        calls = 0
        for x, form, targets in requests:
            clue = (source, form)
            for t, inventory in targets:
                ranked = rank(model, x, t, clue, inventory, check if name == 'relation' else None)
                output.append((x, source, t, ranked))
                calls += len(inventory)
        stats['score_calls'] = calls
        if not all(type(v) is int and v >= 0 for v in stats.values()):
            raise ValueError('non-count cost')
        costs[name] = stats
        answers[name] = output
        del model
    return answers, costs


if __name__ == '__main__':
    json.dump(run(*json.load(sys.stdin)), sys.stdout, allow_nan=False)
