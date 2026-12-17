"""Unit tests for Wave 3 changed-customer Application D (Two-Mode Lexicon Desk)."""
import unittest

import desk


class TestChangedUseDesk(unittest.TestCase):
    def test_python_scenarios_and_frozen_boundary(self):
        res = desk.run_python_scenarios()
        self.assertEqual(res["S1_mode_switch"]["review_action"], "abstain")
        self.assertEqual(res["S1_mode_switch"]["publish_action"], "escalate_gap")
        self.assertTrue(res["S4_ordinal_threshold_rejected"])
        self.assertEqual(res["S2_best_fallback_caught"]["best_bug_loss"], 15.0)
        self.assertEqual(res["S6_hostile_rejected"], 9)
        fb = res["frozen_kernel_boundary"]
        self.assertTrue(fb["rbnc_reprices_publish_flagged"])
        self.assertEqual(fb["rbnc_collapses_gap_id_other"]["publish_actions"],
                         ["escalate_gap", "escalate_identity", "abstain"])
        self.assertTrue(fb["frozen_noisy_rejects_gap_cells"])


if __name__ == "__main__":
    unittest.main()
