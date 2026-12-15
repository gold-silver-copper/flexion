import unittest

from edge_profiles import align, compare, trial
from pool_reference import Reference
from profiles import Profiles, edges, realize
from replicate_pool import paired_blocks
from routes import Pool, Rules


def example(x, triple, hint):
    return x, [[s] for s in (x, *triple, hint, x, x)]


def winner(pairs):
    return tuple(cell[0] for cell in pairs[0]) if pairs else ()


class ProfilesTest(unittest.TestCase):
    def test_missing_pair_and_wrong_independence(self):
        a = example('abm', ('xbp', 'ybq', 'zbr'), 'abm')
        b = example('cdn', ('udj', 'vdk', 'wdl'), 'cdn')
        novel = Profiles([a, b]).propose('aen', (1, 2, 3))
        self.assertFalse(novel['restricted'])
        self.assertEqual(winner(novel['crossed']), ('xej', 'yek', 'zel'))
        # If the right edge controls the left, the common left profile misleads.
        c = example('acm', ('xcp', 'ycq', 'zcr'), 'acm')
        d = example('adn', ('udj', 'vdk', 'wdl'), 'adn')
        harm = Profiles([a, c, d]).propose('aen', (1, 2, 3))
        self.assertEqual(winner(harm['restricted']), ('uej', 'vek', 'wel'))
        self.assertEqual(winner(harm['crossed']), ('xej', 'yek', 'zel'))

    def test_a_supplied_value_not_a_copy_or_a_slot_label(self):
        rows = [example('bal', ('bak', 'bam', 'ban'), 'baa'),
                example('col', ('coz', 'cov', 'cow'), 'coe')]
        model = Profiles(rows)
        for hint, target in [('nia', ('nik', 'nim', 'nin')), ('nie', ('niz', 'niv', 'niw'))]:
            for pairs in model.propose('nil', (1, 2, 3), (4, hint)).values():
                self.assertEqual(winner(pairs), target)
                self.assertTrue(set(target).isdisjoint({'nia', 'nie'}))
        with self.assertRaises(ValueError):
            model.propose('nil', (1, 2, 3), (1, 'nia'))
        same = Profiles([example('bal', ('baa', 'baa', 'baa'), 'baa')])
        for pairs in same.propose('nil', (1, 2, 3), (4, 'nia')).values():
            self.assertEqual(winner(pairs), ('nia',)*3)

    def test_span_and_boundary_conditions(self):
        self.assertIsNone(edges('abc', 'xyz'))
        self.assertEqual(edges('abca', 'a'), (('', ''), ('bca', '')))
        self.assertEqual(edges('é', 'xéyé'), (('', 'x'), ('', 'yé')))
        self.assertIsNone(realize('abc', ('ab', 'x'), ('bc', 'y')))
        self.assertIsNone(realize('abc', ('ab', 'x'), ('c', 'y')))
        self.assertEqual(realize('abc', ('a', 'x'), ('c', 'y')), 'xby')

    def test_production_crossing_cannot_delete_the_entire_span(self):
        for word in ('abc', 'abbc'):
            # Only the first left profile and second right profile fit the
            # query. They would consume the whole citation or overlap.
            left = example('abXM', ('xXp', 'yXq', 'zXr'), 'abXM')
            right = example('CYbc', ('uYj', 'vYk', 'wYl'), 'CYbc')
            result = Profiles([left, right]).propose(word, (1, 2, 3))
            self.assertEqual(result, {'restricted': [], 'crossed': []})

    def test_unrelated_pairs_do_not_create_a_coherent_answer(self):
        grammar = [(('a',), ('b',), ('z', 'c'))]
        mixed = [(('a',), ('y',), ('c',)), (('x',), ('b',), ('c',))]
        gold = ({'a'}, {'b'}, {'c'})
        arms = dict(grammar=grammar, restricted=[], crossed=mixed)
        report = trial(arms, gold)
        self.assertFalse(report['crossed']['reachable'])
        self.assertEqual(report['crossed']['new_first'], 0)
        self.assertEqual(report['grammar']['cell_fixes_by_crossed'], 1)
        self.assertEqual(report['grammar']['cell_losses_by_crossed'], 1)
        mixed.append((('a',), ('z', 'b'), ('c',)))
        result = trial(arms, gold)['crossed']
        self.assertTrue(result['reachable'])
        self.assertFalse(result['complete'])

    def test_slot_alignment_and_a_gap(self):
        rows = [[(i, [] if i == 1 else [str(i)]) for i in range(1, 7) if i != s] for s in range(7)]
        self.assertEqual(align(rows)[0, 1], [])
        rows[2][1], rows[2][2] = rows[2][2], rows[2][1]
        with self.assertRaises(ValueError):
            align(rows)

    def test_new_spelling_is_not_the_same_as_newly_covered_cell(self):
        original = [(('old',), ('b',), ('c',))]
        pairs = [(('old', 'new'), ('b',), ('c',))]
        arms = dict(grammar=original, restricted=original, crossed=pairs)
        result = trial(arms, ({'old', 'new'}, {'b'}, {'c'}))['crossed']
        self.assertEqual(result['novel_spellings'], 1)
        self.assertEqual(result['novel_winners'], 0)
        self.assertEqual(result['new_first'], 0)
        pairs[0] = (('new', 'old'), ('b',), ('c',))
        result = trial(arms, ({'old', 'new'}, {'b'}, {'c'}))['crossed']
        self.assertEqual(result['novel_winners'], 1)
        self.assertEqual(result['new_first'], 0)

    def test_resampling_preserves_families(self):
        win = dict(crossed=dict(complete=1), restricted=dict(complete=0))
        lose = dict(crossed=dict(complete=0), restricted=dict(complete=1))
        d = compare([[win, lose], [win, lose]], 'restricted')
        self.assertEqual((d['fix'], d['loss']), (2, 2))
        self.assertEqual(d['ci'], [0, 0])

    def test_source_isolation_and_foil(self):
        train = [example('bal', ('bak', 'bam', 'ban'), 'baa')]
        # Only one source key exists. Any other evidence access must fail.
        ranks = {(s, t): ['bare' if not s else 'given']
                 for s in (0, 4) for t in range(1, 7) if t != s}
        ref = Reference()
        real = ref.predict(train, [('nil', {4: 'nia'}, ranks)], source_only=4)
        foil = ref.predict(train, [('nil', {4: 'zzz'}, ranks)], source_only=4)
        self.assertEqual(len(real), 11)
        self.assertNotIn(('nil', 4, 4), real)
        self.assertIn('nia', real['nil', 4, 1])
        self.assertNotIn('nia', foil['nil', 4, 1])
        for t in range(1, 7):
            self.assertEqual(real['nil', 0, t], foil['nil', 0, t])
        block = [dict(real=True, foil=False), dict(real=False, foil=True)]
        self.assertEqual(paired_blocks([block, block], 'foil')['ci'], [0, 0])

    def test_route_control(self):
        rows = [example('bä', ('bé', 'b', 'b'), 'bu'),
                example('cä', ('co', 'c', 'c'), 'cu'),
                example('dä', ('do', 'd', 'd'), 'du')]
        rules = Rules(rows)
        self.assertEqual(rules.predict('abä', 1), 'abé')
        self.assertEqual(rules.predict('nä', 1), 'no')
        self.assertEqual(rules.predict('nx', 1, (4, 'nu')), 'no')
        with self.assertRaises(ValueError):
            rules.predict('nx', 1, (1, 'no'))
        pool = Pool()
        routes = dict(given=['a', 'b'], bare=['a'], citation=['b'], source=['c'], copy=['c'])
        self.assertEqual(pool.rank(1, 2, routes), ['a', 'b', 'c'])
        pool.observe(1, 2, routes, ['b'])
        self.assertEqual(pool.rank(1, 2, routes)[0], 'b')
