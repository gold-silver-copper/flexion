import json
import unittest

import confirm
from confirm import decision_reference, grade


def invented():
    table = {}
    for i in range(380):
        tag = chr(97 + i // 20) + chr(97 + i % 20)
        stem = ('بَ' + tag + 'لِ') if i % 2 else ('á' + tag + 't')
        citation = stem + 'a'
        table[citation] = [[citation]] + [[stem + ch] for ch in 'bcdefg']
    return table


class Confirmation(unittest.TestCase):
    def test_paired_threshold_and_mutant(self):
        held = list(invented())[:80]
        table = {x: [[x]] + [['a', 'b'] for _ in range(6)] for x in held}
        predictions = {(x, s, t): {m: ['b', 'c'] for m in grade.MODELS}
                       for x in held for s in range(1, 7) for t in range(1, 7) if s != t}
        for n in (1, 7, 8):
            for x in held[:n]:
                predictions[x, 1, 2]['simple'] = ['c', 'b']
            independent = decision_reference.reconstruct(held, table, predictions)
            metrics = grade.grade(held, table, predictions)
            self.assertEqual(independent['simple']['fix'], 6 * n)
            self.assertEqual(independent['simple']['net_without_best'], 6 * (n - 1))
            gates = confirm.check_track(metrics, independent)
            self.assertEqual(gates, dict(advance=n == 8, replace=n == 8))
            pair = metrics['overall']['triples']['all']['paired']['relation_minus_simple']
            for key in ('net', 'lower_bound'):
                original = pair[key]
                pair[key] = 999
                with self.assertRaises(ValueError):
                    confirm.check_track(metrics, independent)
                pair[key] = original
            independent['simple']['ci'][0] += 1
            with self.assertRaises(ValueError):
                confirm.check_track(metrics, independent)

    def test_no_rescue_by_secondary_track(self):
        tracks = {(lang, name): dict(decision=dict(advance=True, replace=True))
                  for lang, names in confirm.EXPECTED.items() for name in names}
        tracks['ara', 'ara']['decision']['replace'] = False
        self.assertEqual(confirm.decide(tracks), dict(advance=True, replace=False))
        tracks['por', 'por']['decision'] = dict(advance=False, replace=False)
        self.assertFalse(confirm.decide(tracks)['advance'])
        del tracks['polish', 'UniMorph']
        with self.assertRaises(ValueError):
            confirm.decide(tracks)

    def test_invented_end_to_end(self):
        table = invented()
        groups, fits, _ = confirm.roster.select('por', {'por': table}, [])
        train, held = fits['por']
        roots = groups['por']
        with self.assertRaises(ValueError):
            confirm.score(table, train, roots, table, train[:80], roots)
        output = confirm.score(table, train, roots, table, held, roots)
        self.assertEqual(output['metrics']['audit']['questions'], 2400)
        report = dict(sha='invented', tracks={'demo': output}, decision=output['decision'])
        self.assertIn('demo', confirm.render(report))
        json.dumps(report, allow_nan=False)
