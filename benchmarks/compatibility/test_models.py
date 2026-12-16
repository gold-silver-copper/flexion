import itertools
import unittest

import experiment
import grade
import local_rank
import reference
import relation
from routes import Pool


def row(x, z, y):
    return x, [[x], [z], [y]] + [[x] for _ in range(4)]


class Models(unittest.TestCase):
    def test_equations_include_identity_no_span_and_alignment_ties(self):
        strings = [''.join(s) for n in range(1, 5) for s in itertools.product('aā', repeat=n)]
        for x, y in itertools.product(strings, repeat=2):
            self.assertEqual(relation.equation(x, y), reference.equation(x, y))

    def test_reference_counts_each_variant_on_the_same_witness(self):
        train = [row('aba', 'ab', 'cab'), row('baa', 'ba', 'baa')]
        train[0][1][2].append('ac')
        actual, check = relation.Model(train), reference.Reference(train)
        for x, z, y in itertools.product(('aba', 'baa', 'ab', 'abc', 'cab', 'ac'), repeat=3):
            for clue in (None, (1, z)):
                self.assertEqual(actual.score(x, 2, clue, y), check.score(x, 2, clue, y))
        with self.assertRaises(ValueError):
            actual.score('aba', 2, (2, 'ab'), 'cab')

    def test_noncopy_reversal(self):
        train = []
        for i in range(10):
            for source, target in [('p', 'r'), ('q', 's')]:
                x = 'aaa' + source + chr(97 + i) + 'ccc'
                train.append(row(x, source + x, target + x))
        x = 'aaazzzccc'
        for name, build in local_rank.ARMS.items():
            with self.subTest(arm=name):
                model = build(train)
                for source, target in [('p', 'r'), ('q', 's')]:
                    clue = (1, source + x)
                    good, bad = (target + x, ('s' if target == 'r' else 'r') + x)
                    self.assertGreater(model.score(x, 2, clue, good), model.score(x, 2, clue, bad))
                    self.assertEqual(local_rank.rank(model, x, 2, clue, [bad, good]), [good, bad])
                    self.assertEqual(local_rank.rank(model, x, 2, clue, []), [])
                    self.assertEqual(local_rank.rank(model, x, 2, clue, [bad]), [bad])
                    with self.assertRaises(ValueError):
                        local_rank.rank(model, x, 1, clue, [good])

    def test_medial_and_analogy_witnesses(self):
        train = [row('kabd', 'kibd', 'kebd'), row('labd', 'lubd', 'lobd')]
        model = local_rank.ARMS['transducer'](train)
        for z, y in [('zibd', 'zebd'), ('zubd', 'zobd')]:
            self.assertEqual(local_rank.rank(model, 'zabd', 2, (1, z), ['zebd', 'zobd'])[0], y)
        train = [row('mak', 'mek', 'mik'), row('tal', 'tol', 'tul')]
        model = local_rank.ARMS['analogy'](train)
        for z, y in [('pek', 'pik'), ('pok', 'puk')]:
            self.assertEqual(local_rank.rank(model, 'pak', 2, (1, z), ['pik', 'puk'])[0], y)

    def test_same_inventory_does_not_identify_a_request(self):
        answers = {(x, 1, 2): dict(simple=['b', 'a']) for x in ('x', 'y')}
        rows = [('x', 1, 2, ['a', 'b']), ('y', 1, 2, ['b', 'a'])]
        with self.assertRaises(ValueError):
            experiment.attach(answers, 'relation', rows[::-1])
        with self.assertRaises(ValueError):
            experiment.attach(answers, 'relation', rows[:1] * 2)
        experiment.attach(answers, 'relation', rows)
        self.assertEqual(answers['x', 1, 2]['relation'], ['a', 'b'])
        empty = relation.Model([])
        self.assertEqual(local_rank.rank(empty, 'x', 2, (1, 'z'), ['b', 'a']), ['b', 'a'])
        with self.assertRaises(ValueError):
            local_rank.rank(empty, 'x', 2, (1, 'z'), ['a', 'a'])

    def test_discarded_grammar_leader_does_not_promote_second_vote(self):
        pool = Pool(experiment.SIMPLE)
        votes = dict(given=['a', 'b'], bare=[], citation=['b'], source=['c'], copy=[])
        pool.observe(2, 1, votes, ['b'])
        pool.observe(2, 1, dict(votes, given=['b']), ['c'])
        self.assertEqual(pool.rank(2, 1, votes), ['b', 'c'])
        self.assertEqual(pool.rank(2, 1, dict(votes, given=['b'])), ['c', 'b'])

    def test_pairing_counts_distinct_questions_not_sibling_repetitions(self):
        table = {'x': [['x'], ['syn'], ['hit', 'syn']] + [['hit'] for _ in range(4)]}
        predictions = {('x', s, t): {m: [table['x'][t][0]] for m in grade.MODELS}
                       for s in grade.SLOTS for t in grade.SLOTS if s != t}
        ranks = predictions['x', 1, 2]
        ranks.update(simple=['miss', 'syn'], relation=['syn', 'miss'], full=['extra', 'syn', 'miss'],
                     judge=['miss', 'syn'], grammar=[])
        result = grade.grade(['x'], table, predictions)
        self.assertEqual(result['audit']['judge_order_violations'], 1)
        overall = result['overall']
        for kind, total, fixed in [('unique', 30, 1), ('triples', 60, 6)]:
            self.assertEqual(overall[kind]['all']['trials'], total)
            change = overall[kind]['matching']['paired']['relation_minus_simple']
            self.assertEqual(change['fix'], fixed)
            self.assertEqual(change['net_without_best'], 0)
        self.assertEqual(overall['unique']['all']['arms']['grammar']['no_choice'], 1)
