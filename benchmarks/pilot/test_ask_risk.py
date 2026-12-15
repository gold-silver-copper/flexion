import unittest

from ask_risk import SLOTS, TASKS, allocate, audit
from one_question import OPTIONS


class Risk(unittest.TestCase):
    def test_quota_and_clustered_uniform_expectation(self):
        roster = 'abcd'
        lookup = {x: {ts: OPTIONS[ts][0] for ts in TASKS} for x in roster}
        signals = {(x, t): (0.5 if x == 'b' else 1, x == 'c') for x in roster for t in SLOTS}
        plans, ties = allocate(lookup, signals)
        self.assertEqual(ties['confidence-25'], 0)
        self.assertEqual(ties['confidence-50'], len(TASKS))
        rows = [(x, t, {i: bool(i) or x != 'b' for i in [0, *SLOTS] if i != t}, set())
                for x in roster for t in SLOTS]
        report = audit(plans, rows, ties)
        for label in ('confidence-25', 'disagreement-25', 'confidence', 'disagreement'):
            self.assertEqual(report[label]['attempts'], len(TASKS))
        self.assertEqual(report['uniform-25']['perfect'], 65)
        self.assertEqual(report['disagreement-25']['perfect'], 60)
        self.assertEqual(report['confidence-25']['perfect'], 80)
        change = report['confidence-25']['versus']['uniform']
        self.assertEqual(change['points'], 18.75)
        self.assertEqual(change['net_without_best'], 0)

    def test_common_tie_break_and_abstention(self):
        roster = 'abcd'
        lookup = {x: {ts: OPTIONS[ts][0] for ts in TASKS} for x in roster}
        signals = {(x, t): (0.9, False) for x in roster for t in SLOTS}
        plans, ties = allocate(lookup, signals)
        self.assertEqual(ties['confidence-25'], len(TASKS))
        for _, choices in plans:
            self.assertEqual(choices['disagreement-50'], choices['confidence-50'])
            self.assertEqual(choices['confidence'], choices['bare'])
            self.assertEqual(choices['disagreement'], choices['bare'])
        with self.assertRaises(ValueError):
            allocate({'a': lookup['a']}, signals)
