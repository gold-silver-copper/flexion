from copy import deepcopy
import unittest

import reliability as lab
from worlds import teach


class Channel(unittest.TestCase):
    def test_credible_false_and_unsupported_truth(self):
        train = [(cells[0][0], cells) for cells in teach()]
        model = lab.joins.Model(train)
        inventory = lab.support(model, 'dar', 1)
        self.assertIn('dari', inventory)
        self.assertIn('daru', inventory)
        self.assertNotIn('daro', inventory)
        true, false = lab.reports('dar', inventory, ['daro', 'dari'])
        self.assertEqual(true, 'daro')
        self.assertEqual(false, 'daru')
        self.assertEqual(lab.reports('dar', inventory, inventory)[1], 'darz')
        self.assertEqual(lab.menu('dar', [], 'dar'), ['dar', 'darz'])

    def test_no_implicit_gap_as_spelling(self):
        train = [('abc', [['abc'], ['abc'], ['a']] + [['abc']] * 4)]
        model = lab.noisy.Model(train)
        dist, _, residual = model.infer('bc', 1, 2, [], ['bc', 'q'])
        self.assertNotIn('', dist)
        self.assertAlmostEqual(sum(dist.values()) + residual, 1)

    def test_counterfactual_panel_and_lineage_trap(self):
        train = [(cells[0][0], cells) for cells in teach()]
        model = lab.noisy.Model(train)
        panel = ['darun', 'darin', 'daron']
        answers = []
        for observation in ('dari', 'daru'):
            dist, _, _ = model.infer('dar', 1, 2, [(observation, .75, 'a')], ['dari', 'daru'])
            answers.append(max(panel, key=lambda y: dist.get(y, 0)))
        self.assertEqual(answers, ['darin', 'darun'])
        # Same public input under two truths: one credible false report defeats
        # trust; one genuine exception defeats unconditional rejection.
        self.assertEqual(sum(answers[0] == gold for gold in panel[:2]), 1)
        self.assertEqual(sum(answers[1] == gold for gold in panel[:2]), 1)
        novel = [('daro', .75, 'copy')] * 5
        menu = ['dari', 'daro', 'daru']
        shared = model.infer('dar', 1, 2, novel, menu)
        independent = model.infer('dar', 1, 2, [(z, p, str(i)) for i, (z, p, _) in enumerate(novel)], menu)
        self.assertEqual(shared, model.infer('dar', 1, 2, novel[:1], menu))
        self.assertNotEqual(shared[0], independent[0])

    def test_paired_weights_and_disagreement_trap(self):
        no, yes = (False,) * 3, (True,) * 3
        blocks = [[dict(valid=v, high=h, linked=v, arms=dict(
            badge=no, trust=no, ignore=no, noisy=yes if f == 0 and v and h else no))
            for v, h in lab.paired.CONDITIONS for _ in range(60)] for f in range(80)]
        slices = lab.paired.grade(blocks)['slices']
        row = slices['weighted']
        self.assertEqual(row['denominators']['triples_weight'], 38400)
        self.assertEqual(row['paired']['arms']['noisy']['triple']['net'], 180)
        self.assertEqual(row['paired']['arms']['noisy']['unique']['fix'], 90)
        self.assertEqual(row['noisy_vs_badge']['net_without_best'], 0)
        self.assertIsNone(slices['linked_false']['noisy_vs_badge']['point'])
        bad = deepcopy(blocks)
        bad[0][0]['arms']['noisy'] = (True, True, False)
        with self.assertRaises(ValueError):
            lab.paired.grade(bad)

    def test_loss_on_clean_data_blocks_promotion(self):
        track = dict(linked_false_families=2, brier=dict(weighted_noisy=.10, weighted_badge=.1875), slices={
            'weighted': dict(noisy_vs_badge=dict(point=2, lower=1, net_without_best=1),
                             paired=dict(arms=dict(noisy=dict(unique=dict(net=4))))),
            'linked_false': dict(noisy_vs_badge=dict(point=1, net_without_best=1)),
            'clean': dict(paired=dict(arms=dict(noisy=dict(unique=dict(loss=0)))))})
        rows = {n: deepcopy(track) for names in lab.TRACKS.values() for n in names}
        self.assertTrue(lab.decide(rows)['advance'])
        single = {k: dict(v, linked_false_families=1) for k, v in rows.items()}
        self.assertFalse(lab.decide(single)['advance'])
        rows['PoliMorf']['slices']['clean']['paired']['arms']['noisy']['unique']['loss'] = 1
        self.assertFalse(lab.decide(rows)['advance'])
