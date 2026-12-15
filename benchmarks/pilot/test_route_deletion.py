import unittest

from route_deletion import ARMS, FULL, grade, restrict, winners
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
