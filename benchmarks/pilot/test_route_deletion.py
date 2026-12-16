import unittest

from route_deletion import ARMS, FULL, check_restriction, grade, restrict, winners
from routes import Pool


class RouteDeletion(unittest.TestCase):
    def test_deleted_routes_never_enter_counts_or_proposals(self):
        raw = dict(given=['a', 'b'], bare=['c'], citation=['d'], source=['e'], copy=['f'])
        pool = Pool()
        pool.observe(1, 2, restrict('none/none', raw), ['a'])
        self.assertEqual(pool.bin_counts(), dict(signature_bins=1, conditional_bins=1))
        for arm, enabled in ARMS.items():
            reduced = restrict(arm, raw)
            self.assertEqual({k for k, v in reduced.items() if v}, set(enabled))
        self.assertEqual(pool.rank(1, 2, restrict('none/none', raw)), ['f'])
        self.assertEqual(restrict('first-only', raw)['given'], ['a'])
        self.assertEqual(restrict(FULL, raw), raw)
        self.assertEqual(winners(raw), ['a', 'c', 'd', 'e', 'f'])
        self.assertEqual(winners(dict(raw, copy=['e']))[0], 'e')

    def test_judge_preserves_lower_votes_across_questions(self):
        def votes(x, y, lower):
            return dict(given=['discard', x] if lower else [x], bare=[], citation=[x], source=[y], copy=[])

        full, judge = Pool(), Pool(('citation', 'source'))
        for pool in (full, judge):
            pool.observe(1, 2, votes('a', 'b', True), {'a'})
            pool.observe(1, 2, votes('c', 'd', False), {'d'})
        self.assertEqual(judge.bin_counts()['signature_bins'], 3)
        self.assertEqual(full.bin_counts()['signature_bins'], 4)
        for lower, expected in [(True, ['x', 'y']), (False, ['y', 'x'])]:
            query = votes('x', 'y', lower)
            ranked = judge.rank(1, 2, query)
            self.assertEqual(ranked, expected)
            check_restriction(full.rank(1, 2, query), ranked, ['x', 'y'])
        with self.assertRaises(ValueError):
            check_restriction(['a', 'b'], ['b', 'a'], ['a', 'b'])
        with self.assertRaises(ValueError):
            check_restriction(['a', 'b'], ['a'], ['a', 'b'])

    def test_distinct_equivalences_and_loss_mechanisms(self):
        def compare(after):
            return grade(['a', 'b'], after, {'a', 'c'})
        self.assertEqual(compare(['a'])['list_changed'], 1)
        self.assertEqual(compare(['a'])['winner_changed'], 0)
        self.assertEqual(compare(['c'])['winner_changed'], 1)
        self.assertEqual(compare(['c'])['losses'], 0)
        self.assertEqual(compare([])['lost_coverage'], 1)
        self.assertEqual(compare(['b', 'c'])['lost_rank'], 1)
        self.assertEqual(compare(['b', 'c'])['old_winner_retained_on_loss'], 0)
        self.assertEqual(compare(['b', 'a'])['old_winner_retained_on_loss'], 1)
