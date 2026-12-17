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
        # Group every 3 teach words into one family (100 families of size 3), 80 distinct dev families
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

    def test_app_d_6class_separates_gap_id_other_and_lemma_on_gap(self):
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

        # 15-cost lemma-on-GAP penalty: when y0 is lemma and p(N_gap)=0.2, p(C)=0.8:
        # ignore costs 0.2 * 15 = 3.0 > abstain 2.0; whereas 4-class RBNC thinks ignore costs 0.2 * 5 = 1.0!
        a6, _, r6 = v380.app_d_bayes_action_from_6(
            "Publish", (0.0, 0.0, 0.2, 0.0, 0.0, 0.8), same_output=True, unresolved=False, y0_is_lemma=True,
        )
        a4, _, r4 = v380.app_d_bayes_action_from_4(
            "Publish", (0.0, 0.0, 0.2, 0.8), same_output=True, unresolved=False,
        )
        self.assertAlmostEqual(r6["ignore"], 3.0)
        self.assertAlmostEqual(r4["ignore"], 1.0)
        self.assertEqual(a6, "abstain")
        self.assertEqual(a4, "ignore")

    def test_gap_stress_refined6_beats_rbnc4_under_gap(self):
        res = v380.run_app_d_gap_stress()
        pub_30 = res["gap_30pct"]["Publish_unres"]
        self.assertLess(pub_30["refined6_tree"], pub_30["rbnc_4"])
        pub_res_30 = res["gap_30pct"]["Publish_res"]
        self.assertLess(pub_res_30["refined6_tree"], pub_res_30["rbnc_4"])


if __name__ == "__main__":
    unittest.main()
