import unittest

import roster
import roster_reference


def tables(prefix, n):
    names = (f'{prefix}{i:05d}' for i in range(n))
    return {x: [[x]] * 7 for x in names}


class Eligibility(unittest.TestCase):
    def test_exact_conventions(self):
        for language, tag in [('por', 'V;IND;PRS;1;SG'), ('ara', 'V;IND;IPFV;1;SG;ACT'),
                              ('est', 'V;IND;PRS;1;SG;POS;PERS'), ('nld', 'V;PRS;1;SG;IND')]:
            tags = set(tag.split(';'))
            self.assertEqual(roster.slot(language, tags), 1)
            for extra in ('PASS', 'NEG', 'DU', '3', 'PST', 'FEM'):
                self.assertIsNone(roster.slot(language, tags | {extra}))
        self.assertEqual(roster.slot('ara', set('V;IND;ACT;IPFV;3;PL;MASC'.split(';'))), 6)
        self.assertIsNone(roster.slot('ara', set('V;IND;ACT;IPFV;3;PL'.split(';'))))
        self.assertEqual(roster.word('A\u0301'), 'á')
        self.assertEqual(roster.word('بَ'), 'بَ')
        for invalid in ('#', 'a~b', 'a b', '\u0301a'):
            self.assertIsNone(roster.word(invalid))

    def test_homographs_and_mixed_conventions(self):
        body = ''.join(f'{x}\t{x + y}\tV;IND;PRS;{p};{n.upper()}\n'
                       for p, n in roster.SLOTS for x, y in [('a', 'b'), ('A', 'c'), ('d', 'e')])
        rows = list(roster.intake.rows(body.encode()))
        table, audit = roster.extract('est', rows)
        self.assertEqual(set(table), {'d'})
        self.assertEqual(audit['conflicts'], 1)
        self.assertFalse(roster.extract('est', rows + [('d', 'de', rows[0][2] | {'POS'})])[0])

    def test_uniform_aspect_and_primary_pair(self):
        rows = [('a', 'b', frozenset({'V', 'IND', 'ACT', 'IPFV', str(p), n.upper()} |
                                     (set() if p == 1 else {'MASC'}))) for p, n in roster.SLOTS]
        self.assertTrue(roster.extract('ara', rows)[0])
        x, y, tags = rows[-1]
        rows[-1] = x, y, (tags - {'IPFV'}) | {'IMPF'}
        self.assertFalse(roster.extract('ara', rows)[0])
        report = {k: dict(eligible=[k]) for k in roster.DIGESTS}
        self.assertEqual(roster.primary_pair(report), ['por', 'ara'])
        report['ara']['eligible'] = []
        self.assertEqual(roster.primary_pair(report), ['por', 'est'])
        report['est']['eligible'] = []
        self.assertFalse(roster.primary_pair(report))

    def test_minimum_and_order(self):
        self.assertFalse(roster.select('por', {'por': tables('x', 379)}, [])[1])
        sources = {'por': tables('x', 380)}
        _, fits, _ = roster.select('por', sources, [])
        train, held = fits['por']
        self.assertFalse(set(train) & set(held))
        with self.assertRaises(ValueError):
            roster_reference.check('por', sources, [], {'por': (train, held[::-1])})

    def test_exclude_across_modality_and_polish_matched_draws(self):
        for lang, primary in roster.OLD.items():
            shared = tables('a', 1100)
            sources = {primary: {**shared, **tables('b', 1100)}, 'UniMorph': shared}
            links = []
            if lang == 'french':
                sound = tables('c', 1100)
                sources['Vlexique-phon'] = sound
                links = list(zip(shared, sound, strict=True))
            groups, fits, _ = roster.select(lang, sources, links)
            self.assertEqual(set(fits), {primary, 'UniMorph'})
            teach, dev, _ = roster.pilot.split(sources, links)
            exposed = {groups[n][x] for n in sources for x in teach[n][:300] + dev[n]}
            for name, (train, held) in fits.items():
                self.assertEqual(train, teach[primary][:300])
                self.assertFalse({groups[name][x] for x in held} & exposed)
            train, held = fits[primary]
            corrupted = dict(fits)
            corrupted[primary] = train, dev[primary][:1] + held[1:]
            with self.assertRaises(ValueError):
                roster_reference.check(lang, sources, links, corrupted)
