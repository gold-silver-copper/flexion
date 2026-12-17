"""Track 2 · Full 380-lexeme family-level cross-fitted verdict & Application D refined test.

Strictly uses ONLY the 380 exposed lexemes per track (300 teaching + 80 dev from
pilot.split) across Vlexique, Vlexique-phon, LatInfLexi, and PoliMorf.
Zero new data, zero sealed evaluation, zero reuse of consumed confirmation cohorts.

Primary question (pre-locked Wave 2 conjunctive gate):
  Do 8-cell `train_table` or 24-leaf `conseq_3d` pass the locked Wave 2 screening gate
  (App B >= 0.05 AND App A >= 0.02, 95% family-cluster CI < 0, without_strongest < 0,
  >= 2 distinct languages, zero clean regression and zero no-clue regression across
  B, A, C, C_prime) when evaluated strictly out-of-family across all 380 exposed lexemes
  at full 300-word grammar capacity with 6-fold (250-word) inner OOF?

Note on inner OOF protocol:
  Outer evaluation is 100% family-disjoint (no eval family ever enters `fit_keys`,
  `outer_pool`, `outer_rules`, `outer_joins`, `margin_median`, or any fitted arm).
  Inside `fit_keys` (300 words), inner `pool_j` follows frozen Wave 2 `competition.py`
  (`fit + held == 300`, as required by frozen `evidence_census --singles`).

Pre-declared secondary test (Application D refinement):
  Tests the minimal sufficient 6-class partition `(R, B, N_gap, N_id, N_other, C)`
  plus explicit `p_has_gap` / `p_has_id` rates and lemma-on-GAP-only event under
  Application D's Review and Publish contracts, matched identically in feature set,
  smoothing (`kappa=10.0`), and tree regularization (`min_leaf_weight=200.0`) to
  frozen `TrainTable` and `ConsequenceTree`.
"""
from collections import defaultdict
import json
import math
import os
from pathlib import Path
import random
import statistics
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
for _dir in ("inference", "pilot", "lab", "compatibility"):
    _p = str(ROOT / _dir)
    if _p not in sys.path:
        sys.path.append(_p)

from clues import SLOTS, TRACKS  # noqa: E402
from edge_profiles import align, routes_for, train_pool  # noqa: E402
import experiment  # noqa: E402
from one_question import TASKS  # noqa: E402
from pilot import N, families, order, split  # noqa: E402
import reliability as lab  # noqa: E402
from routes import Pool, Rules  # noqa: E402
from sources import CELLS, load  # noqa: E402

if sys.path[0] != str(HERE):
    sys.path.insert(0, str(HERE))
import consequence as cq  # noqa: E402
import contracts as ct  # noqa: E402
import grade as gr  # noqa: E402

for _mod in (cq, ct, gr):
    if Path(_mod.__file__).resolve().parent != HERE:
        raise ImportError(f"module path shadowing detected: {_mod.__file__}")

OUTCOMES_6 = ("R", "B", "N_gap", "N_id", "N_other", "C")
PUBLISH_TIE_ORDER = (
    "ignore", "abstain", "escalate_gap", "escalate_identity",
    "publish_flagged_01", "publish_flagged_10", "trust",
)
REVIEW_TIE_ORDER = ("ignore", "kb0", "kb1", "abstain", "trust")
NO_CLUE_APPS = ("B", "A", "C", "C_prime")


def require(cond, msg="verdict_380 invariant failed"):
    if not cond:
        raise ValueError(msg)


# ---------------------------------------------------------------------------
# 1. Family-disjoint outer (380 -> K folds <= 80) & inner (300 -> 6 folds)
# ---------------------------------------------------------------------------

def _pack_family_bins(keys, groups, k_bins, domain):
    """Deterministic largest-first bin packing of whole families into `k_bins` balanced folds."""
    by_fam = defaultdict(list)
    for x in keys:
        by_fam[groups[x]].append(x)
    fams = sorted(
        by_fam.keys(),
        key=lambda f: (-len(by_fam[f]), order(domain, str(f))),
    )
    bins = [[] for _ in range(k_bins)]
    for f in fams:
        idx = min(range(k_bins), key=lambda i: (len(bins[i]), i))
        bins[idx].extend(by_fam[f])
    return bins


def build_outer_folds(teach_keys, dev_roster, groups):
    """Partition the 380 exposed lexemes into family-disjoint outer folds, each <= 80.

    Fold 0 is ALWAYS exact `dev_roster` (80 distinct families, matching Wave 2 dev).
    Folds 1..K partition `teach_keys` (300 lexemes) by word family with every fold <= 80.
    """
    require(len(teach_keys) == N and len(set(teach_keys)) == N, f"expected {N} unique teach_keys")
    require(len(dev_roster) == 80 and len(set(dev_roster)) == 80, "expected 80 unique dev_roster")
    teach_fams = {groups[x] for x in teach_keys}
    dev_fams = {groups[x] for x in dev_roster}
    require(not (teach_fams & dev_fams), "teach/dev family overlap")

    teach_bins = None
    for k_teach in (4, 5, 6, 8):
        cand = _pack_family_bins(teach_keys, groups, k_teach, "verdict380-outer")
        if all(1 <= len(b) <= 80 for b in cand):
            teach_bins = cand
            break
    require(teach_bins is not None, "could not pack teach_keys into family-disjoint folds <= 80")

    outer = [list(dev_roster)] + teach_bins
    seen_x = set()
    seen_fams = set()
    for fold in outer:
        require(1 <= len(fold) <= 80, f"outer fold size out of bounds: {len(fold)}")
        fams = {groups[x] for x in fold}
        require(not (seen_fams & fams), "outer fold family overlap")
        seen_fams |= fams
        for x in fold:
            require(x not in seen_x, "duplicate lexeme across outer folds")
            seen_x.add(x)
    require(len(seen_x) == N + 80, f"expected {N + 80} total exposed lexemes, got {len(seen_x)}")
    return outer


def build_inner_folds(fit_keys, groups, k_inner=6):
    """Partition 300 training lexemes into `k_inner` family-disjoint folds (fit + held == 300)."""
    require(len(fit_keys) == N and len(set(fit_keys)) == N, f"expected {N} fit keys")
    bins = _pack_family_bins(fit_keys, groups, k_inner, "verdict380-inner")
    out = []
    for held in bins:
        require(len(held) >= 1, "empty inner fold")
        held_set = set(held)
        fit = [x for x in fit_keys if x not in held_set]
        require(len(fit) + len(held) == N, "inner fold size sum != 300")
        require(not ({groups[x] for x in fit} & {groups[x] for x in held}), "inner fold family overlap")
        out.append((fit, held))
    return out


# ---------------------------------------------------------------------------
# 2. Pre-declared Secondary Application D 6-class refinement + escalation rates
# ---------------------------------------------------------------------------

def outcome_index_6(o0, o1, is_gap_only=False, is_id_only=False):
    """Map booleans to 6-class partition (R, B, N_gap, N_id, N_other, C)."""
    if o1 and not o0:
        return 0  # R
    if o0 and not o1:
        return 1  # B
    if o0 and o1:
        return 5  # C
    if is_gap_only:
        return 2  # N_gap
    if is_id_only:
        return 3  # N_id
    return 4      # N_other


def app_d_realized_loss(
    mode, action, o0, o1, same_output=False, unresolved=False,
    is_gap_only=False, is_id_only=False, has_gap=False, has_id=False,
    y0_is_lemma=False, y1_is_lemma=False, y0_is_gap=False, y1_is_gap=False,
):
    """Exact Application D realized loss (matching desk.py) for Review or Publish mode."""
    if action == "trust" and same_output:
        action = "ignore"
    if mode == "Review":
        if action == "ignore":
            if o0:
                return 0.0
            return 3.0 if (y0_is_lemma and is_gap_only) else 2.0
        if action == "trust":
            if o1:
                return 0.0
            if y1_is_lemma and is_gap_only:
                return 3.0
            return 3.0 if (o0 and not same_output) else 2.0
        if action == "kb0":
            return 0.1 if o0 else (0.5 if o1 else 2.1)
        if action == "kb1":
            return 0.1 if o1 else (0.5 if o0 else 2.1)
        if action == "abstain":
            return 1.0
        raise ValueError(f"illegal Review action {action!r}")

    if mode == "Publish":
        if unresolved and action in ("ignore", "trust"):
            raise ValueError(f"single-commit {action!r} illegal when unresolved=True")
        if action == "ignore":
            if o0:
                return 0.0
            if y0_is_lemma and is_gap_only:
                return 15.0
            if y0_is_gap and is_id_only:
                return 6.0
            return 5.0
        if action == "trust":
            if o1:
                return 0.0
            if y1_is_lemma and is_gap_only:
                return 15.0
            if y1_is_gap and is_id_only:
                return 6.0
            return 10.0 if (o0 and not same_output) else 5.0
        if action == "publish_flagged_01":
            return 1.0 if o0 else (2.0 if o1 else 9.0)
        if action == "publish_flagged_10":
            return 1.0 if o1 else (2.0 if o0 else 9.0)
        if action == "escalate_gap":
            return 1.0 if has_gap else 3.0
        if action == "escalate_identity":
            return 1.0 if has_id else 3.0
        if action == "abstain":
            return 2.0
        raise ValueError(f"illegal Publish action {action!r}")
    raise ValueError(f"unknown mode {mode!r}")


def app_d_bayes_action_from_6(
    mode, probs6, same_output=False, unresolved=False,
    y0_is_lemma=False, y1_is_lemma=False, y0_is_gap=False, y1_is_gap=False,
    p_has_gap=None, p_has_id=None, p_gap_only_r=0.0, p_gap_only_b=0.0, p_id_only_b=0.0,
):
    """Exact Bayes-optimal Application D action from 6-class probs (R, B, N_gap, N_id, N_other, C)
    plus explicit escalation rates (`p_has_gap`, `p_has_id`) and mixed-type boundary events.

    Matches `desk.py:eval_entry_loss_in_world` exactly, including:
      - lemma-on-GAP-only penalty (15 in Publish, 3 in Review)
      - GAP-on-identity-only penalty (6 in Publish, overriding break cost 10 on `B`!)
      - `escalate_gap` / `escalate_identity` even when `P(C) > 0` or `P(R)+P(B) > 0`.
    """
    pR, pB, pNg, pNi, pNo, pC = probs6
    pN = pNg + pNi + pNo
    pg_tot = pNg if p_has_gap is None else float(p_has_gap)
    pi_tot = pNi if p_has_id is None else float(p_has_id)

    if mode == "Review":
        order_acts = REVIEW_TIE_ORDER
        legal = [a for a in order_acts if not (same_output and a in ("kb0", "kb1", "trust"))]
        risks = {}
        for a in legal:
            if a == "ignore":
                g0 = (pNg + p_gap_only_r) if y0_is_lemma else 0.0
                risks[a] = 2.0 * (pR + pN) + 1.0 * g0
            elif a == "trust":
                # On B with gap_only, cost is 3.0 (already equals break 3.0); on N_gap it is 3.0 (+1 over 2.0).
                risks[a] = 3.0 * pB + 2.0 * pN + (1.0 * pNg if y1_is_lemma else 0.0)
            elif a == "kb0":
                risks[a] = 0.5 * pR + 0.1 * (pB + pC) + 2.1 * pN
            elif a == "kb1":
                risks[a] = 0.1 * (pR + pC) + 0.5 * pB + 2.1 * pN
            elif a == "abstain":
                risks[a] = 1.0
    elif mode == "Publish":
        order_acts = PUBLISH_TIE_ORDER
        legal = []
        for a in order_acts:
            if unresolved and a in ("ignore", "trust"):
                continue
            if same_output and a in ("publish_flagged_01", "publish_flagged_10", "trust"):
                continue
            legal.append(a)
        risks = {}
        for a in legal:
            if a == "ignore":
                g0 = (pNg + p_gap_only_r) if y0_is_lemma else 0.0
                id0 = pNi if y0_is_gap else 0.0
                risks[a] = 5.0 * (pR + pN) + 10.0 * g0 + 1.0 * id0
            elif a == "trust":
                # Matches desk.py:267-271:
                #   if y1_is_lemma and is_gap_only -> 15 (on N_gap: +10 over 5; on B: +5 over 10)
                #   elif y1_is_gap and is_id_only  -> 6  (on N_id: +1 over 5; on B: -4 vs break 10!)
                #   else                           -> 10 on B, 5 on N
                g1_n = pNg if y1_is_lemma else 0.0
                g1_b = p_gap_only_b if y1_is_lemma else 0.0
                id1_n = pNi if y1_is_gap else 0.0
                id1_b = p_id_only_b if y1_is_gap else 0.0
                risks[a] = 10.0 * pB + 5.0 * pN + 10.0 * g1_n + 5.0 * g1_b + 1.0 * id1_n - 4.0 * id1_b
            elif a == "publish_flagged_01":
                risks[a] = 2.0 * pR + 1.0 * (pB + pC) + 9.0 * pN
            elif a == "publish_flagged_10":
                risks[a] = 1.0 * (pR + pC) + 2.0 * pB + 9.0 * pN
            elif a == "escalate_gap":
                risks[a] = 1.0 * pg_tot + 3.0 * (1.0 - pg_tot)
            elif a == "escalate_identity":
                risks[a] = 1.0 * pi_tot + 3.0 * (1.0 - pi_tot)
            elif a == "abstain":
                risks[a] = 2.0
    else:
        raise ValueError(f"unknown mode {mode!r}")

    best_a, best_l = None, None
    for a in legal:
        val = risks[a]
        if best_l is None or val < best_l - 1e-12:
            best_a, best_l = a, val
    return best_a, best_l, risks


def app_d_bayes_action_from_4(mode, probs4, same_output=False, unresolved=False):
    """Baseline frozen 4-class RBNC decision under Application D (cannot see N_gap/N_id/has_gap/has_id)."""
    pR, pB, pN, pC = probs4
    return app_d_bayes_action_from_6(
        mode, (pR, pB, 0.0, 0.0, pN, pC),
        same_output=same_output, unresolved=unresolved,
        p_has_gap=0.0, p_has_id=0.0,
    )


class RefinedTrainTable:
    """8-cell empirical table matching `cq.TrainTable` EXACTLY in key & smoothing (`kappa=10.0`),
    extending its 4-class output to 6-class `(R, B, N_gap, N_id, N_other, C)` + `(p_has_gap, p_has_id)`."""

    def __init__(self, kappa=10.0):
        self.kappa = float(kappa)
        self.global_p = (1.0 / 6.0,) * 6
        self.global_gap = 0.0
        self.global_id = 0.0
        self.cells = {}
        self.stats = {"stored_numbers": 0}

    @staticmethod
    def _key(feat):
        # Exact match to consequence.TrainTable._key!
        return (int(feat["d"] > 0), int(feat["high"]), int(feat["zrank"] != "unlinked"))

    def fit(self, rows):
        g = [0.0] * 6
        g_gap, g_id, gs = 0.0, 0.0, 0.0
        for r in rows:
            w = r["weight"]
            g[r["outcome6"]] += w
            g_gap += w * float(r.get("has_gap", r["outcome6"] == 2))
            g_id += w * float(r.get("has_id", r["outcome6"] == 3))
            gs += w
        self.global_p = tuple(x / gs for x in g) if gs > 0 else (1.0 / 6.0,) * 6
        self.global_gap = g_gap / gs if gs > 0 else 0.0
        self.global_id = g_id / gs if gs > 0 else 0.0

        buckets = defaultdict(lambda: [[0.0] * 6, 0.0, 0.0])
        for r in rows:
            w = r["weight"]
            b = buckets[self._key(r["feat"])]
            b[0][r["outcome6"]] += w
            b[1] += w * float(r.get("has_gap", r["outcome6"] == 2))
            b[2] += w * float(r.get("has_id", r["outcome6"] == 3))
        self.cells = {}
        for k, (cnts, bg, bi) in buckets.items():
            tot_raw = sum(cnts)
            tot = tot_raw + self.kappa
            pg = (bg + self.kappa * self.global_gap) / tot
            pi = (bi + self.kappa * self.global_id) / tot
            if k[0] == 0:
                sub = [cnts[2], cnts[3], cnts[4], cnts[5]]
                g_sub = [self.global_p[2], self.global_p[3], self.global_p[4], self.global_p[5]]
                gs_sub = sum(g_sub)
                g_sub = [v / gs_sub for v in g_sub] if gs_sub > 0 else [0.25] * 4
                sub_tot = sum(sub) + self.kappa
                probs = [(sub[i] + self.kappa * g_sub[i]) / sub_tot for i in range(4)]
                p6 = (0.0, 0.0, probs[0], probs[1], probs[2], probs[3])
            else:
                p6 = tuple((cnts[j] + self.kappa * self.global_p[j]) / tot for j in range(6))
            self.cells[k] = (p6, pg, pi)
        self.stats["stored_numbers"] = len(self.cells) * 8
        return self

    def predict(self, feat):
        p6, pg, pi = self.cells.get(self._key(feat), (self.global_p, self.global_gap, self.global_id))
        if feat["d"] == 0:
            sub = p6[2:]
            s = sum(sub)
            p6 = (0.0, 0.0) + (tuple(v / s for v in sub) if s > 0 else (0.25, 0.25, 0.25, 0.25))
        return p6, pg, pi


class _Node6:
    __slots__ = ("depth", "split_feat", "children", "probs6", "p_gap", "p_id", "rows")

    def __init__(self, depth, rows, probs6, p_gap, p_id):
        self.depth = depth
        self.split_feat = None
        self.children = {}
        self.probs6 = probs6
        self.p_gap = p_gap
        self.p_id = p_id
        self.rows = rows


class RefinedConsequenceTree:
    """Shallow <=24-leaf tree matching `cq.ConsequenceTree` EXACTLY in regularization
    (`max_leaves=24, max_depth=4, min_leaf_weight=200.0`), predicting 6-class probs + `(p_has_gap, p_has_id)`."""

    def __init__(
        self, feature_names=cq.FEATURE_NAMES, max_leaves=cq.MAX_LEAVES,
        max_depth=4, min_leaf_weight=cq.MIN_LEAF_WEIGHT, min_gain=1e-4,
    ):
        self.feature_names = tuple(feature_names)
        self.max_leaves = max_leaves
        self.max_depth = max_depth
        self.min_leaf_weight = float(min_leaf_weight)
        self.min_gain = float(min_gain)
        self.kappa = 24.0
        self.root = None
        self.stats = {"leaves": 0, "kappa": 24.0, "stored_numbers": 0}

    @staticmethod
    def _stats(rows):
        c = [0.0] * 6
        bg, bi = 0.0, 0.0
        for r in rows:
            w = r["weight"]
            c[r["outcome6"]] += w
            bg += w * float(r.get("has_gap", r["outcome6"] == 2))
            bi += w * float(r.get("has_id", r["outcome6"] == 3))
        return c, bg, bi

    @staticmethod
    def _smooth(cnts, bg, bi, prior6, prior_g, prior_i, kappa):
        tot = sum(cnts) + kappa
        if tot <= 0.0:
            return prior6, prior_g, prior_i
        p6 = tuple((cnts[j] + kappa * prior6[j]) / tot for j in range(6))
        return p6, (bg + kappa * prior_g) / tot, (bi + kappa * prior_i) / tot

    @staticmethod
    def _nll6(cnts, probs):
        return -sum(cnts[j] * math.log(max(probs[j], 1e-12)) for j in range(6))

    def _fit_structure(self, rows, kappa):
        gc, gg, gi = self._stats(rows)
        gs = sum(gc)
        g_prior = tuple(x / gs for x in gc) if gs > 0 else (1.0 / 6.0,) * 6
        g_pg = gg / gs if gs > 0 else 0.0
        g_pi = gi / gs if gs > 0 else 0.0
        rp, rpg, rpi = self._smooth(gc, gg, gi, g_prior, g_pg, g_pi, kappa)
        root = _Node6(0, rows, rp, rpg, rpi)

        g0 = [r for r in rows if r["feat"]["d"] == 0]
        g1 = [r for r in rows if r["feat"]["d"] > 0]
        leaves = []
        if g0 and g1:
            root.split_feat = "_d_zero"
            for key, grp in ((0, g0), (1, g1)):
                cc, cg, ci = self._stats(grp)
                cp, cpg, cpi = self._smooth(cc, cg, ci, rp, rpg, rpi, kappa)
                ch = _Node6(1, grp, cp, cpg, cpi)
                root.children[key] = ch
                leaves.append(ch)
        else:
            leaves.append(root)

        while len(leaves) < self.max_leaves:
            best_gain = self.min_gain
            best_plan = None
            for idx, leaf in enumerate(leaves):
                if leaf.depth >= self.max_depth:
                    continue
                base_c, _, _ = self._stats(leaf.rows)
                base_loss = self._nll6(base_c, leaf.probs6)
                for fname in self.feature_names:
                    groups_f = defaultdict(list)
                    for r in leaf.rows:
                        groups_f[r["feat"][fname]].append(r)
                    if len(groups_f) < 2:
                        continue
                    if len(leaves) - 1 + len(groups_f) > self.max_leaves:
                        continue
                    if any(sum(r["weight"] for r in g) < self.min_leaf_weight for g in groups_f.values()):
                        continue
                    ch_loss = 0.0
                    ch_params = {}
                    for v, g in groups_f.items():
                        cc, cg, ci = self._stats(g)
                        cp, cpg, cpi = self._smooth(cc, cg, ci, leaf.probs6, leaf.p_gap, leaf.p_id, kappa)
                        ch_params[v] = (cp, cpg, cpi)
                        ch_loss += self._nll6(cc, cp)
                    gain = (base_loss - ch_loss) / max(gs, 1.0)
                    if gain > best_gain:
                        best_gain = gain
                        best_plan = (idx, leaf, fname, groups_f, ch_params)
            if best_plan is None:
                break
            idx, leaf, fname, groups_f, ch_params = best_plan
            leaf.split_feat = fname
            new_ch = []
            for v, g in sorted(groups_f.items(), key=lambda kv: str(kv[0])):
                cp, cpg, cpi = ch_params[v]
                ch = _Node6(leaf.depth + 1, g, cp, cpg, cpi)
                leaf.children[v] = ch
                new_ch.append(ch)
            leaves[idx:idx + 1] = new_ch

        def strip(node):
            node.rows = None
            for ch in node.children.values():
                strip(ch)
        strip(root)
        return root, len(leaves)

    def _walk(self, node, feat):
        while node.split_feat is not None:
            val = int(feat["d"] > 0) if node.split_feat == "_d_zero" else feat[node.split_feat]
            nxt = node.children.get(val)
            if nxt is None:
                break
            node = nxt
        return node

    def _predict_from_root(self, root, feat):
        leaf = self._walk(root, feat)
        p = leaf.probs6
        if feat["d"] == 0:
            sub = p[2:]
            s = sum(sub)
            p = (0.0, 0.0) + (tuple(v / s for v in sub) if s > 0 else (0.25, 0.25, 0.25, 0.25))
        return p, leaf.p_gap, leaf.p_id

    def fit_with_lofo(self, rows, kappas=cq.KAPPAS):
        folds = sorted({r["fold"] for r in rows})
        if len(folds) < 2:
            self.kappa = kappas[len(kappas) // 2]
            self.root, n_leaves = self._fit_structure(rows, self.kappa)
        else:
            best_k, best_score = None, None
            for k in kappas:
                tot = 0.0
                for f in folds:
                    tr = [r for r in rows if r["fold"] != f]
                    va = [r for r in rows if r["fold"] == f]
                    rf, _ = self._fit_structure(tr, k)
                    for r in va:
                        p6, _, _ = self._predict_from_root(rf, r["feat"])
                        tot -= r["weight"] * math.log(max(p6[r["outcome6"]], 1e-12))
                if best_score is None or tot < best_score - 1e-12:
                    best_score = tot
                    best_k = k
            self.kappa = best_k
            self.root, n_leaves = self._fit_structure(rows, self.kappa)
        self.stats["leaves"] = n_leaves
        self.stats["kappa"] = self.kappa
        self.stats["stored_numbers"] = n_leaves * 8
        return self

    def predict(self, feat):
        return self._predict_from_root(self.root, feat)


# ---------------------------------------------------------------------------
# 3. Core 380-lexeme cross-fit engine
# ---------------------------------------------------------------------------

def _singles_projections(train, held_obs):
    inputs = [(x, [[]] + [[(s, z_map[s])] for s in SLOTS]) for x, z_map in held_obs]
    rows = experiment.process(
        [experiment.BINARY, "--singles"],
        [CELLS, [cells for _, cells in train], inputs],
    )
    return {x: align(r) for (x, _), r in zip(held_obs, rows, strict=True)}


def build_inner_oof_rows(table, fit_keys, groups, k_inner=6):
    """K-fold family-excluded teaching OOF strictly inside `fit_keys` (300 words; 250 fit / 50 held).

    Follows frozen Wave 2 `competition.py:194-206` for `pool_j` inside `fit_keys`;
    no outer evaluation family ever enters `fit_keys`.
    """
    import joins

    fold_splits = build_inner_folds(fit_keys, groups, k_inner=k_inner)
    fold_data = []
    for fold_idx, (fit_j, held_j) in enumerate(fold_splits):
        train_j = [(x, table[x]) for x in fit_j]
        rules_j = Rules(train_j)
        joins_j = joins.Model(train_j)
        possible = {(x, s): lab.support(joins_j, x, s) for x in held_j for s in SLOTS}
        observed = {(x, s): lab.reports(x, possible[x, s], table[x][s]) for x in held_j for s in SLOTS}
        true_obs = [(x, {s: observed[x, s][0] for s in SLOTS}) for x in held_j]
        false_obs = [(x, {s: observed[x, s][1] for s in SLOTS}) for x in held_j]
        ranks_true = _singles_projections(train_j, true_obs)
        ranks_false = _singles_projections(train_j, false_obs)
        fold_data.append(dict(
            fold=fold_idx, held_keys=held_j, rules=rules_j,
            possible=possible, observed=observed,
            ranks_true=ranks_true, ranks_false=ranks_false,
        ))

    raw_items = []
    oof_ignore_ok = 0.0
    oof_trust_ok = 0.0
    oof_n = 0.0

    for fd in fold_data:
        fold_idx = fd["fold"]
        pool_j = Pool()
        for other in fold_data:
            if other["fold"] == fold_idx:
                continue
            r_other = other["rules"]
            for x in other["held_keys"]:
                cells = table[x]
                ranked = other["ranks_true"][x]
                for t in SLOTS:
                    for s in range(7):
                        if t != s:
                            clue = (s, cells[s][0]) if s else None
                            pool_j.observe(t, s, routes_for(r_other, ranked, x, t, clue), cells[t])

        rules_j = fd["rules"]
        for x in fd["held_keys"]:
            cells = table[x]
            for s in SLOTS:
                poss = fd["possible"][x, s]
                for valid in (True, False):
                    z = fd["observed"][x, s][int(not valid)]
                    ranks = fd["ranks_true"][x] if valid else fd["ranks_false"][x]
                    menu_size = len(lab.menu(x, poss, z))
                    heads = {}
                    margins = {}
                    y0_by_t = {}
                    y1_by_t = {}
                    for t in SLOTS:
                        if t == s:
                            continue
                        supplied = routes_for(rules_j, ranks, x, t, (s, z))
                        plain = routes_for(rules_j, ranks, x, t, None)
                        trust = pool_j.rank(t, s, supplied)
                        ignore = pool_j.rank(t, 0, plain)
                        heads[t] = {k: (v[0] if v else "") for k, v in supplied.items()}
                        scored = cq.pool_rates(pool_j, t, s, supplied)
                        require([f for f, _, _ in scored] == trust, "OOF Pool rate ranking drift")
                        margins[t] = (scored[0][1] - scored[1][1]) if len(scored) >= 2 else 1.0
                        y0_by_t[t] = ignore[0]
                        y1_by_t[t] = trust[0]
                    for ts in TASKS:
                        if s in ts:
                            continue
                        y0 = tuple(y0_by_t[t] for t in ts)
                        y1 = tuple(y1_by_t[t] for t in ts)
                        o0 = all(y0[j] in cells[t] for j, t in enumerate(ts))
                        o1 = all(y1[j] in cells[t] for j, t in enumerate(ts))
                        has_id = any(x in cells[t] for t in ts)
                        is_id_only = all(set(cells[t]) == {x} for t in ts)
                        d = sum(1 for a, b in zip(y0, y1) if a != b)
                        mval = min(margins[t] for t in ts) if d == 0 else min(
                            margins[t] for a, b, t in zip(y0, y1, ts) if a != b
                        )
                        for high in (True, False):
                            w = 3.0 if valid == high else 1.0
                            oof_ignore_ok += int(o0) * w
                            oof_trust_ok += int(o1) * w
                            oof_n += w
                            raw_items.append(dict(
                                fold=fold_idx,
                                z=z, high=high, possible=poss, menu_size=menu_size,
                                y0=y0, y1=y1, heads=heads, margins=margins, ts=ts, mval=mval,
                                outcome=ct.outcome_index(o0, o1),
                                outcome6=outcome_index_6(o0, o1, is_gap_only=False, is_id_only=has_id),
                                has_gap=False, has_id=has_id, is_id_only=is_id_only,
                                weight=w, valid=valid,
                            ))

    margin_median = statistics.median(it["mval"] for it in raw_items)
    oof_rows = []
    for it in raw_items:
        feat = cq.extract_features(
            it["z"], it["high"], it["possible"], it["menu_size"],
            it["y0"], it["y1"], it["heads"], it["margins"], it["ts"], margin_median,
        )
        oof_rows.append(dict(
            fold=it["fold"], feat=feat,
            outcome=it["outcome"], outcome6=it["outcome6"],
            has_gap=it["has_gap"], has_id=it["has_id"],
            weight=it["weight"], valid=it["valid"],
        ))
    stats = dict(
        k_inner=k_inner,
        margin_median=round(margin_median, 6),
        oof_ignore_rate=round(oof_ignore_ok / oof_n, 6),
        oof_trust_rate=round(oof_trust_ok / oof_n, 6),
    )
    return oof_rows, margin_median, stats


def run_track_380(name, table, teach_keys, dev_roster, groups, k_inner=6):
    """Run full 380-lexeme family-disjoint outer cross-fit on one authorized track."""
    import joins

    t0 = time.monotonic()
    outer_folds = build_outer_folds(teach_keys, dev_roster, groups)
    pool_380 = list(teach_keys) + list(dev_roster)
    require(len(pool_380) == N + 80 and len(set(pool_380)) == N + 80)

    APPS = ("B", "C", "A", "C_prime", "forced_B")
    ARM_NAMES = ("ignore", "trust", "badge", "abstain", "train_table", "conseq_3d")
    APP_D_ARMS = ("ignore", "abstain", "rbnc_table", "rbnc_3d", "refined6_table", "refined6_3d")

    by_family_app = {app: defaultdict(list) for app in APPS}
    by_family_bare = {app: defaultdict(list) for app in NO_CLUE_APPS}
    by_family_app_d = {k: defaultdict(list) for k in ("Publish_res", "Publish_unres", "Review")}
    dev_blocks_app = {app: [] for app in APPS}

    calib_records = []
    fold_diagnostics = []
    n_split_counts = defaultdict(float)
    eval_ignore_ok = 0.0
    eval_trust_ok = 0.0
    eval_w_tot = 0.0

    for fold_idx, eval_keys in enumerate(outer_folds):
        t_f0 = time.monotonic()
        eval_set = set(eval_keys)
        rem = [x for x in pool_380 if x not in eval_set]
        if fold_idx == 0:
            fit_keys = list(teach_keys)
            pad_keys = []
        else:
            rem_ordered = sorted(rem, key=lambda x: order(f"verdict380-fit-{fold_idx}", x))
            fit_keys = rem_ordered[:N]
            pad_keys = rem_ordered[N:]
        query_keys = list(eval_keys) + pad_keys
        require(len(fit_keys) == N and len(query_keys) == 80, "outer dimensions mismatch")
        require(not (set(fit_keys) & set(query_keys)), "fit/query overlap")
        require(
            not ({groups[x] for x in fit_keys} & {groups[x] for x in eval_keys}),
            f"outer fold {fold_idx}: family leakage between fit and eval!",
        )

        oof_rows, margin_median, oof_stats = build_inner_oof_rows(
            table, fit_keys, groups, k_inner=k_inner,
        )
        arm1b = cq.TrainTable().fit(oof_rows)
        arm2b = cq.ConsequenceTree(mode="3d").fit_with_lofo(oof_rows)
        arm1b_6 = RefinedTrainTable().fit(oof_rows)
        arm2b_6 = RefinedConsequenceTree().fit_with_lofo(oof_rows)

        train_k = [(x, table[x]) for x in fit_keys]
        outer_pool = train_pool(experiment.BINARY, table, fit_keys, groups)
        outer_rules = Rules(train_k)
        outer_joins = joins.Model(train_k)

        possible = {(x, s): lab.support(outer_joins, x, s) for x in query_keys for s in SLOTS}
        observed = {(x, s): lab.reports(x, possible[x, s], table[x][s]) for x in query_keys for s in SLOTS}
        true_obs = [(x, {s: observed[x, s][0] for s in SLOTS}) for x in query_keys]
        false_obs = [(x, {s: observed[x, s][1] for s in SLOTS}) for x in query_keys]
        ranks_true = _singles_projections(train_k, true_obs)
        ranks_false = _singles_projections(train_k, false_obs)

        f_ign_ok = 0.0
        f_tru_ok = 0.0
        f_w_tot = 0.0

        for x in eval_keys:
            fam_id = groups[x]
            cells = table[x]
            dev_rec = {app: [] for app in APPS}

            # No-clue bare contract check across ALL of B, A, C, C_prime!
            # Absent-clue proxy: d == 0, high=False, unlinked; constant channel weight cancels in mean.
            bare_ranks = ranks_true[x]
            bare_y0_by_t = {}
            bare_heads = {}
            bare_margins = {}
            for t in SLOTS:
                plain = routes_for(outer_rules, bare_ranks, x, t, None)
                ignore = outer_pool.rank(t, 0, plain)
                bare_y0_by_t[t] = ignore[0]
                bare_heads[t] = {k: (v[0] if v else "") for k, v in plain.items()}
                scored = cq.pool_rates(outer_pool, t, 0, plain)
                bare_margins[t] = (scored[0][1] - scored[1][1]) if len(scored) >= 2 else 1.0
            for ts in TASKS:
                y0 = tuple(bare_y0_by_t[t] for t in ts)
                o0 = all(y0[j] in cells[t] for j, t in enumerate(ts))
                feat_bare = cq.extract_features(
                    "", False, [], 1, y0, y0, bare_heads, bare_margins, ts, margin_median,
                )
                p1_b = arm1b.predict_probs(feat_bare)
                p2_b = arm2b.predict_probs(feat_bare)
                for app in NO_CLUE_APPS:
                    a1 = ct.bayes_action_from_rbnc(app, p1_b, same_output=True)[0]
                    a2 = ct.bayes_action_from_rbnc(app, p2_b, same_output=True)[0]
                    by_family_bare[app][fam_id].append(dict(
                        valid=True, high=True, linked=False,
                        actions={"ignore": "ignore", "abstain": "abstain", "train_table": a1, "conseq_3d": a2},
                        losses={
                            "ignore": ct.realized_loss(app, "ignore", o0, o0, same_output=True),
                            "abstain": ct.realized_loss(app, "abstain", o0, o0, same_output=True),
                            "train_table": ct.realized_loss(app, a1, o0, o0, same_output=True),
                            "conseq_3d": ct.realized_loss(app, a2, o0, o0, same_output=True),
                        },
                    ))

            # Clue-bearing evaluation (6 slots x 2 valid x 2 high x 10 triples = 240 requests)
            for s in SLOTS:
                poss = possible[x, s]
                for valid in (True, False):
                    z = observed[x, s][int(not valid)]
                    linked = z in poss
                    ranks = ranks_true[x] if valid else ranks_false[x]
                    menu = lab.menu(x, poss, z)
                    menu_size = len(menu)
                    heads = {}
                    margins = {}
                    y0_by_t = {}
                    y1_by_t = {}
                    for t in SLOTS:
                        if t == s:
                            continue
                        supplied = routes_for(outer_rules, ranks, x, t, (s, z))
                        plain = routes_for(outer_rules, ranks, x, t, None)
                        trust = outer_pool.rank(t, s, supplied)
                        ignore = outer_pool.rank(t, 0, plain)
                        heads[t] = {k: (v[0] if v else "") for k, v in supplied.items()}
                        scored = cq.pool_rates(outer_pool, t, s, supplied)
                        require([f for f, _, _ in scored] == trust, "outer Pool rate ranking drift")
                        margins[t] = (scored[0][1] - scored[1][1]) if len(scored) >= 2 else 1.0
                        y0_by_t[t] = ignore[0]
                        y1_by_t[t] = trust[0]

                    for ts in TASKS:
                        if s in ts:
                            continue
                        y0 = tuple(y0_by_t[t] for t in ts)
                        y1 = tuple(y1_by_t[t] for t in ts)
                        same_01 = (y0 == y1)
                        o0 = all(y0[j] in cells[t] for j, t in enumerate(ts))
                        o1 = all(y1[j] in cells[t] for j, t in enumerate(ts))
                        has_id = any(x in cells[t] for t in ts)
                        is_id_only = all(set(cells[t]) == {x} for t in ts)
                        outcome = ct.outcome_index(o0, o1)
                        outcome6 = outcome_index_6(o0, o1, is_gap_only=False, is_id_only=has_id)

                        for high in (True, False):
                            w_chan = 3.0 if valid == high else 1.0
                            f_ign_ok += int(o0) * w_chan
                            f_tru_ok += int(o1) * w_chan
                            f_w_tot += w_chan
                            eval_ignore_ok += int(o0) * w_chan
                            eval_trust_ok += int(o1) * w_chan
                            eval_w_tot += w_chan
                            n_split_counts[OUTCOMES_6[outcome6]] += w_chan

                            feat = cq.extract_features(
                                z, high, poss, menu_size,
                                y0, y1, heads, margins, ts, margin_median,
                            )
                            p1 = arm1b.predict_probs(feat)
                            p2 = arm2b.predict_probs(feat)
                            p1_6, pg1, pi1 = arm1b_6.predict(feat)
                            p2_6, pg2, pi2 = arm2b_6.predict(feat)
                            calib_records.append(dict(
                                valid=valid, high=high, outcome=outcome,
                                probs=dict(train_table=p1, conseq_3d=p2),
                            ))

                            for app in APPS:
                                acts = {
                                    "ignore": "ignore",
                                    "trust": "ignore" if same_01 else "trust",
                                    "badge": (
                                        ("ignore" if same_01 else ("kb1" if high else "kb0"))
                                        if app in ("A", "C_prime")
                                        else ("trust" if (high and not same_01) else "ignore")
                                    ),
                                    "abstain": "ignore" if app == "forced_B" else "abstain",
                                    "train_table": ct.bayes_action_from_rbnc(app, p1, same_01)[0],
                                    "conseq_3d": ct.bayes_action_from_rbnc(app, p2, same_01)[0],
                                }
                                if app in ("A", "C_prime"):
                                    acts["both"] = "ignore" if same_01 else "kb1"
                                losses = {
                                    aname: ct.realized_loss(app, act, o0, o1, same_output=same_01)
                                    for aname, act in acts.items()
                                }
                                rec = dict(valid=valid, high=high, linked=linked, actions=acts, losses=losses)
                                by_family_app[app][fam_id].append(rec)
                                if fold_idx == 0:
                                    dev_rec[app].append(rec)

                            for d_key, d_mode, d_unres in (
                                ("Publish_res", "Publish", False),
                                ("Publish_unres", "Publish", True),
                                ("Review", "Review", False),
                            ):
                                d_acts = {
                                    "ignore": "abstain" if d_unres else "ignore",
                                    "abstain": "abstain",
                                    "rbnc_table": app_d_bayes_action_from_4(d_mode, p1, same_01, d_unres)[0],
                                    "rbnc_3d": app_d_bayes_action_from_4(d_mode, p2, same_01, d_unres)[0],
                                    "refined6_table": app_d_bayes_action_from_6(
                                        d_mode, p1_6, same_01, d_unres, p_has_gap=pg1, p_has_id=pi1,
                                    )[0],
                                    "refined6_3d": app_d_bayes_action_from_6(
                                        d_mode, p2_6, same_01, d_unres, p_has_gap=pg2, p_has_id=pi2,
                                    )[0],
                                }
                                d_losses = {
                                    aname: app_d_realized_loss(
                                        d_mode, act, o0, o1,
                                        same_output=same_01, unresolved=d_unres,
                                        is_gap_only=False, is_id_only=is_id_only,
                                        has_gap=False, has_id=has_id,
                                    )
                                    for aname, act in d_acts.items()
                                }
                                by_family_app_d[d_key][fam_id].append(dict(
                                    valid=valid, high=high, linked=linked,
                                    actions=d_acts, losses=d_losses,
                                ))

            if fold_idx == 0:
                for app in APPS:
                    dev_blocks_app[app].append(dev_rec[app])

        fold_diagnostics.append(dict(
            fold=fold_idx,
            eval_lexemes=len(eval_keys),
            eval_families=len({groups[x] for x in eval_keys}),
            oof_stats=oof_stats,
            eval_ignore_rate=round(f_ign_ok / f_w_tot, 6),
            eval_trust_rate=round(f_tru_ok / f_w_tot, 6),
            conseq_3d_leaves=arm2b.stats["leaves"],
            conseq_3d_kappa=arm2b.stats["kappa"],
            seconds=round(time.monotonic() - t_f0, 1),
        ))

    fam_order = sorted(by_family_app["B"].keys(), key=lambda f: order("verdict380-fam-order", str(f)))
    graded = {}
    graded_dev0 = {}
    for app in APPS:
        names = list(ARM_NAMES)
        if app in ("A", "C_prime"):
            names.append("both")
        if app == "forced_B":
            names = [a for a in names if a != "abstain"]
        refs = ("ignore", "badge", "both") if app in ("A", "C_prime") else ("ignore", "badge")
        blocks = [by_family_app[app][f] for f in fam_order]
        graded[app] = gr.grade_app(blocks, names, app, ref_arms=refs)
        graded_dev0[app] = gr.grade_app(dev_blocks_app[app], names, app, ref_arms=refs)

    no_clue = {}
    for app in NO_CLUE_APPS:
        b_blocks = [by_family_bare[app][f] for f in fam_order]
        no_clue[app] = gr.grade_app(
            b_blocks, ("ignore", "abstain", "train_table", "conseq_3d"), app, ref_arms=("ignore",),
        )["slices"]["weighted"]

    app_d_graded = {}
    for d_key in ("Publish_res", "Publish_unres", "Review"):
        ref_d = ("abstain",) if d_key == "Publish_unres" else ("ignore", "abstain")
        d_blocks = [by_family_app_d[d_key][f] for f in fam_order]
        app_d_graded[d_key] = gr.grade_app(d_blocks, APP_D_ARMS, d_key, ref_arms=ref_d)["slices"]["weighted"]

    calibration = gr.grade_calibration(calib_records, ("train_table", "conseq_3d"))
    outcome6_rates = {k: round(n_split_counts[k] / eval_w_tot, 6) for k in OUTCOMES_6}

    return dict(
        exposed_lexemes=len(pool_380),
        independent_families=len(fam_order),
        outer_folds=len(outer_folds),
        k_inner=k_inner,
        graded=graded,
        graded_dev0=graded_dev0,
        no_clue=no_clue,
        app_d=app_d_graded,
        outcome6_rates=outcome6_rates,
        calibration=calibration,
        fold_diagnostics=fold_diagnostics,
        eval_ignore_rate=round(eval_ignore_ok / eval_w_tot, 6),
        eval_trust_rate=round(eval_trust_ok / eval_w_tot, 6),
        total_seconds=round(time.monotonic() - t0, 1),
    )


# ---------------------------------------------------------------------------
# 4. World-Consistent Controlled GAP + Identity Stress Suite (Application D)
# ---------------------------------------------------------------------------

def sample_world_consistent_rows(p_gap, n, seed):
    """Sample world-consistent (accepted_set, y0, y1) instances for Application D stress testing.

    Every instance has a concrete truth set (`{'GAP'}`, `{'lemma'}`, or `{'formA'}`/`{'formB'}`),
    concrete candidates `y0` and `y1`, and `o0`/`o1` computed directly by set membership.
    `fold` is decoupled from `defective_prone` via `(i // 3) % 3`.
    """
    rng = random.Random(seed)
    rows = []
    for i in range(n):
        high = (i % 2 == 0)
        defective_prone = (i % 3 == 0)
        zrank = "1" if defective_prone else "0"
        p_g = min(0.85, p_gap * 2.5) if defective_prone else p_gap * 0.25
        u = rng.random()
        if u < p_g:
            accepted = {"GAP"}
        elif u < p_g + 0.25:
            accepted = {"lemma"}
        else:
            accepted = {"formA"} if rng.random() < 0.6 else {"formB"}

        # Candidate y0: defective-prone cells frequently emit fallback 'lemma'; others predict 'formA'
        if defective_prone and rng.random() < 0.55:
            y0 = "lemma"
        else:
            y0 = "formA" if rng.random() < 0.65 else "formB"
        # Candidate y1: cue-informed prediction (better when high, never identical to y0)
        if high and rng.random() < 0.60 and accepted != {"GAP"}:
            truth_form = next(iter(accepted))
            y1 = truth_form if truth_form != y0 else ("formB" if y0 != "formB" else "formC")
        else:
            pool = [c for c in ("formA", "formB", "formC", "lemma") if c != y0]
            y1 = rng.choice(pool)

        o0 = y0 in accepted
        o1 = y1 in accepted
        is_gap_only = (accepted == {"GAP"})
        is_id_only = (accepted == {"lemma"})
        has_gap = ("GAP" in accepted)
        has_id = ("lemma" in accepted)
        y0_is_lemma = (y0 == "lemma")
        y1_is_lemma = (y1 == "lemma")

        feat = {
            "d": 1, "high": int(high), "zrank": zrank,
            "menu_big": int(y0_is_lemma), "route_sign": int(high), "pmargin_hi": int(not defective_prone),
        }
        rows.append(dict(
            fold=(i // 3) % 3,
            feat=feat,
            outcome=ct.outcome_index(o0, o1),
            outcome6=outcome_index_6(o0, o1, is_gap_only=is_gap_only, is_id_only=is_id_only),
            weight=1.0,
            accepted=accepted, y0=y0, y1=y1,
            o0=o0, o1=o1,
            is_gap_only=is_gap_only, is_id_only=is_id_only,
            has_gap=has_gap, has_id=has_id,
            y0_is_lemma=y0_is_lemma, y1_is_lemma=y1_is_lemma,
        ))
    return rows


def run_app_d_gap_stress():
    """Controlled world-consistent defective-cell stress suite verifying 6-class + escalations vs 4-class RBNC."""
    regimes = {}
    for p_gap in (0.0, 0.15, 0.30):
        tr = sample_world_consistent_rows(p_gap, 2400, f"app-d-gap-tr-{p_gap}")
        ev = sample_world_consistent_rows(p_gap, 2400, f"app-d-gap-ev-{p_gap}")

        m4 = cq.ConsequenceTree(mode="3d", min_leaf_weight=50.0).fit_with_lofo(tr)
        m6_tbl = RefinedTrainTable().fit(tr)
        m6_tree = RefinedConsequenceTree(min_leaf_weight=50.0).fit_with_lofo(tr)

        res = {}
        for d_key, d_mode, d_unres in (
            ("Publish_res", "Publish", False),
            ("Publish_unres", "Publish", True),
            ("Review", "Review", False),
        ):
            totals = defaultdict(float)
            for r in ev:
                p4 = m4.predict_probs(r["feat"])
                p6_t, pg_t, pi_t = m6_tbl.predict(r["feat"])
                p6_tr, pg_tr, pi_tr = m6_tree.predict(r["feat"])
                acts = {
                    "ignore": "abstain" if d_unres else "ignore",
                    "abstain": "abstain",
                    "rbnc_4": app_d_bayes_action_from_4(d_mode, p4, False, d_unres)[0],
                    "refined6_table": app_d_bayes_action_from_6(
                        d_mode, p6_t, False, d_unres,
                        y0_is_lemma=r["y0_is_lemma"], y1_is_lemma=r["y1_is_lemma"],
                        p_has_gap=pg_t, p_has_id=pi_t,
                    )[0],
                    "refined6_tree": app_d_bayes_action_from_6(
                        d_mode, p6_tr, False, d_unres,
                        y0_is_lemma=r["y0_is_lemma"], y1_is_lemma=r["y1_is_lemma"],
                        p_has_gap=pg_tr, p_has_id=pi_tr,
                    )[0],
                }
                for aname, act in acts.items():
                    totals[aname] += app_d_realized_loss(
                        d_mode, act, r["o0"], r["o1"],
                        same_output=False, unresolved=d_unres,
                        is_gap_only=r["is_gap_only"], is_id_only=r["is_id_only"],
                        has_gap=r["has_gap"], has_id=r["has_id"],
                        y0_is_lemma=r["y0_is_lemma"], y1_is_lemma=r["y1_is_lemma"],
                    )
            res[d_key] = {k: round(v / len(ev), 4) for k, v in sorted(totals.items())}
        regimes[f"gap_{int(p_gap * 100)}pct"] = res
    return regimes


# ---------------------------------------------------------------------------
# 5. Conjunctive Gate Evaluation + Crisp KILL / PROPOSE_CONFIRMATION Verdict
# ---------------------------------------------------------------------------

def evaluate_verdict(tracks):
    """Apply the EXACT pre-locked Wave 2 conjunctive gate + clean & no-clue checks across B, A, C, C_prime."""
    cands = ("train_table", "conseq_3d")
    gate = gr.evaluate_gate(tracks, candidates=cands)

    # Check clean regression and no-clue bare regression across ALL of B, A, C, C_prime!
    per_arm = {}
    for arm in cands:
        no_clue_reg = {}
        clean_reg_all = {}
        for app in NO_CLUE_APPS:
            nc_bad = False
            cl_bad = False
            for tname, row in tracks.items():
                p_nc = row["no_clue"][app]["paired_vs"]["ignore"][arm]
                if p_nc["point"] is not None and p_nc["point"] > 0.0 + 1e-9:
                    nc_bad = True
                sl_c = row["graded"][app]["slices"]["clean"]
                ref_c = sl_c["strongest_unchanged"]
                pc = sl_c["paired_vs"][ref_c].get(arm) if arm != ref_c else None
                if pc is not None and pc["point"] is not None and pc["point"] > 0.0 + 1e-9:
                    cl_bad = True
            no_clue_reg[app] = nc_bad
            clean_reg_all[app] = cl_bad

        any_nc_reg = any(no_clue_reg.values())
        any_cl_reg = any(clean_reg_all.values())
        pass_B = bool(gate["B"][arm]["passed"] and not any_nc_reg and not any_cl_reg)
        pass_A = bool(gate["A"][arm]["passed"] and not any_nc_reg and not any_cl_reg)
        conjunctive_pass = bool(pass_B and pass_A)

        per_arm[arm] = dict(
            pass_B=pass_B,
            pass_A=pass_A,
            conjunctive_pass=conjunctive_pass,
            clean_regression_by_app=clean_reg_all,
            no_clue_regression_by_app=no_clue_reg,
        )
        for app in ("B", "A"):
            gate[app][arm]["no_clue_regression_by_app"] = no_clue_reg
            gate[app][arm]["clean_regression_by_app"] = clean_reg_all
            gate[app][arm]["passed_with_all_guards"] = pass_B if app == "B" else pass_A

    verdict = "PROPOSE_CONFIRMATION" if any(per_arm[a]["conjunctive_pass"] for a in cands) else "KILL"
    return dict(verdict=verdict, conjunctive=per_arm, gate=gate)


def run_all():
    tracks = {}
    for lang, names in TRACKS.items():
        tables, _, links = load(lang)
        teach, dev, _ = split(tables, links)
        groups = families(tables, links)
        for name in names:
            print(f"Track 2 (380-family cross-fit): {name}", flush=True)
            tracks[name] = run_track_380(name, tables[name], teach[name][:N], dev[name], groups[name], k_inner=6)
    verdict = evaluate_verdict(tracks)
    dev0_gate = gr.evaluate_gate(
        {k: {"graded": v["graded_dev0"]} for k, v in tracks.items()},
        candidates=("train_table", "conseq_3d"),
    )
    app_d_stress = run_app_d_gap_stress()
    return dict(
        sha=os.environ.get("GITHUB_SHA", "unknown"),
        verdict=verdict["verdict"],
        conjunctive=verdict["conjunctive"],
        gate=verdict["gate"],
        dev0_gate=dev0_gate,
        tracks=tracks,
        app_d_gap_stress=app_d_stress,
    )


def render(data, out):
    print(f"# Track 2 · 380-Family Cross-Fitted Verdict: **`{data['verdict']}`**\n", file=out)
    print(
        f"Revision `{data['sha']}` · Zero new data (300 exposed teach + 80 exposed dev = 380 lexemes/track, "
        "family-disjoint outer cross-fit at full 300-word grammar capacity, 6-fold 250-word inner OOF following "
        "frozen Wave 2 `competition.py` inside `fit_keys`; zero outer family leakage).\n",
        file=out,
    )

    print("## 1. Locked Wave 2 Conjunctive Screening Gate Verdict (380-lexeme family-clustered)\n", file=out)
    for arm, cj in data["conjunctive"].items():
        print(
            f"- **`{arm}`**: `conjunctive_pass={cj['conjunctive_pass']}` "
            f"(`pass_B={cj['pass_B']}`, `pass_A={cj['pass_A']}`, "
            f"`clean_reg={cj['clean_regression_by_app']}`, `no_clue_reg={cj['no_clue_regression_by_app']}`)",
            file=out,
        )
    print("", file=out)
    for app in ("B", "A"):
        print(f"### Application `{app}`", file=out)
        for arm, res in data["gate"][app].items():
            print(
                f"- **`{arm}`**: `passed_with_all_guards={res['passed_with_all_guards']}` "
                f"(wave2_gate=`{res['passed']}`, passing_languages=`{res['passing_languages']}`, "
                f"clean_regression=`{res['clean_regression']}`)",
                file=out,
            )
            for tname, tr in res["tracks"].items():
                print(
                    f"  - {tname}: gain vs `{tr['ref']}` = `{tr['gain']:+.4f}`, "
                    f"95% CI = `[{tr['ci'][0]:+.4f}, {tr['ci'][1]:+.4f}]`, "
                    f"without_strongest = `{tr['without_strongest']:+.4f}`, "
                    f"clean_ok = `{tr['clean_ok']}`, track_pass = `{tr['track_pass']}`",
                    file=out,
                )
        print("", file=out)

    print("## 2. Per-Track Realized Loss (All 380 Exposed Lexemes, Clustered by Family)\n", file=out)
    for app in ("B", "A", "C", "C_prime", "forced_B"):
        cols = ["ignore", "badge", "train_table", "conseq_3d"]
        if app in ("A", "C_prime"):
            cols = ["ignore", "badge", "both", "train_table", "conseq_3d"]
        print(f"### Application `{app}` (weighted channel)\n", file=out)
        print("| Track | Families | " + " | ".join(cols) + " | Clean slice (`ignore` / `train_table` / `conseq_3d`) |", file=out)
        print("|---|---:|" + "---:|" * len(cols) + "---|", file=out)
        for tname, row in data["tracks"].items():
            sl_w = row["graded"][app]["slices"]["weighted"]["arms"]
            sl_c = row["graded"][app]["slices"]["clean"]["arms"]
            vals = [f"{sl_w[c]['mean_loss']:.4f}" for c in cols]
            cl = f"{sl_c['ignore']['mean_loss']:.4f} / {sl_c['train_table']['mean_loss']:.4f} / {sl_c['conseq_3d']['mean_loss']:.4f}"
            print(f"| {tname} | {row['independent_families']} | " + " | ".join(vals) + f" | {cl} |", file=out)
        print("", file=out)

    print("## 3. Fold 0 (`dev`, 80 families) OOF Capacity Shift Check (6-fold 250w vs Wave 2 3-fold 200w)\n", file=out)
    for tname, row in data["tracks"].items():
        fd0 = row["fold_diagnostics"][0]
        sl_b = row["graded_dev0"]["B"]["slices"]["weighted"]["arms"]
        print(
            f"- **{tname}** (Fold 0): OOF ignore `{fd0['oof_stats']['oof_ignore_rate']:.4f}` vs dev `{fd0['eval_ignore_rate']:.4f}`, "
            f"OOF trust `{fd0['oof_stats']['oof_trust_rate']:.4f}` vs dev `{fd0['eval_trust_rate']:.4f}`; "
            f"App B dev loss: ignore=`{sl_b['ignore']['mean_loss']:.4f}`, train_table=`{sl_b['train_table']['mean_loss']:.4f}`, "
            f"conseq_3d=`{sl_b['conseq_3d']['mean_loss']:.4f}`",
            file=out,
        )

    print("\n## 4. Pre-Declared Secondary Test · Application D Refined 6-Class `(R, B, N_gap, N_id, N_other, C)`\n", file=out)
    print("### 4a. Exposed 380-lexeme tracks (realized Publish / Review loss; matched kappa=10 & min_leaf_weight=200)\n", file=out)
    for tname, row in data["tracks"].items():
        print(f"- **{tname}** · outcome6 rates: `{json.dumps(row['outcome6_rates'])}`", file=out)
        for d_key in ("Publish_res", "Publish_unres", "Review"):
            arms = row["app_d"][d_key]["arms"]
            s = ", ".join(f"{k}={v['mean_loss']:.4f}" for k, v in arms.items())
            print(f"  - `{d_key}`: {s}", file=out)

    print("\n### 4b. World-Consistent Controlled GAP + Identity Stress Suite (15-cost lemma-on-GAP penalty)\n", file=out)
    for reg, modes in data["app_d_gap_stress"].items():
        print(f"- **`{reg}`**", file=out)
        for m, scores in modes.items():
            s = ", ".join(f"{k}={v:.4f}" for k, v in scores.items())
            print(f"  - `{m}`: {s}", file=out)


if __name__ == "__main__":
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise SystemExit("GitHub-hosted runner required")
    data = run_all()
    Path("verdict_380.json").write_text(json.dumps(data, indent=2))
    with Path("verdict_380.md").open("w") as out:
        render(data, out)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as out:
            print(Path("verdict_380.md").read_text(), file=out)
