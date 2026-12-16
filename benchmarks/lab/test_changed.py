import unittest

import changed
import construct
from influence import report


class Toy:
    def __init__(self, a, b):
        self.lists = (a, b)
        self.calls = []

    def propose(self, x, t, clue):
        self.calls.append(('list', clue))
        return self.lists[clue is not None]

    def score(self, x, t, clue, y):
        self.calls.append(('score', clue, y))
        order = self.lists[clue is not None]
        return (10 - order.index(y),) if y in order else (-len(y),)


class Changed(unittest.TestCase):
    def test_empty_and_cross_score(self):
        for a, b in [([], []), (['a'], []), ([], ['a']), (['x', 'y'], ['y', 'z'])]:
            m = Toy(a, b)
            result = report(m, 'ka', 4, 1, 'ka')
            self.assertEqual(len(set(m.calls)), 2 + 2 * len(set(a + b)))
            self.assertEqual(len(m.calls), len(set(m.calls)))
            changed.verify(result, m, 'ka', 4, (1, 'ka'))
            result['top_changed'] = not result['top_changed']
            with self.assertRaises(ValueError):
                changed.verify(result, m, 'ka', 4, (1, 'ka'))
        result = report(m, 'ka', 4, 1, 'ka')
        result['moves']['x']['with_score'] = (0,)
        with self.assertRaises(ValueError):
            changed.verify(result, m, 'ka', 4, (1, 'ka'))

    def test_errors_without_inference(self):
        m = Toy([], [])
        for x, t, s, z, expected in [
            ('ka', 2, 2, 'kaz', dict(kind='ClueSlotIsTarget', slot=2)),
            ('ka', 7, 2, 'kaz', dict(kind='SlotOutOfRange', field='target', value=7)),
            ('ka', 4, 0, 'ka', dict(kind='SlotOutOfRange', field='clue', value=0)),
            ('', 4, 1, 'ka', dict(kind='EmptySpelling', field='citation')),
            ('ka', 4, 1, '', dict(kind='EmptySpelling', field='clue')),
        ]:
            self.assertEqual(report(m, x, t, s, z), {'error': expected})
        self.assertFalse(m.calls)

    def test_harmony_and_identity(self):
        train = [(x, [[x], [x], [x], [x+a], [x], [x+b], [x]])
                 for x, a, b in [('daro', 'ok', 'ul'), ('mutu', 'ok', 'ul'),
                                 ('peli', 'ek', 'il'), ('seme', 'ek', 'il')]]
        for name, build in construct.GENERATORS.items():
            model = build(train)
            for z in ('tumbiil', 'tumbiul', 'zzz'):
                result = report(model, 'tumbi', 3, 5, z)
                changed.verify(result, build(train), 'tumbi', 3, (5, z))
            result = report(model, 'ka', 4, 1, 'ka')
            changed.verify(result, build(train), 'ka', 4, (1, 'ka'))
