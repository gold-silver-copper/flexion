import unittest
from fractions import Fraction
from itertools import product

import codec
import compress
import evidence_code as channel


class Compression(unittest.TestCase):
    def test_unicode_unseen_and_copies(self):
        rows = [(x, [[x]] + [[x + 'x', x + 'é', x + 'e\u0301']] * 6)
                for x in ('aa', 'bb', 'دار', 'νέο')]
        rows.append(rows[0])
        for mode in (*codec.MODES, 'context'):
            bits = (compress.byte_code(rows, 2)[0] if mode == 'context'
                    else codec.encode(rows, mode, 2))
            self.assertEqual(compress.decode(bits), rows)
            for bad in (bits[:-1], bits + '0'):
                with self.assertRaises(ValueError):
                    compress.decode(bad)
            if mode in ('sharing', 'frozen'):
                self.assertEqual(codec.costs(rows, mode, 2)['tail_copies'], 1)

    def test_kraft_and_no_hidden_decoder_key(self):
        words = [''.join(x) for n in (1, 2, 3) for x in product('ab', repeat=n)]
        streams = set()
        for x, y in product(words, repeat=2):
            rows = [(x, [[x], [y]] + [[x]] * 5)]
            for mode in (*codec.MODES, 'context'):
                bits = (compress.byte_code(rows, 0)[0] if mode == 'context'
                        else codec.encode(rows, mode, 0))
                self.assertEqual(compress.decode(bits), rows)
                self.assertNotIn(bits, streams)
                streams.add(bits)
        ordered = sorted(streams)
        self.assertFalse(any(b.startswith(a) for a, b in zip(ordered, ordered[1:])))
        self.assertLessEqual(sum(Fraction(1, 2**len(b)) for b in streams), 1)
        # Illegal free decoder side-channel: same citation, hidden form changed.
        wrong = codec.encode([('a', [['a']] * 7)], 'sharing', 0)
        self.assertNotEqual(compress.decode(wrong), [('a', [['a'], ['b']] + [['a']] * 5)])

    def test_costs_and_decoder_recompute_from_stream(self):
        rows = [(x, [[x]] + [[x + 's']] * 6) for x in ('a', 'b', 'c', 'd')]
        report = compress.measure(rows, 2)
        self.assertEqual(report['sharing']['prefix_bits'], report['frozen']['prefix_bits'])
        self.assertEqual(report['sharing']['tail_hits'], 12)
        self.assertEqual(report['sharing']['tail_targets'], 12)

    def test_unequal_lineages_and_unseen_characters(self):
        rows = channel.invented(2, 1, 0, 4)
        for model in (None, 'u', 'i'):
            bits, _ = channel.encode(rows, model)
            self.assertEqual(channel.decode(bits), rows)
            for bad in (bits + '0', bits[:-1]):
                with self.assertRaises(ValueError):
                    channel.decode(bad)
        with self.assertRaises(ValueError):
            channel.encode([('invented', [('u', None), ('i', 0)])], 'u')
        self.assertEqual(channel.choose(rows), 'u')
        self.assertEqual(channel.choose(channel.invented(3, 1, 0, 0)), 'i')
        self.assertEqual(channel.choose(channel.invented(1, 20, 0, 0)), 'u')
        self.assertEqual(compress.top_switch()['independent_threshold'], 11)
