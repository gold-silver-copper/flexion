"""Exact finite decision experiments. Hypothesis labels are scorer-only."""
from collections import defaultdict
from fractions import Fraction as F
from itertools import combinations, product

ASK, PASS = F(1, 10), F(1, 3)


def subsets(items):
    items = tuple(items)
    for size in range(len(items)+1):
        yield from combinations(items, size)


def obstructions(accepted):
    """Minimal world sets on which no single spelling works."""
    bad = []
    for group in subsets(range(len(accepted))):
        if not group or any(set(b).issubset(group) for b in bad):
            continue
        if not set.intersection(*(set(accepted[i]) for i in group)):
            bad.append(group)
    return bad


def separates(bad, columns, subset):
    return all(any(len({columns[q][i] for i in group}) > 1 for q in subset) for group in bad)


def partition(indices, values):
    parts = defaultdict(list)
    for i in indices:
        parts[values[i]].append(i)
    return list(parts.values())


def census():
    # Every triple of nonempty acceptance sets and every two binary channels.
    actions = range(3)
    sets = [set(s) for s in subsets(actions) if s]
    channels = list(product(range(2), repeat=3))
    cases = checks = pairwise_errors = 0
    for accepted in product(sets, repeat=3):
        bad = obstructions(accepted)
        for columns in product(channels, repeat=2):
            cases += 1
            for chosen in subsets(range(2)):
                views = [tuple(columns[q][i] for q in chosen) for i in range(3)]
                blocks = partition(range(3), views)
                optimal = sum(len(block) - max(sum(y in accepted[i] for i in block) for y in actions)
                              for block in blocks)
                brute = min(sum(y not in accepted[i] for block, y in zip(blocks, policy) for i in block)
                            for policy in product(actions, repeat=len(blocks)))
                if optimal != brute or separates(bad, columns, chosen) != (brute == 0):
                    raise ValueError('obstruction or decision bound failed')
                if brute and separates([b for b in bad if len(b) == 2], columns, chosen):
                    pairwise_errors += 1
                checks += 1
    if not pairwise_errors:
        raise ValueError('pair-only mutant survived')
    return dict(cases=cases, subset_checks=checks, pair_only_false_certificates=pairwise_errors)


def experiment(accepted, channels, weights=None):
    """Omniscient experiment design, not a predictor with a sample ID.

    A belief is a set of compatible worlds with original weights. Pay for
    attempts, including absence. Resolve cost ties by stopping first.
    """
    indices = tuple(range(len(accepted)))
    weights = tuple(map(F, weights or [1]*len(indices)))
    menu = tuple(channels)
    if len(weights) != len(indices) or min(weights) <= 0 or any(len(c) != len(indices) for c in channels.values()):
        raise ValueError('invalid decision instance')
    actions = sorted(set.union(*map(set, accepted)))
    bad = obstructions(accepted)
    fixes = [s for s in subsets(menu) if separates(bad, channels, s)]

    def mass(group):
        return sum(weights[i] for i in group)

    def risk(group):
        return min(sum(weights[i] for i in group if y not in accepted[i]) for y in actions) / mass(group)

    def policy(group, remaining):
        best = min(risk(group), PASS), 'stop'
        for q in remaining:
            rest = tuple(k for k in remaining if k != q)
            blocks = partition(group, channels[q])
            loss = ASK + sum(mass(b) * policy(b, rest)[0] for b in blocks) / mass(group)
            if loss < best[0]:
                best = loss, q
        return best

    best, first = policy(indices, menu)
    return dict(forced=str(risk(indices)), optional=str(min(PASS, risk(indices))), optimal=str(best),
                first=first, minimum=len(fixes[0]) if fixes else None,
                minimal_menus=[list(s) for s in fixes if len(s) == len(fixes[0])],
                largest_minimal_conflict=max(map(len, bad), default=0))


def catalogue():
    pair = [{0}, {1}]
    result = {'no_separator': experiment(pair, {'copy': (0, 0), 'unanswered': (None, None)}),
              'variants': experiment([{0, 1}, {1, 2}, {0, 2}], {'feature': (0, 0, 1)}),
              'legitimate_disagreement': experiment([{0, 1}, {1}], {}),
              'xor': experiment([{0}, {1}, {1}, {0}], {'left': (0, 0, 1, 1), 'right': (0, 1, 0, 1)}),
              'branching': experiment([{i} for i in range(4)], {
                  'class': (0, 0, 1, 1), 'left': (0, 1, 0, 0), 'right': (0, 0, 0, 1)}),
              'partial_reply': experiment(pair * 2, {'ask': (0, 1, None, None)}),
              'correction': experiment(pair, {'withdraw': (0, 0), 'replacement': (0, 1)}),
              'known_inverted_badge': experiment(pair * 2, {'trusted': (0, 1, 1, 0)}, [1, 1, 3, 3]),
              'independent_report': experiment(pair * 2, {'verify': (0, 1, 1, 0)}, [4, 4, 1, 1])}
    # Different potential sources of the same separating bit. Assumptions,
    # not a claim that a real annotation or related form is infallible.
    for q, outcomes in [('principal_part', ('daris', 'darus')),
                        ('verified_origin', ('same-entry', 'misassigned')),
                        ('related_lexeme', ('nadari', 'nadaru')),
                        ('feature', ('animate', 'inanimate')),
                        ('sound_constraint', ('palatal', 'plain'))]:
        result[q] = experiment(pair, {q: outcomes})
    result['analogy_not_entailed'] = experiment(pair * 2, {'related': (0, 1, 1, 0)}, [9, 9, 1, 1])
    for p in (1, 5, 9):
        result[f'prior_{p}_of_10'] = experiment(pair, {'copy': (0, 0)}, [p, 10-p])
    return result


def reporter_posterior(copy, silence):
    """Condition on a positive first report, then agreement or selective silence.

    Uniform binary latent class. An independent channel is 4/5 accurate.
    When silence is enabled the second channel suppresses negatives only.
    """
    masses = []
    for p in (F(4, 5), F(1, 5)):
        positive = copy + (1-copy)*p
        masses.append(p * (1-positive if silence else positive))
    return str(masses[0]/sum(masses)) if sum(masses) else 'impossible'


def dependence():
    result = {mode: {name: reporter_posterior(rho, silent)
                   for name, silent in [('agree', False), ('silent', True)]}
            for mode, rho in [('independent', F(0)), ('half_copy', F(1, 2)), ('copy', F(1))]}
    # Symmetric badge with accuracy 1/4. Compare a calibrated reversal
    # against a recipient who assumes accuracy 3/4. Both pay for the ask.
    result['badge'] = {}
    for label, forecast in [('honest', F(1, 4)), ('misled', F(3, 4))]:
        truth = F(1, 4)
        error = truth if forecast < F(1, 2) else 1-truth
        brier = truth*(1-forecast)**2 + (1-truth)*forecast**2
        result['badge'][label] = dict(forced_ask_loss=str(ASK + error), brier=str(brier))
    return result
