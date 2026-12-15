import unittest

from polish import P, U, agreement, arms, differences, edit


class PolishTransfer(unittest.TestCase):
    def test_changes_forms_without_changing_citations(self):
        teaching = {U: ['a', 'b', 'c'], P: ['b', 'd', 'c']}
        sources = {name: {x: [[x], [x + name]] for x in keys} for name, keys in teaching.items()}
        original, left, right, final = arms(sources, teaching, 2)
        self.assertEqual(list(dict(left)), ['b', 'c'])
        self.assertEqual(list(dict(right)), ['b', 'c'])
        self.assertNotEqual(left, right)
        self.assertNotEqual(original, left)
        self.assertNotEqual(right, final)
        self.assertEqual(sum(agreement(left, right)['any_match']), 0)
        with self.assertRaises(ValueError):
            arms(sources, teaching, 3)
        with self.assertRaises(ValueError):
            agreement(original, right)

    def test_net_is_additive_even_when_decisions_reverse(self):
        miss, hit = [False] * 6, [True] * 6
        changes = differences([miss, hit, miss, hit])
        self.assertEqual([d['points'] for d in changes], [100, -100, 100, 100])

    def test_context_does_not_change_the_replacement(self):
        self.assertEqual(edit('ałę', 'ałi', 2), ('ał', 'ę', 'i'))
        self.assertEqual(edit('ałę', 'ałi', 0), ('', 'ę', 'i'))
