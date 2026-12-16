from itertools import permutations
import unittest

from owner import Session
from application import exercise, joint, lab, teaching


class Owner(unittest.TestCase):
    def test_homographs_preserve_badges(self):
        def project(x, s, forms):
            return [('bremat', x, s, forms)]
        self.assertEqual(exercise(project), 'multiple')
        app = Session(('brem', 'brema'), project)
        app.add('brema', 3, '?')
        branches = app.view()['branches']
        self.assertEqual([v[0][0] for v in branches.values()], ['bremat'] * 2)
        self.assertNotEqual(*branches.values())

    def test_caller_preserves_unresolved_duplicates(self):
        edits = [('x', 3, '?'), ('x', 3, 'a'), ('z', 3, 'b')]
        for seq in permutations(edits):
            app = Session(('a', 'b'), lambda _, s, forms: (s, forms))
            for edit in seq:
                app.add(*edit)
            self.assertEqual(app.view()['branches'], {'a': (3, ('x', 'x')), 'b': (3, ('x', 'z'))})
            app.resolve('x', 3, 'b')
            self.assertEqual(app.view(), dict(unresolved=False, branches={'a': (3, ('x',)), 'b': (3, ('x', 'z'))}))

    def test_errors_leave_both_branches_unchanged(self):
        app = Session(('skol',), joint(lab.noisy.Model(teaching())))
        app.add('skoli', 2, 'skol')
        before = app.view()
        for op, args in [(app.retract, ('skolu', 2, 'skol')), (app.retract, ('skoli', 2, '?')),
                         (app.add, ('', 2, 'skol')), (app.add, ('skola', 7, 'skol')),
                         (app.add, ('other', 3, '?')), (app.resolve, ('skoli', 2, 'skol'))]:
            with self.assertRaises(ValueError) as error:
                op(*args)
            self.assertEqual(error.exception.args, args)
            self.assertEqual(app.view(), before)

    def test_missing_owner_mutant_fails(self):
        app = Session(('a', 'b'), lambda x, s, forms: forms)
        app.add('b', 2, '?')
        app.resolve('b', 2, 'a')
        self.assertNotEqual(app.view()['branches'], {'a': ('b',), 'b': ('b',)})

    def test_optimal_decisions_depend_on_the_observer(self):
        # Hypotheses and probabilities are exact. Sampling a spelling
        # uniformly within a reading is not scoring set membership.
        readings = [(6, ('a', 'b')), (4, ('c',))]
        sampled = lambda y: sum(p / len(ys) for p, ys in readings if y in ys)
        acceptable = lambda y: sum(p for p, ys in readings if y in ys)
        self.assertEqual(max('abc', key=sampled), 'c')
        self.assertLess(acceptable('c'), acceptable('a'))
        # Maximizing per-cell correctness can make a joint impossible.
        worlds = {'ab': 4, 'ce': 3, 'cf': 3}
        pick = ''.join(max(column, key=lambda y: sum(w for pair, w in worlds.items() if pair[i] == y))
                       for i, column in enumerate(zip(*worlds)))
        self.assertNotIn(pick, worlds)
        self.assertEqual(max(worlds, key=worlds.get), 'ab')
