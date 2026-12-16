import unittest

from ablate import masks, contrast
from construct import cases
from joins import Model


class Transfer(unittest.TestCase):
    def test_only_third_tier_can_change(self):
        for c in range(4):
            for e in range(4):
                for t in range(4):
                    a, b, third, d = masks(c, e, t, 'original')
                    self.assertEqual(third, t)
                    self.assertEqual((a, b, d), (c & e & t, c & e, c))
                    for name in ('delete', 'any_link', 'same_witness'):
                        i, j, _, k = masks(c, e, t, name)
                        self.assertEqual((i, j, k), (a, b, d))
        self.assertEqual(masks(0, 1, 2, 'any_link')[2], 2)
        self.assertEqual(masks(0, 1, 2, 'same_witness')[2], 0)
        self.assertEqual(masks(0, 0, 2, 'any_link')[2], 0)
        self.assertEqual(masks(0, 3, 2, 'same_witness')[2], 2)

    def test_counterfactuals_on_actual_generator(self):
        for _, train, x, t, clue, _ in cases():
            if clue:
                model = Model(train)
                contrast(model, x, t, clue)
                contrast(model, x, t, (clue[0], train[0][1][clue[0]][0]))
