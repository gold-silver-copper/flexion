import unittest

from latin import conjugation, crosswalk, edits


class LatinTests(unittest.TestCase):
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
