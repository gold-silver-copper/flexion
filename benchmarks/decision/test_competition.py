"""Independent unit tests and anti-leakage controls for Wave 2 decision mechanisms."""
import math
import unittest

import consequence as cq
import contracts as ct
import grade as gr
import joint_robust as jr
import synthetic as syn


class TestWave2Competition(unittest.TestCase):
    def test_contracts_legality_and_mix_surcharge(self):
        # keep_both illegal when y0 == y1
        with self.assertRaises(ValueError):
            ct.realized_loss("A", "kb0", True, True, same_output=True)
        # ask/keep_both illegal in B
        with self.assertRaises(ValueError):
            ct.realized_loss("B", "kb1", False, True, same_output=False)
        # Mix penalty in B: plain-wrong 5, mix 7, plain-break 10, mix-break 12
        self.assertEqual(ct.realized_loss("B", "ignore", False, False, m0=False), 5.0)
        self.assertEqual(ct.realized_loss("B", "ignore", False, False, m0=True), 7.0)
        self.assertEqual(ct.realized_loss("B", "trust", True, False, m1=False), 10.0)
        self.assertEqual(ct.realized_loss("B", "trust", True, False, m1=True), 12.0)
        # C break surcharge +15 -> 20 plain break, 22 mix break
        self.assertEqual(ct.realized_loss("C", "trust", True, False, m1=False), 20.0)
        self.assertEqual(ct.realized_loss("C", "trust", True, False, m1=True), 22.0)

    def test_counterexamples_and_invented_sweep(self):
        data = syn.run_invented_sweep()
        self.assertTrue(data["singleton_robust_matches_3b"])
        self.assertEqual(data["mix_detection"]["marginal_mix_prob"], 0.0)
        self.assertGreater(data["mix_detection"]["coherent_mix_prob"], 0.0)
        # Verify 1D vs 3D counterexample and B->C transfer counterexample ran cleanly
        self.assertEqual(data["counterexamples"]["2B_vs_2A_full_B_risk_fails_C"]["C_P_action"], "abstain")
        self.assertEqual(data["counterexamples"]["2B_vs_2A_full_B_risk_fails_C"]["C_Q_action"], "trust")

    def test_feature_invariance_and_leak_detection(self):
        def fn(z, high, possible):
            return cq.extract_features(z, high, possible, 4, ("a", "b", "c"), ("a", "x", "c"),
                                       {2: {"given": "a"}, 3: {"given": "x"}, 4: {"given": "c"}},
                                       {2: 0.2, 3: 0.3, 4: 0.4}, (2, 3, 4), 0.25)

        self.assertTrue(gr.verify_feature_invariance(
            fn, dict(z="foo", high=True, possible=["foo", "bar"]),
            dict(z="foo", high=True, possible=["foo", "bar"]),
        ))
        # Planted leak detection on synthetic OOF rows
        rows = []
        for i in range(600):
            valid = (i % 2 == 0)
            high = (i % 4 < 2)
            outcome = 0 if valid else 1
            rows.append(dict(
                fold=i % 3,
                feat={"d": 1, "high": int(high), "zrank": "0", "menu_big": 1, "route_sign": 1, "pmargin_hi": 1},
                outcome=outcome,
                weight=3.0 if valid == high else 1.0,
                valid=valid,
            ))
        clean = cq.ConsequenceTree(mode="3d", min_leaf_weight=40.0).fit_with_lofo(rows)
        tot_w = sum(r["weight"] for r in rows)
        clean_nll = -sum(r["weight"] * math.log(max(clean.predict_probs(r["feat"])[r["outcome"]], 1e-12)) for r in rows) / tot_w
        leak_rows = [dict(r, feat=dict(r["feat"], valid_leak=int(r["valid"]))) for r in rows]
        audit = gr.verify_leaking_feature_caught(cq.ConsequenceTree, leak_rows, clean_nll)
        self.assertTrue(audit["detected"])

    def test_bootstrap_and_matched_coverage(self):
        # 20 families where arm beats ref by -0.5 consistently
        blocks = []
        for f in range(20):
            rec = dict(
                valid=True, high=True, linked=True,
                actions={"ignore": "ignore", "badge": "ignore", "arm": "abstain"},
                losses={"ignore": 1.5, "badge": 1.5, "arm": 1.0},
                fixes={"ignore": 0, "badge": 0, "arm": 0},
                breaks={"ignore": 0, "badge": 0, "arm": 0},
            )
            blocks.append([rec])
        res = gr.grade_app(blocks, ("ignore", "badge", "arm"), "B")
        p = res["slices"]["weighted"]["paired_vs"]["ignore"]["arm"]
        self.assertAlmostEqual(p["point"], -0.5)
        self.assertLess(p["ci"][1], 0.0)
        self.assertAlmostEqual(p["without_strongest"], -0.5)


if __name__ == "__main__":
    unittest.main()
