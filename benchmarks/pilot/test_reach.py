import unittest

from clues import expand
from reach import diagnose, reliability


class Repairability(unittest.TestCase):
    def test_reliability_excludes_fallback_and_keeps_perfect_mass(self):
        row = reliability([(None, True), (1, False), (0.5, True)])
        self.assertEqual(row['n'], 2)
        self.assertEqual(row['fallback_hits'], 1)
        self.assertEqual(row['mass'], 0.75)
        self.assertEqual(row['brier'], 0.625)
        self.assertEqual(row['ece'], 0.75)
        self.assertNotIn('mass', reliability([(None, False)]))
        with self.assertRaises(ValueError):
            reliability([(float('nan'), False)])

    def test_rescue_is_not_always_reranking(self):
        table = {x: [[x]] + [[x + str(i)] for i in range(6)] for x in 'abcd'}
        inputs, gold = expand(table, list(table))
        answers, mass, lower = [], [], []
        for k, accepted in enumerate(gold):
            x = inputs[k*6][0]
            answers.append(accepted[0] if x == 'a' else 'other')
            answers.extend([accepted[0] if x in 'bc' else 'other'] * 5)
            mass.extend([None if x == 'd' else 0.8] + [1.0]*5)
            lower.append(accepted if x == 'b' else [])
        result = dict(flexion=dict(answers=answers, top_mass=mass, bare_alternatives=lower),
                      suffix=dict(answers=['other']*len(inputs)))
        report = diagnose(inputs, gold, result)
        groups = report['groups']
        self.assertEqual(groups['low']['gap'], 6)
        self.assertEqual(groups['all']['breakable'], 6)
        self.assertEqual(groups['lower']['rescued'], 6)
        self.assertEqual(groups['all']['rescued_different'], 12)
        self.assertEqual(groups['all']['new'], 6)
        lower[-1] = ['unexpected']
        with self.assertRaises(ValueError):
            diagnose(inputs, gold, result)
