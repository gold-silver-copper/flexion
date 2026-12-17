"""Unit tests for Track 2 380-lexeme cross-fit & Application D 6-class refinement."""
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))

import verdict_380 as v380  # noqa: E402


class Verdict380Tests(unittest.TestCase):
    def test_outer_and_inner_folds_family_disjoint(self):
        teach = [f"t{i}" for i in range(300)]
        dev = [f"d{i}" for i in range(80)]
        groups = {f"t{i}": f"tfam{i // 3}" for i in range(300)}
        groups.update({f"d{i}": f"dfam{i}" for i in range(80)})

        outer = v380.build_outer_folds(teach, dev, groups)
        self.assertEqual(outer[0], dev)
        self.assertEqual(sum(len(f) for f in outer), 380)
        self.assertTrue(all(1 <= len(f) <= 80 for f in outer))
        for i in range(len(outer)):
            fi = {groups[x] for x in outer[i]}
            for j in range(i + 1, len(outer)):
                fj = {groups[x] for x in outer[j]}
                self.assertEqual(fi & fj, set())

        inner = v380.build_inner_folds(teach, groups, k_inner=6)
        self.assertEqual(len(inner), 6)
        seen = set()
        for fit, held in inner:
            self.assertEqual(len(fit) + len(held), 300)
            self.assertEqual({groups[x] for x in fit} & {groups[x] for x in held}, set())
            seen.update(held)
        self.assertEqual(len(seen), 300)

    def test_app_d_6class_separates_gap_id_other_and_boundary_cases(self):
        # Pure N_gap -> Publish unresolved escalates gap
        a_gap, l_gap, _ = v380.app_d_bayes_action_from_6(
            "Publish", (0.0, 0.0, 1.0, 0.0, 0.0, 0.0), same_output=False, unresolved=True,
        )
        self.assertEqual(a_gap, "escalate_gap")
        self.assertAlmostEqual(l_gap, 1.0)

        # Pure N_id -> Publish unresolved escalates identity
        a_id, l_id, _ = v380.app_d_bayes_action_from_6(
            "Publish", (0.0, 0.0, 0.0, 1.0, 0.0, 0.0), same_output=False, unresolved=True,
        )
        self.assertEqual(a_id, "escalate_identity")
        self.assertAlmostEqual(l_id, 1.0)

        # Pure N_other -> Publish unresolved abstains
        a_oth, l_oth, _ = v380.app_d_bayes_action_from_6(
            "Publish", (0.0, 0.0, 0.0, 0.0, 1.0, 0.0), same_output=False, unresolved=True,
        )
        self.assertEqual(a_oth, "abstain")
        self.assertAlmostEqual(l_oth, 2.0)

        # Unresolved same-output request with P(C)=1 and identity truth must escalate identity (loss 1 < abstain 2)!
        a_cid, l_cid, _ = v380.app_d_bayes_action_from_6(
            "Publish", (0.0, 0.0, 0.0, 0.0, 0.0, 1.0), same_output=True, unresolved=True,
            p_has_gap=0.0, p_has_id=1.0,
        )
        self.assertEqual(a_cid, "escalate_identity")
        self.assertAlmostEqual(l_cid, 1.0)

        # GAP-on-identity-only break: y0=lemma, y1=GAP, P(B)=1, identity-only truth -> Publish trust costs 6, not 10!
        _, _, r_gap_brk = v380.app_d_bayes_action_from_6(
            "Publish", (0.0, 1.0, 0.0, 0.0, 0.0, 0.0), same_output=False, unresolved=False,
            y0_is_lemma=True, y1_is_gap=True, p_has_gap=0.0, p_has_id=1.0, p_id_only_b=1.0,
        )
        self.assertAlmostEqual(r_gap_brk["trust"], 6.0)
        self.assertAlmostEqual(
            v380.app_d_realized_loss(
                "Publish", "trust", True, False, same_output=False, unresolved=False,
                is_id_only=True, has_id=True, y0_is_lemma=True, y1_is_gap=True,
            ),
            6.0,
        )

        # 15-cost lemma-on-GAP penalty: ignore costs 0.2 * 15 = 3.0 > abstain 2.0; 4-class thinks 1.0!
        a6, _, r6 = v380.app_d_bayes_action_from_6(
            "Publish", (0.0, 0.0, 0.2, 0.0, 0.0, 0.8), same_output=True, unresolved=False,
            y0_is_lemma=True, p_has_gap=0.2, p_has_id=0.0,
        )
        a4, _, r4 = v380.app_d_bayes_action_from_4(
            "Publish", (0.0, 0.0, 0.2, 0.8), same_output=True, unresolved=False,
        )
        self.assertAlmostEqual(r6["ignore"], 3.0)
        self.assertAlmostEqual(r4["ignore"], 1.0)
        self.assertEqual(a6, "abstain")
        self.assertEqual(a4, "ignore")

    def test_stress_rows_are_world_consistent_and_folds_balanced(self):
        rows = v380.sample_world_consistent_rows(0.30, 300, "test-world-consistency")
        by_fold = {0: [0, 0], 1: [0, 0], 2: [0, 0]}
        for r in rows:
            self.assertEqual(r["o0"], r["y0"] in r["accepted"])
            self.assertEqual(r["o1"], r["y1"] in r["accepted"])
            self.assertNotEqual(r["y0"], r["y1"])
            self.assertEqual(r["is_gap_only"], r["accepted"] == {"GAP"})
            self.assertEqual(r["is_id_only"], r["accepted"] == {"lemma"})
            by_fold[r["fold"]][int(r["feat"]["zrank"] == "1")] += 1
        # Every fold must contain BOTH defective-prone and regular rows!
        for f, counts in by_fold.items():
            self.assertGreater(counts[0], 0, f"fold {f} missing regular rows")
            self.assertGreater(counts[1], 0, f"fold {f} missing defective rows")

    def test_gap_stress_refined6_beats_rbnc4_under_gap(self):
        res = v380.run_app_d_gap_stress()
        pub_30 = res["gap_30pct"]["Publish_unres"]
        self.assertLess(pub_30["refined6_tree"], pub_30["rbnc_4"])
        pub_res_30 = res["gap_30pct"]["Publish_res"]
        self.assertLess(pub_res_30["refined6_tree"], pub_res_30["rbnc_4"])


if __name__ == "__main__":
    unittest.main()
