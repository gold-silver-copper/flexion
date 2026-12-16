import unittest
import unicodedata

import construct
import challenges


class Construction(unittest.TestCase):
    def test_invented_contract_and_target_firewall(self):
        self.assertGreaterEqual(challenges.check(), 12)
        for name, train, x, t, clue, gold in challenges.cases():
            for arm, build in construct.GENERATORS.items():
                with self.subTest(case=name, arm=arm):
                    model = build(train)
                    answers = model.propose(x, t, clue)
                    self.assertLessEqual(len(answers), 3)
                    self.assertEqual(answers, construct.unique(answers))
                    self.assertEqual(answers, model.propose(x, t, clue))
                    for item in answers:
                        self.assertTrue(unicodedata.is_normalized('NFC', item))
                    with self.assertRaises(ValueError):
                        model.propose(x, t, (t, 'forbidden'))
                    with self.assertRaises(ValueError):
                        model.score(x, t, (t, 'forbidden'), 'arbitrary')
                    self.assertEqual(model.score(x, t, clue, 'à'), model.score(x, t, clue, 'a\u0300'))

    def test_gap_is_not_a_bare_fallback(self):
        votes = dict(bare=['a'], given=[], citation=['b'], source=['b'], copy=['c'])
        result = construct.inventories(votes, ['a', 'b', 'c'], {}, True)
        self.assertFalse(result['grammar3'])
        self.assertEqual(result['simple'], ['b', 'c'])

    def test_new_spelling_is_not_new_reach(self):
        self.assertEqual(construct.outcomes(['x', 'c'], {'a', 'c'}, ['a']), (False, True, 1, 2))
        self.assertEqual(construct.outcomes([], {'a'}, ['a']), (False, False, 0, 0))

    def test_one_family_or_one_language_is_not_replication(self):
        pairs = construct.paired([False] * 480, [True] * 6 + [False] * 474, 6)
        self.assertEqual(pairs['net_without_best'], 0)
        tracks = {n: {'supplied': {k: {'reach_vs_grammar3': dict(
            points=2 if lang == 'french' else 0, ci=[1, 3], net_without_best=1)}
            for k in construct.GENERATORS}} for lang, names in construct.TRACKS.items() for n in names}
        self.assertFalse(any(v['advance'] for v in construct.gates(tracks).values()))
