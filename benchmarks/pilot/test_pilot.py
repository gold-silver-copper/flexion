"""Synthetic development controls. No remote data needed."""
import gzip
import unittest

from pilot import CELLS, PHON, families, paired, questions, split
from sources import polimorf, tables, unimorph


class PilotTests(unittest.TestCase):
    def test_citation_is_not_a_first_person_target(self):
        raw = ('word\tbāvere\tV;NFIN;ACT;PRS\n'
               'word\tbaveo\tV;IND;ACT;PRS;1;SG\n'
               'word\tbaveor\tV;IND;PASS;PRS;1;SG\n').encode()
        self.assertEqual(list(unimorph(raw, 'latin')), [('word', 0, 'bāvere'), ('word', 1, 'baveo')])

    def test_perfective_is_not_present(self):
        data = ('a\tstem:a\tfin:sg:pri:imperf\n'
                'b\tstem:b\tfin:sg:pri:perf\n'
                'c\tstem:c\tfin:sg:pri:imperf.perf\n')
        self.assertEqual(list(polimorf(gzip.compress(data.encode()))),
                         [('stem:a', 0, 'stem'), ('stem:a', 1, 'a')])

    def test_homographs_and_variants(self):
        rows = [(key, i, 'alpha' if not i else key) for key in ('x', 'y') for i in range(7)]
        result, audit, _ = tables(rows, 'french')
        self.assertFalse(result)
        self.assertEqual(audit['ambiguous'], 1)
        result, _, _ = tables(rows[:7] + [('x', 2, 'z')], 'french')
        self.assertEqual(result['alpha'][2], ['x', 'z'])

    def test_transitive_cross_dictionary_exclusion(self):
        sources = {'a': {'root': [['root'], ['shared']]},
                   'b': {'other': [['other'], ['shared']], 'preother': [['preother']]},
                   PHON: {'sound': [['sound']]}}
        group = families(sources, [('preother', 'sound')])
        self.assertEqual(group['a']['root'], group[PHON]['sound'])
        tables = {f'x{i:04}': [[f'x{i:04}']] for i in range(500)}
        teaching, dev, _ = split({'a': tables, 'b': tables}, [])
        self.assertFalse(set(teaching['a']) & set(dev['b']))
        self.assertEqual(dev['a'], dev['b'])

    def test_evidence_never_uses_target_and_rows_match(self):
        table = [[str(i)] for i in range(len(CELLS))]
        inputs, answers = questions({'x': table}, ['x'])
        self.assertEqual(len(inputs), 4 * len(answers))
        for i, (_, target, given) in enumerate(inputs):
            self.assertEqual(len(given), i % 4)
            self.assertNotIn(target, dict(given))
            self.assertEqual(table[target], answers[i // 4])
            if i % 4:
                self.assertEqual(given[:-1], inputs[i - 1][2])

    def test_paired_bootstrap_resamples_whole_paradigms(self):
        before = [True] * 6 + [False] * 6
        after = [not value for value in before]
        deltas = paired('control', before, after)
        self.assertEqual(deltas['fix'], deltas['loss'])
        self.assertEqual(deltas['ci'], [-100, 100])
        with self.assertRaises(ValueError):
            paired('bad', before, after[:-1])
