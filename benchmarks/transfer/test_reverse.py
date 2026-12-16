import itertools
import unittest

from reverse import ARMS, preference, tally
from glossary import Incidence, Inverted, Session, recover
from relation import equation


def entry(x, first, *second):
    return x, [[x], [first], list(second)] + [[x] for _ in range(4)]


class Reverse(unittest.TestCase):
    def test_cancellation_is_injective_for_a_fixed_citation(self):
        words = [''.join(v) for n in range(1, 5) for v in itertools.product('āb', repeat=n)]
        for x, y in itertools.product(words, repeat=2):
            self.assertEqual(recover(x, equation(x, y)), y)

    def check(self, rows, steps):
        for build in (Inverted, Incidence):
            app = Session(build(rows), len(rows))
            evidence = []

            def scan():
                return sum(1 << i for i, (_, cells) in enumerate(rows)
                           if all(y in cells[t] for t, y in evidence))

            for op, fact, expected, conflicts in steps:
                if op == 'undo':
                    self.assertTrue(app.undo())
                    evidence.pop()
                    self.assertEqual(scan(), expected)
                else:
                    before = scan()
                    alternatives = {y for i, (_, cells) in enumerate(rows) if before & (1 << i)
                                    for y in cells[fact[0]]}
                    observed = getattr(app, op)(*fact)
                    evidence.append(fact)
                    self.assertEqual(scan(), expected)
                    self.assertEqual(observed, (expected, set(conflicts)))
                    if not expected:
                        self.assertEqual(set(conflicts), alternatives)
                    if op == 'preview':
                        evidence.pop()
                self.assertEqual(app.history[-1], scan())
                self.assertEqual(len(app.history), len(evidence) + 1)

    def test_shared_plural(self):
        rows = [entry('dava', 'dava', 'daven'), entry('davu', 'davu', 'daven'),
                entry('meka', 'meka', 'meken')]
        self.check(rows, [('confirm', (2, 'daven'), 3, []),
                          ('preview', (1, 'davu'), 2, []),
                          ('confirm', (1, 'davu'), 2, []),
                          ('confirm', (1, 'davu'), 2, []),
                          ('undo', None, 2, []), ('undo', None, 3, [])])

    def test_conflict_and_variant(self):
        self.check([entry('sela', 'selat', 'selin'), entry('selu', 'selat', 'selun')], [
            ('confirm', (1, 'selat'), 3, []),
            ('preview', (2, 'selon'), 0, ['selin', 'selun']),
            ('confirm', (2, 'selon'), 0, ['selin', 'selun']),
            ('undo', None, 3, []), ('confirm', (2, 'selin'), 1, [])])
        self.check([entry('aa', 'á', 'a', 'ab'), entry('aa', 'á', 'ab', 'c')], [
            ('preview', (2, 'ab'), 3, []), ('confirm', (2, 'c'), 2, []),
            ('preview', (2, 'a'), 0, ['ab', 'c'])])

    def test_numeric_scores_cannot_decide_hard_membership(self):
        for name, build in ARMS.items():
            with self.subTest(arm=name):
                model = build([entry('d', 'd', 'd')])
                self.assertEqual(len({model.score(x, 1, None, y) for x in 'ab' for y in 'ce'}), 1)

    def test_offsets_do_not_change_within_row_preferences(self):
        self.assertEqual(preference([1, 3, 3]), [0, 3, 3])
        self.assertEqual(tally([[3, 2], [1, 4]]), tally([[3, 2], [11, 14]]))
        self.assertEqual(tally([[3, 2], [11, 14]])['unique_top'], 2)
        self.assertEqual(tally([[0, 0], [0, 0]])['tied_top'], 2)
        self.assertEqual(tally([[0, 1], [1, 0]])['excluded'], 2)
