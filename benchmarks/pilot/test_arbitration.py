import unittest
from unittest.mock import patch

from arbitration import evaluate, fit, proposals


class Arbitration(unittest.TestCase):
    def test_one_family_cannot_supply_the_switch(self):
        rows = [(x, 1, 'rerank', 'wrong', 'ok') for x in 'abcd']
        table = {x: [[x], ['ok']] for x in 'abcd'}
        grouped = fit(rows, dict.fromkeys(table, 0), table)
        self.assertEqual(grouped['rerank']['wins'], 1)
        self.assertFalse(grouped['rerank']['switch'])
        separate = fit(rows, dict(zip(table, range(4))), table)
        self.assertTrue(separate['rerank']['switch'])
        self.assertFalse(separate['expand']['switch'])

    def test_opposite_effects_partition_and_recombine(self):
        table = {'x': [['x']] + [['ok']]*6}
        fake = dict(flexion=dict(answers=['bad', 'ok', 'ok', 'bad', 'ok', 'ok'],
                                 bare_alternatives=[['ok'], [], [], [], [], []]),
                    suffix=dict(answers=['ok', 'bad', 'ok', 'bad', 'ok', 'ok']))
        with patch('arbitration.predict', return_value=fake):
            rows = list(proposals(None, table, [], ['x']))
        decisions = {k: dict(switch=k == 'rerank') for k in ('global', 'rerank', 'expand')}
        result = evaluate(rows, decisions, table)
        self.assertEqual(result['actions'], {'agree': 4, 'expand': 1, 'rerank': 1})
        scores = result['scores']
        self.assertEqual(scores['global']['correct'], 4)
        self.assertEqual(scores['suffix']['correct'], 4)
        self.assertEqual(scores['split']['correct'], 5)
        self.assertEqual(scores['union']['correct'], 5)
        self.assertEqual(scores['split']['versus']['suffix']['net_without_best'], 0)
