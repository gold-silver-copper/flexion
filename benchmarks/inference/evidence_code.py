"""Explicit code for a regular ending, exceptions and fallible attestations."""
from collections import Counter
from itertools import product

from codec import _R, _W, _slen

ALPHABET = 'abcdefghijklmnopu'
INCUMBENT = 'u'


def others(default):
    return ALPHABET.replace(default, '')


def local(reports, default):
    counts = Counter(y for y, origin in reports if origin is None)
    return min([default, *sorted(counts)],
               key=lambda y: (_slen(y) if y != default else 0) - 4 * counts[y])


def encode(rows, default):
    # None is the literal comparator. The codec tag is paid in all modes.
    if default is not None and default not in tuple(ALPHABET):
        raise ValueError('invalid default')
    if not rows or any(not reports for _, reports in rows):
        raise ValueError('expected nonempty streams')
    w = _W()
    w.put('0' if default is None else '1', 'header_bits')
    w.gamma(len(rows), 'header_bits')
    if default is not None:
        w.put('0' if default == INCUMBENT else '1', 'header_bits')
        if default != INCUMBENT:
            w.string(default, 'model_bits')
    if len({x for x, _ in rows}) != len(rows):
        raise ValueError('duplicate identity')
    for x, reports in rows:
        w.string(x, 'citation_bits')
        w.gamma(len(reports), 'count_bits')
        if default is not None:
            chosen = local(reports, default)
            w.put('0' if chosen == default else '1', 'assignment_bits')
            if chosen != default:
                w.string(chosen, 'exception_bits')
        for i, (y, origin) in enumerate(reports):
            if y not in tuple(ALPHABET):
                raise ValueError('outside finite alphabet')
            if origin is not None:
                if not 0 <= origin < i or reports[origin] != (y, None):
                    raise ValueError('invalid copy')
                w.put('1', 'copy_bits')
                w.gamma(i-origin, 'copy_bits')
                continue
            w.put('0', 'copy_bits')
            if default is None:
                bits = format(ALPHABET.index(y), '05b')
            elif chosen == y:
                bits = '0'
            else:
                bits = '1' + format(others(chosen).index(y), '04b')
            w.put(bits, 'literal_bits')
    return ''.join(w.parts), dict(w.c)


def decode(bits):
    r = _R(bits)
    structured = r.bit() == '1'
    size = r.gamma()
    if structured:
        default = INCUMBENT if r.bit() == '0' else r.string()
        if default not in tuple(ALPHABET):
            raise ValueError('invalid suffix')
    rows = []
    for _ in range(size):
        x, count = r.string(), r.gamma()
        if structured:
            chosen = default if r.bit() == '0' else r.string()
            if chosen not in tuple(ALPHABET):
                raise ValueError('invalid override')
        reports = []
        for i in range(count):
            if r.bit() == '1':
                j = i-r.gamma()
                if j < 0 or reports[j][1] is not None:
                    raise ValueError('invalid origin')
                reports.append((reports[j][0], j))
            elif not structured:
                index = int(r.take(5), 2)
                if index >= len(ALPHABET):
                    raise ValueError('invalid literal')
                reports.append((ALPHABET[index], None))
            else:
                spelling = chosen if r.bit() == '0' else others(chosen)[int(r.take(4), 2)]
                reports.append((spelling, None))
        rows.append((x, reports))
    if r.i != len(bits):
        raise ValueError('trailing bits')
    return rows


def choose(rows):
    options = [INCUMBENT, *sorted({v for _, rs in rows for v, _ in rs} - {INCUMBENT})]
    def cost(rule):
        return (len(encode(rows, rule)[0]), rule != INCUMBENT,
                sum(local(reports, rule) != rule for _, reports in rows))
    return min(options, key=cost)


def invented(n, positives, negatives, copies):
    return [(f'stem{i}', [('i', None)]*positives + [('u', None)]*negatives + [('i', 0)]*copies)
            for i in range(n)]


def sweep():
    counts = Counter()
    for n, positives, negatives, copies in product(range(1, 7), range(1, 7), range(4), (0, 3)):
        rows = invented(n, positives, negatives, copies)
        gain = 4 * (positives-negatives)
        predicted = 'i' if n * max(-11, min(11, gain)) > 11 else 'u'
        actual = choose(rows)
        if predicted != actual or (local(rows[0][1], 'u') == 'i') != (gain > 11):
            raise ValueError('switch prediction failed')
        counts['streams'] += 1
        counts['promoted'] += int(actual == 'i')
        for rule in (None, 'u', 'i'):
            bits, pieces = encode(rows, rule)
            if decode(bits) != rows or sum(pieces.values()) != len(bits):
                raise ValueError('evidence reconstruction or accounting failed')
            counts['round_trips'] += 1
            if rule is None:
                continue
            # Exhaust assignments. Other suffixes never help: both reports disagree.
            def cost(ending):
                return 11 * (ending != rule) + 4 * (negatives if ending == 'i' else positives)
            optimum = min(sum(map(cost, assignment)) for assignment in product('iu', repeat=n))
            observed = pieces['exception_bits'] + pieces['literal_bits'] - n * (positives+negatives)
            if observed != optimum:
                raise ValueError('assignment not minimal')
            counts['assignment_checks'] += 1
    rows = invented(3, 1, 0, 0)
    winner = choose(rows)
    counts['shared_saving'] = len(encode(rows, 'u')[0])-len(encode(rows, winner)[0])
    counts['wrong_on_next_regular'] = int(winner != INCUMBENT)
    next_word = [('new', [('u', None)])]
    counts['next_regular_excess_bits'] = (len(encode(next_word, winner)[0]) - _slen(winner)
                                          - len(encode(next_word, INCUMBENT)[0]))
    counts['literal_stream_bits'] = len(encode(rows, None)[0])
    counts['winning_stream_bits'] = len(encode(rows, winner)[0])
    counts['one_word_repeats_promote'] = int(choose(invented(1, 12, 0, 0)) != INCUMBENT)
    counts['copies_create_exception'] = int(local(invented(1, 1, 0, 12)[0][1], INCUMBENT) != INCUMBENT)
    if (counts['shared_saving'], counts['wrong_on_next_regular'], counts['next_regular_excess_bits'],
        counts['one_word_repeats_promote'], counts['copies_create_exception']) != (1, 1, 4, 0, 0):
        raise ValueError('failed counterexample')
    for a, b in product(range(-4, 5), repeat=2):
        mixed = [(str(i), [('i', None)]*(5+d) + [('u', None)]*5) for i, d in enumerate((a, b))]
        savings = sum(max(-11, min(11, 4*d)) for d in (a, b))
        if (choose(mixed) == 'i') != (savings > 11):
            raise ValueError('mixed word threshold')
        counts['mixed_checks'] += 1
    return counts
