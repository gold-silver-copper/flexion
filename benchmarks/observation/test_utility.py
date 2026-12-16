from collections import Counter, defaultdict
import unittest

import utility
import evidence_code


class Decision(unittest.TestCase):
    def choice(self, t):
        # Trust wins on three targets; ignore wins on the other two.
        # The per-report ceiling cannot select a different route per cell.
        a, b = ('right', 'wrong') if t <= 3 else ('wrong', 'right')
        ranks = dict(trust=[a], ignore=[b], badge=[a, b], noisy=['right', 'wrong'])
        return utility.lab.Choice(ranks, {}, .5)

    def test_rule_can_beat_literal_and_still_predict_wrong(self):
        rows = evidence_code.invented(5, 1, 0, 0)
        winner = evidence_code.choose(rows)
        bits, _ = evidence_code.encode(rows, winner)
        literal, _ = evidence_code.encode(rows, None)
        self.assertEqual(evidence_code.decode(bits), rows)
        self.assertEqual(len(literal)-len(bits), 3)
        self.assertNotEqual('next' + winner, 'nextu')

    def test_ceiling_is_not_cell_oracle(self):
        answers = {t: self.choice(t) for t in range(1, 6)}
        info = utility.block('x', (['a'], 'b'), True, answers)
        totals = Counter()
        records = utility.grade_one(info, [['right']] * 7, True, True, True, 3, totals,
                                    defaultdict(Counter), defaultdict(Counter))
        self.assertEqual(len(records), 10)
        self.assertEqual(totals['ceiling'], 3)
        self.assertEqual(totals['clean'], 1)
        self.assertTrue(all(r['arms']['validity'] == r['arms']['trust'] for r in records))
        self.assertTrue(all(all(r['arms']['noisy']) for r in records))

    def test_same_decision_shared_between_targets(self):
        answers = {t: self.choice(t) for t in range(1, 6)}
        answers[1].validity -= 1e-12
        action = utility.decide(answers)
        self.assertTrue(all(r['validity'] == r['ignore'] for r in action.values()))
        answers[1].rankings['noisy'].pop()
        with self.assertRaises(ValueError):
            utility.decide(answers)

    def test_better_forecast_can_make_a_worse_decision(self):
        # Two equally common reports. P is false and both routes agree.
        # Q is true and only trust wins. High and low badges have weights
        # (1,3) on P, (3,1) on Q. The improved forecast ignores Q twice.
        def risks(forecasts):
            brier = mistakes = 0
            for p, valid, weight in zip(forecasts, (0, 0, 1, 1), (1, 3, 3, 1), strict=True):
                brier += weight * (p-valid)**2
                mistakes += weight * (valid and p < .5)
            return brier, mistakes
        old = risks([.75, .25, .75, .25])
        new = risks([.05, .05, .45, .3])
        self.assertLess(new[0], old[0])
        self.assertGreater(new[1], old[1])
