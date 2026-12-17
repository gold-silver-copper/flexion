"""Independent unit tests and anti-leakage controls for Wave 2 decision mechanisms."""
import math
from pathlib import Path
import unittest

import competition as comp
import consequence as cq
import contracts as ct
import grade as gr
import joint_robust as jr
import synthetic as syn


class TestWave2Competition(unittest.TestCase):
    def test_module_isolation_no_shadowing(self):
        here = Path(__file__).resolve().parent
        for mod in (comp, cq, ct, gr, jr, syn):
            self.assertEqual(Path(mod.__file__).resolve().parent, here)
        self.assertEqual(Path(comp.gr.__file__).resolve().parent, here)

    def test_open_candidates_preserves_y1_when_equal(self):
        y0 = ("a", "b", "c")
        crossed = [(("x",), ("y",), ("z",))]
        cands = comp.open_candidates_from_crossed(crossed, y0, y0, cap=4)
        self.assertEqual(cands[0], y0)
        self.assertEqual(cands[1], y0)
        self.assertEqual(cands[2], ("x", "y", "z"))

    def test_novel_atom_joint_acceptance_does_not_square(self):
        train = [("pelor", [["pelor"], ["peloru"], ["pelorun"], ["pelorus"], ["pelorum"], ["pelorur"], ["pelorul"]])]
        cm = jr.CoherentModel(train)
        atoms, _ = cm.build_bare_atoms("xyz")
        ni = next(i for i, a in enumerate(atoms) if a["kind"] == "N")
        y0 = ("xyzu", "xyzun", "xyzus")
        y1 = ("xyzu", "xyzun", "xyzum")
        masks = cm.candidate_masks("xyz", 1, (2, 3, 4), atoms, [y0, y1])
        self.assertAlmostEqual(masks["J0"][0][ni], masks["I"][0][ni])
        self.assertEqual(masks["J0"][1][ni], 0.0)

    def test_contracts_legality_and_mix_surcharge(self):
        with self.assertRaises(ValueError):
            ct.realized_loss("A", "kb0", True, True, same_output=True)
        with self.assertRaises(ValueError):
            ct.realized_loss("B", "kb1", False, True, same_output=False)
        self.assertEqual(ct.realized_loss("B", "ignore", False, False, m0=False), 5.0)
        self.assertEqual(ct.realized_loss("B", "ignore", False, False, m0=True), 7.0)
        self.assertEqual(ct.realized_loss("B", "trust", True, False, m1=False), 10.0)
        self.assertEqual(ct.realized_loss("B", "trust", True, False, m1=True), 12.0)
        self.assertEqual(ct.realized_loss("C", "trust", True, False, m1=False), 20.0)
        self.assertEqual(ct.realized_loss("C", "trust", True, False, m1=True), 22.0)

    def test_counterexamples_and_invented_sweep(self):
        data = syn.run_invented_sweep()
        self.assertTrue(data["singleton_robust_matches_3b"])
        self.assertEqual(data["mix_detection"]["marginal_mix_prob"], 0.0)
        self.assertGreater(data["mix_detection"]["coherent_mix_prob"], 0.0)
        self.assertEqual(data["counterexamples"]["2B_vs_2A_full_B_risk_fails_C"]["C_P_action"], "abstain")
        self.assertEqual(data["counterexamples"]["2B_vs_2A_full_B_risk_fails_C"]["C_Q_action"], "trust")

    def test_leak_sensitivity_control_and_dirichlet_d0(self):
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
        audit = gr.verify_leaking_feature_caught(cq.ConsequenceTree, leak_rows, clean_nll, base_features=cq.FEATURE_NAMES)
        self.assertTrue(audit["detected"])

        W = [[1.0 if i == j else 0.1 for j in range(4)] for i in range(4)]
        b = [0.2, 0.2, 0.0, 0.0]
        p_d0 = cq.apply_dirichlet(W, b, (0.0, 0.0, 0.3, 0.7), same_output=True)
        self.assertEqual(p_d0[0], 0.0)
        self.assertEqual(p_d0[1], 0.0)
        self.assertAlmostEqual(p_d0[2] + p_d0[3], 1.0)

    def test_bootstrap_and_gate(self):
        blocks = []
        for _ in range(20):
            rec = dict(
                valid=True, high=True, linked=True,
                actions={"ignore": "ignore", "badge": "ignore", "conseq_3d": "abstain"},
                losses={"ignore": 1.5, "badge": 1.5, "conseq_3d": 1.0},
                fixes={"ignore": 0, "badge": 0, "conseq_3d": 0},
                breaks={"ignore": 0, "badge": 0, "conseq_3d": 0},
            )
            blocks.append([rec])
        gB = gr.grade_app(blocks, ("ignore", "badge", "conseq_3d"), "B")
        gA = gr.grade_app(blocks, ("ignore", "badge", "conseq_3d"), "A")
        p = gB["slices"]["weighted"]["paired_vs"]["ignore"]["conseq_3d"]
        self.assertAlmostEqual(p["point"], -0.5)
        self.assertLess(p["ci"][1], 0.0)
        tracks = {
            "Vlexique": {"graded": {"B": gB, "A": gA}},
            "LatInfLexi": {"graded": {"B": gB, "A": gA}},
        }
        gate = gr.evaluate_gate(tracks, candidates=("conseq_3d",))
        self.assertTrue(gate["B"]["conseq_3d"]["passed"])
        self.assertEqual(gate["B"]["conseq_3d"]["passing_languages"], ["French", "Latin"])


if __name__ == "__main__":
    unittest.main()
