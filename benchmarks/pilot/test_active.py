import unittest

from active import SLOTS, edit, evaluate, folds, improvement, information, legal


class ActiveClues(unittest.TestCase):
    def test_recurring_classes_and_family_pooling(self):
        rows = []
        for i, x in enumerate('abcd'):
            cells = [[x]] + [[x + ('u' if i < 2 else 'o')] if j in (2, 4) else [x] for j in SLOTS]
            rows.append((x, cells))
        picks = information(rows, dict(zip('abcd', range(4))))
        self.assertEqual(picks[2], 4)
        self.assertEqual(picks[4], 2)
        self.assertEqual(picks[1], 0)
        pooled = information(rows, dict(zip('abcd', [0, 0, 1, 1])))
        self.assertEqual(pooled[2], 0)
        self.assertEqual(edit('ąbc', 'ądc'), (True, 1, 'b', 'd'))

    def test_folds_hold_whole_families_once(self):
        roots = dict(zip('abcdef', [0, 1, 2, 1, 3, 0]))
        excluded = []
        for fit, held in folds(list(roots), roots):
            self.assertFalse({roots[x] for x in fit} & {roots[x] for x in held})
            self.assertCountEqual(fit + held, list(roots))
            excluded.extend(held)
        self.assertCountEqual(excluded, list(roots))

    def test_local_utility_breaks_global_tie_and_penalizes_losses(self):
        def row(x, winner):
            return x, 1, {i: i in (0, winner) for i in [0, *legal(1)]}, set()
        choose, target_only = improvement([row('xaa', 3), row('xbb', 2)])
        self.assertEqual(target_only[1], 2)
        self.assertTrue(all(target_only[t] != t for t in SLOTS))
        self.assertEqual(choose('yaa', 1), 3)
        self.assertEqual(choose('ycc', 1), 2)

    def test_expected_uniform_and_mandatory_oracle(self):
        plan, observations = [], []
        for t in SLOTS:
            clue = legal(t)[0]
            plan.append(('x', t, dict(fixed=clue, information=0, improvement=clue, target_only=legal(t)[1])))
            hits = {i: i == clue and t != 1 for i in legal(t)}
            hits[0] = t == 1
            observations.append(('x', t, hits, {clue}))
        report = evaluate(plan, observations)
        self.assertEqual(report['uniform']['correct'], 1)
        self.assertEqual(report['uniform']['changes']['loss'], 1)
        self.assertEqual(report['oracle']['correct'], 5)
        self.assertEqual(report['fixed']['distinct_requests'], 2)
        self.assertEqual(report['fixed']['perfect'], 0)
        contrast = report['improvement']['versus']['target_only']
        self.assertEqual(contrast['changed_requests'], 6)
        self.assertEqual(contrast['fixes'], 5)
        self.assertEqual(contrast['net_without_best'], 0)
        self.assertEqual(report['information']['correct'], 1)
        self.assertAlmostEqual(report['improvement']['versus']['information']['points'], 400/6)
        with self.assertRaises(ValueError):
            evaluate(plan, observations[::-1])
