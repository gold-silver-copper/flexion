import unittest

from clues import expand, summarize


class PrincipalParts(unittest.TestCase):
    def test_every_other_cell_once(self):
        table = {'x': [['x'], ['a'], ['a'], ['b'], ['c'], ['d'], ['e']]}
        inputs, gold = expand(table, ['x'])
        self.assertEqual(len(gold), 6)
        self.assertEqual(len(inputs), 36)
        for i in range(6):
            bare, *rest = inputs[6*i:6*i+6]
            self.assertEqual(bare, ('x', i+1, []))
            self.assertEqual(sorted(q[2][0][0] for q in rest), [j for j in range(1, 7) if j != i+1])
        # Copying fixes only the two matching trials; unequal clues lose
        # all five trials on a third target originally answered correctly.
        answers = [given[0][1] if given else 'b' for _, _, given in inputs]
        control = [forms[0] for forms in gold for _ in range(6)]
        report = summarize(inputs, gold, answers, control)
        self.assertEqual(report['equal_trials'], 2)
        self.assertEqual(report['groups']['suffix_only']['any_unequal_correct'], 0)
        self.assertEqual(report['groups']['suffix_only']['any_correct'], 2)
        changes = report['contributions']
        self.assertEqual(changes['equal']['fixes'], 2)
        self.assertEqual(changes['unequal']['losses'], 5)
        self.assertAlmostEqual(changes['all']['points'], -10)
        for bound in changes['all']['ci']:
            self.assertAlmostEqual(bound, -10)
        control[1] = 'changed'
        with self.assertRaises(ValueError):
            summarize(inputs, gold, answers, control)
