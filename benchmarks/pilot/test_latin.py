import unittest

from latin import conjugation, crosswalk, edits
from latin_transfer import defective, mapping_pools, passive_pattern, restore
from pilot import order


class LatinTests(unittest.TestCase):
    def test_replacements_are_nested_and_restore_the_original_pool(self):
        original = sorted(['ani', 'bni', 'cne', 'dne'], key=lambda x: order('lemma', x))
        pool = original + ['ene', 'fni', 'gne']
        for dose in (0, 1, 2):
            chosen = restore(pool, 4, dose)
            self.assertEqual(len(chosen), 4)
            self.assertEqual(sum(x.endswith('i') for x in chosen), dose)
            self.assertTrue({'cne', 'dne'} <= set(chosen))
        self.assertEqual(restore(pool, 4, 2), original)
        with self.assertRaises(ValueError):
            restore(original, 4, 0)

    def test_defectiveness_requires_every_active_slot(self):
        tags = ['inf'] + [f'ind.{i}.{n}' for n in ('sg', 'pl') for i in (1, 2, 3)]
        lines = ['lexeme,cell,orth_form']
        for key, last in [('a', '#DEF#'), ('b', 'active')]:
            for tag, tail in zip(tags, 'ari or aris atur amur amini antur'.split(), strict=True):
                lines.append(f'{key},prs.pass.{tag},neb{tail}')
                lines.append(f"{key},prs.act.{tag},{last if tag == 'inf' else '#DEF#'}")
        count, paradigms = defective('\n'.join(lines).encode())
        self.assertEqual(count, 1)
        self.assertTrue(passive_pattern(paradigms['nebari']))

    def test_new_bridge_quarantines_old_teaching_lemma_in_both_arms(self):
        sources = {'LatInfLexi': {'old': [['old'], ['link']], 'safe': [['safe']]},
                   'UniMorph': {'held': [['held'], ['joint']]}}
        teaching = {'LatInfLexi': ['old', 'safe'], 'UniMorph': []}
        additions = {'bridge': [['bridge'], ['link'], ['joint']], 'new': [['new']]}
        pools, counts = mapping_pools(sources, teaching, additions, 1)
        self.assertEqual(counts['quarantined'], 1)
        self.assertEqual(counts['eligible'], 1)
        for pool in pools.values():
            self.assertEqual(len(pool), 1)
            self.assertIn(pool[0][0], {'safe', 'new'})

    def test_shifted_cells_and_multiple_spellings(self):
        left = {'word': [['word'], ['a'], ['b', 'c'], ['d'], ['e'], ['f'], ['g']]}
        right = {'word': [['word'], ['c'], ['a'], ['d'], ['e'], ['f'], ['g']]}
        report = crosswalk(left, right)
        self.assertEqual(report['same'], 4)
        self.assertEqual(report['best_permutation'], 6)

    def test_suffix_patterns_require_all_six_cells(self):
        forms = [[f'neb{tail}'] for tail in 'ere eo es et emus etis ent'.split()]
        self.assertEqual(conjugation('nebere', forms), 'second')
        forms[-1] = ['nebiunt']
        self.assertEqual(conjugation('nebere', forms), 'other')
        self.assertEqual(list(edits('nebere', forms[1])), [('re', 'o')])
