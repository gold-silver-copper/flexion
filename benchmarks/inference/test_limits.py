import unittest
from fractions import Fraction as F
from itertools import product

from limits import ASK, PASS, catalogue, dependence, experiment, obstructions
from worlds import enforce, pairs


class Information(unittest.TestCase):
    def test_no_algorithm_can_separate_matching_views(self):
        cases = list(pairs())
        self.assertEqual(len(set(v for v, _, _ in cases)), 2)
        for permuted in (cases, cases[::-1]):
            enforce((v, 'darun') for v, _, _ in permuted)
            # Deliberately violate the boundary: one reads the hidden label,
            # the other knows the position in the fixture stream.
            leaking = [(v, g) for v, g, _ in permuted]
            positional = [(v, ('darin', 'darun')[i % 2]) for i, (v, _, _) in enumerate(permuted)]
            for records in (leaking, positional):
                with self.assertRaisesRegex(ValueError, 'indistinguishable'):
                    enforce(records)
        self.assertEqual(sum(y == g for (_, y), (_, g, _) in zip(leaking, permuted, strict=True)), 4)

    def test_non_pairwise_obstruction(self):
        sets = [{0, 1}, {1, 2}, {0, 2}]
        self.assertEqual(obstructions(sets), [(0, 1, 2)])
        self.assertEqual(experiment(sets, {})['forced'], '1/3')
        self.assertEqual(experiment(sets, {})['minimum'], None)
        self.assertEqual(experiment(sets, {'split': (0, 1, 1)})['minimum'], 1)
        self.assertEqual(experiment([{0, 1}, {1}], {})['minimum'], 0)

    def test_noisy_ask_by_exhausting_all_answer_policies(self):
        # 2 hidden readings, both reply directions, silence and skew priors.
        for p, q in product((1, 5, 9), (5, 8, 10)):
            rows = []
            for gold, prior in enumerate((p, 10-p)):
                for response, likelihood in ((gold, q), (1-gold, 10-q), (2, 5)):
                    if likelihood:
                        rows.append((gold, response, prior * likelihood))
            def cost(y, truth):
                return PASS if y == 2 else int(y != truth)
            stop = min(sum(w * cost(y, g) for g, _, w in rows) / F(150) for y in range(3))
            ask = ASK + min(sum(w * cost(rule[r], g) for g, r, w in rows) / F(150)
                            for rule in product(range(3), repeat=3))
            actual = experiment([{g} for g, _, _ in rows], {'ask': [r for _, r, _ in rows]},
                                [w for _, _, w in rows])
            self.assertEqual(F(actual['optimal']), min(stop, ask))

    def test_copies_silence_and_interaction(self):
        cells = catalogue()
        self.assertEqual(cells['xor']['minimum'], 2)
        self.assertEqual(cells['xor']['optimal'], '1/5')
        self.assertEqual(cells['branching']['minimum'], 3)
        self.assertEqual(cells['branching']['optimal'], '1/5')
        self.assertIsNone(cells['analogy_not_entailed']['minimum'])
        self.assertEqual(cells['no_separator']['optimal'], '1/3')
        self.assertEqual(cells['no_separator']['forced'], '1/2')
        self.assertEqual(cells['partial_reply']['optimal'], '4/15')
        self.assertEqual(cells['independent_report']['optimal'], '3/10')
        self.assertIsNone(cells['independent_report']['minimum'])
        self.assertEqual(dependence()['copy'], {'agree': '4/5', 'silent': 'impossible'})
        self.assertEqual(dependence()['independent'], {'agree': '16/17', 'silent': '1/2'})
