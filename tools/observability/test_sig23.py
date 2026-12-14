import unittest

from sig23 import controls, metrics, path_metrics
from sig23_compare import effects, estimate


class CandidateTests(unittest.TestCase):
    def setUp(self):
        self.row = dict(key='x', gold='xb', answer='xa', pre_repair='xa', incumbent='xa',
                        loss='alternative', beams=[[['xa', 8]], [['xb', 9]]], flat=['xa'],
                        candidates={'xa': dict(forced=[5, 0], repaired='xa'),
                                    'xb': dict(forced=[6, 2], repaired='xb'),
                                    'xc': dict(forced=[8, 4], repaired='xd')})

    def choices(self):
        r = self.row
        return dict(controls(r['beams'], r['incumbent'], r['pre_repair'], r['candidates']))

    def test_ties_abstain_and_judges_cannot_see_labels(self):
        before = self.choices()
        self.assertEqual(before['winners_rank'], 'xa')
        self.assertEqual(before['winners_forced'], 'xb')
        self.assertEqual(before['union_forced'], 'xc')
        self.row['gold'] = 'other'
        self.assertEqual(before, self.choices())
        self.row['candidates']['xa']['forced'] = [5, 'unknown']
        self.assertEqual(self.choices()['union_forced'], 'xa')

    def test_path_wins_are_directional_but_not_double_counted(self):
        self.row.update(loss='reachable', gold='absent')
        rows = [dict(self.row, maximum=s) for s in ([9, 10], [8, 8], ['capped', 'no_path'])]
        rows[0]['pruning'] = [dict(step=2, length=4), dict(step=5, length=4)]
        rows.append(dict(self.row, maximum=[8, 10], beams=[[], []]))
        self.assertEqual(path_metrics(rows), dict(absent_rows=4, winning_rows=1, win=2,
                         tie=1, deficit=1, capped=1, no_path=1, no_competitor=2,
                         first_half=1, after_end=1))

    def test_grouped_effects_keep_every_question(self):
        stats, keys = effects([('x', 'b', 'a', 'a'), ('x', 'a', 'b', 'a'), ('y', None, 'a', 'a')])
        self.assertEqual((stats['fix'], stats['break'], stats['rows']), (2, 1, 3))
        self.assertEqual(keys, [(0, 2), (1, 1)])
        groups = {'heb': keys, 'heb_unvoc': [(0, 1)], 'eng': [(0, 2)]}
        result = estimate(groups, 100)
        self.assertEqual(result, estimate(groups, 100))
        self.assertAlmostEqual(result['macro'], 100/9, places=3)
        self.assertEqual(result['without'], 0)

    def test_repair_is_applied_to_each_control(self):
        self.row.update(gold='xd', loss='unknown')
        m = metrics([self.row])
        self.assertEqual(m['union'], 0)
        self.assertEqual(m['union_fixed_repair'], 1)
        self.assertEqual(m['union_forced_fixes'], 1)
        del self.row['candidates']['xa']
        with self.assertRaises(ValueError):
            metrics([self.row])


if __name__ == '__main__':
    unittest.main()
