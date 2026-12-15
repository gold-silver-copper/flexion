import unittest

from calibration import compare


class Calibration(unittest.TestCase):
    def test_brier_counts_the_top_event_and_excludes_gaps(self):
        pairs = [(('wrong', 1), ('right', 1))] * 5 + [(None, None)]
        inputs = [('right', i, []) for i in range(1, 7)]
        result = compare(pairs, [['right']]*6, inputs, 1)
        self.assertEqual(result['raw']['gaps'], 1)
        self.assertEqual(result['raw']['n'], 5)
        self.assertEqual(result['change']['fix'], 5)
        self.assertEqual(result['ci'], [1, 1])
        self.assertEqual(result['reduction'], 1)
        with self.assertRaises(ValueError):
            compare(pairs, [['right']]*6, inputs, 0)

    def test_a_confidence_change_can_hurt_without_changing_rank(self):
        pairs = [(('wrong', 0.5), ('wrong', 1))] * 6
        inputs = [('base', i, []) for i in range(1, 7)]
        result = compare(pairs, [['right']]*6, inputs, 0)
        self.assertEqual(result['reduction'], -0.75)
        self.assertEqual(result['change']['loss'], 0)
        pairs[0] = (None, ('wrong', 1))
        with self.assertRaises(ValueError):
            compare(pairs, [['right']]*6, inputs, 0)
