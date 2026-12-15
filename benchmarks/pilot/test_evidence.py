import unittest
from collections import Counter
from itertools import combinations, product

from evidence import ALL, TRIPLES, distinguish, histories, quotient, scenario, separators


class EvidenceCensus(unittest.TestCase):
    def test_order_is_not_immediate_observation(self):
        actions = (1, 2, 3)
        obs = {h: h == (2, 1, 3) for h in histories(actions)}
        classes, _ = quotient(actions, obs)
        self.assertEqual(obs[1, 2], obs[2, 1])
        self.assertNotEqual(classes[1, 2], classes[2, 1])
        self.assertEqual(distinguish(actions, obs)['hidden_order_sets'], 1)
        # Check the recursion against exhaustive comparison of all legal tails.
        for a, b in combinations(obs, 2):
            same = set(a) == set(b) and all(obs[a+t] == obs[b+t]
                                            for t in histories(set(actions)-set(a)))
            self.assertEqual(classes[a] == classes[b], same)

    def test_silent_then_helpful_and_harmful(self):
        actions = (1, 2, 3)
        first = {h: {1, 2} <= set(h) and 3 not in h for h in histories(actions)}
        hits = {h: (ok, True, True) for h, ok in first.items()}
        counts, robust = scenario(actions, first, first, hits, hits, dict.fromkeys(first, False))
        self.assertEqual(counts['min_2'], 1)
        self.assertEqual(counts['pair_only'], 1)
        self.assertEqual(counts['break_edges'], 2)
        self.assertTrue(robust[1, 2])
        self.assertFalse(robust[1, 2, 3])
        self.assertEqual(counts['first_delayed_singletons'], 3)
        self.assertEqual(counts['first_order_sets'], 0)
        self.assertEqual(counts['first_future'], 8)
        self.assertEqual(len(ALL), 157)
        self.assertEqual(len(TRIPLES), 20)

    def test_equal_marginals_are_not_equal_joint_evidence(self):
        xor = [(a, b, a ^ b) for a, b, _ in product(range(2), repeat=3)]
        independent = list(product(range(2), repeat=3))
        for i in (0, 1):
            self.assertEqual(Counter((r[i], r[-1]) for r in xor),
                             Counter((r[i], r[-1]) for r in independent))
        self.assertEqual(separators(xor, (0, 1)), [(0, 1)])
        self.assertEqual(separators(independent, (0, 1)), [])
        self.assertEqual(separators([(1, 0), (2, 0)], (0,)), [()])

    def test_hitting_sets_match_direct_determination(self):
        # Every binary target function of three binary sources, plus a redundant copy.
        for labels in product(range(2), repeat=8):
            rows = [(a, b, c, a, y) for (a, b, c), y in zip(product(range(2), repeat=3), labels)]
            solutions = []
            for k in range(5):
                for s in combinations(range(4), k):
                    pairs = {(tuple(r[i] for i in s), r[-1]) for r in rows}
                    if len(pairs) == len({x for x, _ in pairs}):
                        solutions.append(s)
                if solutions:
                    break
            self.assertEqual(separators(rows, range(4)), solutions)
