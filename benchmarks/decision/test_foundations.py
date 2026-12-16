"""Independent unit tests and negative controls for Wave 1 decision foundations."""
from fractions import Fraction as F
from itertools import product
import unittest

import foundations as fd
import reference as ref


class TestFoundations(unittest.TestCase):
    def test_all_finite_world_cases_and_brute_agreement(self):
        data = fd.run_all(include_grammar=False)
        self.assertTrue(data["free_obs_and_false_victories"]["false_victories_rejected"]["leaking_oracle"]["rejected"])
        self.assertTrue(data["free_obs_and_false_victories"]["false_victories_rejected"]["always_abstain"]["rejected"])
        self.assertTrue(data["free_obs_and_false_victories"]["false_victories_rejected"]["free_silence"]["rejected"])

    def test_centered_rank_edge_cases(self):
        # 1 world -> 0
        self.assertEqual(fd.centered_rank([[F(5)]], 1), 0)
        # Nonzero constant row -> 0 required dimension
        self.assertEqual(fd.centered_rank([[F(3), F(3), F(3)]], 3), 0)
        # Constant + one varying row -> 1
        self.assertEqual(fd.centered_rank([[F(2), F(2), F(2)], [F(1), F(0), F(0)]], 3), 1)
        # Full rank on 3 worlds -> 2
        self.assertEqual(fd.centered_rank([[F(1), F(0), F(0)], [F(0), F(1), F(0)]], 3), 2)

    def test_exhaustive_small_bellman_vs_brute_with_silence(self):
        # Exhaustive small sweep over 3-world loss tables & noisy channels with silence
        actions = ["a0", "abstain", "a1"]
        prior = [F(1, 2), F(1, 3), F(1, 6)]
        channel_a = [
            {"x": F(1, 2), "⊥": F(1, 2)},
            {"y": F(2, 3), "⊥": F(1, 3)},
            {"x": F(1, 4), "y": F(1, 4), "⊥": F(1, 2)},
        ]
        channel_b = [
            {"0": F(1)},
            {"0": F(1, 2), "1": F(1, 2)},
            {"1": F(1)},
        ]
        questions = {"qA": (F(1, 10), channel_a), "qB": (F(1, 5), channel_b)}
        for l0 in product((F(0), F(1)), repeat=3):
            for l1 in product((F(0), F(2)), repeat=3):
                losses = {"a0": list(l0), "abstain": [F(1, 3)] * 3, "a1": list(l1)}
                for budget in (0, 1, 2):
                    bell = fd.solve_bellman(prior, actions, losses, questions, budget=budget)
                    brute = ref.brute_solve(prior, actions, losses, questions, budget=budget)
                    self.assertEqual(bell["loss"], brute["loss"])
                    self.assertEqual(bell["root"], brute["root"])
                    self.assertEqual(bell["attempts"], brute["attempts"])
                    self.assertEqual(bell["abstain_rate"], brute["abstain_rate"])

    def test_free_optional_observation_never_worsens_optimal_policy(self):
        actions = ["ignore", "abstain", "trust"]
        losses = {"ignore": [F(0), F(5), F(7)], "abstain": [F(1), F(1), F(1)], "trust": [F(10), F(0), F(7)]}
        ch = [
            {"u": F(1, 3), "v": F(1, 3), "⊥": F(1, 3)},
            {"u": F(1, 2), "⊥": F(1, 2)},
            {"v": F(3, 4), "⊥": F(1, 4)},
        ]
        for prior in ([F(1, 3)] * 3, [F(4, 5), F(1, 10), F(1, 10)], [F(1, 10), F(4, 5), F(1, 10)]):
            base = fd.verify_instance(prior, actions, losses, {}, budget=0)
            with_free = fd.verify_instance(prior, actions, losses, {"free": (F(0), ch)}, budget=1)
            self.assertLessEqual(with_free["loss"], base["loss"])

    def test_linear_witness_roundtrip(self):
        # 1D statistic cannot reconstruct 2D abstain differences
        stat = [[F(1), F(-1), F(0), F(0)]]
        target = [[F(1, 2), F(-1, 2), F(1, 2), F(-1, 2)]]
        p, q = fd.linear_separating_witness(stat, target, 4)
        self.assertEqual(sum(p), 1)
        self.assertEqual(sum(q), 1)
        self.assertEqual(fd.dot(stat[0], p), fd.dot(stat[0], q))
        self.assertNotEqual(fd.dot(target[0], p), fd.dot(target[0], q))

    def test_negative_controls_must_raise(self):
        with self.assertRaises(ValueError):
            fd.enforce_info_set([("v", "a"), ("v", "b")])
        with self.assertRaises(ValueError):
            fd.reject_zero_coverage_claim(0, 0, 10, F(1, 2), F(1, 4))
        with self.assertRaises(ValueError):
            fd.enforce_attempt_ledger(F(1, 8), F(1), F(1, 4))


if __name__ == "__main__":
    unittest.main()
