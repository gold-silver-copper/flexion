"""Wave 2 · Arm 1b (train_table) and Arm 2 (direct consequence learning 1D vs 3D).

Implements Inventor 2A's specification strictly using observable features only:
no gold labels, validity flags, strata, counterfactuals, or family IDs ever enter
feature extraction or inference. All training happens strictly on family-excluded
teaching folds.
"""
from collections import Counter, defaultdict
from fractions import Fraction
import math

import contracts as ct

FEATURE_NAMES = ("d", "high", "zrank", "menu_big", "route_sign", "pmargin_hi")
KAPPAS = (1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0)
MAX_LEAVES = 24
MIN_LEAF_WEIGHT = 200.0


def pool_rates(pool, target, source, routes):
    """Exact copy of Pool.rank smoothed rate for each candidate (verified against Pool.rank)."""
    from routes import _candidates  # lazy import from pilot path
    scored = []
    for form, sig, first in _candidates(routes, pool._proposers):
        cell = (sig, target, source)
        prior = Fraction(pool._hits[sig] + 1, pool._trials[sig] + 2)
        rate = (pool._cell_hits[cell] + 10 * prior) / (pool._cell_trials[cell] + 10)
        scored.append((form, float(rate), (-rate, first, form)))
    scored.sort(key=lambda item: item[2])
    return scored


def pool_margin(pool, target, source, routes):
    """Top-1 minus top-2 smoothed Pool rate (1.0 if single candidate)."""
    scored = pool_rates(pool, target, source, routes)
    if len(scored) < 2:
        return 1.0
    return scored[0][1] - scored[1][1]


def extract_features(z, high, possible, menu_size, y0, y1, supplied_heads_by_t, margins_by_t, ts, margin_median):
    """Strictly observable discrete feature dict for one 3-cell request.

    No gold, validity flag, stratum, family ID, or noisy.infer input is accepted.
    """
    d = sum(1 for a, b in zip(y0, y1, strict=True) if a != b)
    try:
        idx = possible.index(z)
        zrank = "0" if idx == 0 else ("1" if idx == 1 else "2+")
    except ValueError:
        zrank = "absent"
    menu_big = int(menu_size > 3)

    if d == 0:
        route_sign = 0
        pmargin_val = min(margins_by_t[t] for t in ts)
    else:
        diffs = []
        dis_margins = []
        for a, b, t in zip(y0, y1, ts, strict=True):
            if a != b:
                heads = supplied_heads_by_t[t]
                c1 = sum(1 for h in heads.values() if h == b)
                c0 = sum(1 for h in heads.values() if h == a)
                diffs.append(c1 - c0)
                dis_margins.append(margins_by_t[t])
        m_diff = min(diffs)
        route_sign = 1 if m_diff > 0 else (-1 if m_diff < 0 else 0)
        pmargin_val = min(dis_margins)

    pmargin_hi = int(pmargin_val > margin_median)
    return {
        "d": d,
        "high": int(bool(high)),
        "zrank": zrank,
        "menu_big": menu_big,
        "route_sign": route_sign,
        "pmargin_hi": pmargin_hi,
    }


def _weighted_counts(rows):
    c = [0.0, 0.0, 0.0, 0.0]
    for r in rows:
        c[r["outcome"]] += r["weight"]
    return c


def _nll(counts, probs):
    loss = 0.0
    for c, p in zip(counts, probs, strict=True):
        if c > 0.0:
            loss -= c * math.log(max(p, 1e-12))
    return loss


def _probs_from_counts(counts, parent_probs, kappa):
    tot = sum(counts)
    den = tot + kappa
    if den <= 0.0:
        return parent_probs
    return tuple((counts[i] + kappa * parent_probs[i]) / den for i in range(4))


# ---------------------------------------------------------------------------
# Arm 1b: Simplest useful train-only discrete decision table
# ---------------------------------------------------------------------------

class TrainTable:
    """8-cell discrete table keyed by (d > 0, high, linked) with Laplace (+1) smoothing."""

    def __init__(self):
        self.counts = {}
        self.global_probs = (0.25, 0.25, 0.25, 0.25)
        self.stats = {"buckets": 0, "stored_numbers": 0, "predict_calls": 0}

    @staticmethod
    def key(feat):
        return (int(feat["d"] > 0), int(feat["high"]), int(feat["zrank"] != "absent"))

    def fit(self, rows):
        buckets = defaultdict(lambda: [0.0, 0.0, 0.0, 0.0])
        glob = [0.0, 0.0, 0.0, 0.0]
        for r in rows:
            k = self.key(r["feat"])
            buckets[k][r["outcome"]] += r["weight"]
            glob[r["outcome"]] += r["weight"]
        tot = sum(glob)
        self.global_probs = tuple((g + 1.0) / (tot + 4.0) for g in glob)
        self.counts = dict(buckets)
        self.stats["buckets"] = len(self.counts)
        self.stats["stored_numbers"] = 4 * len(self.counts)
        return self

    def predict_probs(self, feat):
        self.stats["predict_calls"] += 1
        k = self.key(feat)
        c = self.counts.get(k)
        if c is None:
            return self.global_probs
        tot = sum(c)
        if feat["d"] == 0:
            # When y0 == y1, only N (2) and C (3) are possible!
            cn, cc = c[2], c[3]
            return (0.0, 0.0, (cn + 1.0) / (cn + cc + 2.0), (cc + 1.0) / (cn + cc + 2.0))
        return tuple((c[i] + 1.0) / (tot + 4.0) for i in range(4))


# ---------------------------------------------------------------------------
# Arm 2: Greedy discrete tree with hierarchical empirical-Bayes backoff
# ---------------------------------------------------------------------------

class _Node:
    __slots__ = ("rows", "counts", "weight", "parent_probs", "probs", "delta_mean",
                 "split_feat", "children", "depth")

    def __init__(self, rows, parent_probs):
        self.rows = rows
        self.counts = _weighted_counts(rows)
        self.weight = sum(self.counts)
        self.parent_probs = parent_probs
        self.probs = parent_probs
        self.delta_mean = 0.0
        self.split_feat = None
        self.children = {}
        self.depth = 0


def _delta_val(outcome, target_app="B"):
    # Delta = L(ignore) - L(trust) over (R, B, N, C)
    if target_app == "C":
        return (5.0, -20.0, 0.0, 0.0)[outcome]
    return (5.0, -10.0, 0.0, 0.0)[outcome]


def _delta_stats(rows, target_app="B"):
    w = sum(r["weight"] for r in rows)
    if w <= 0.0:
        return 0.0, 0.0, 0.0
    s = sum(r["weight"] * _delta_val(r["outcome"], target_app) for r in rows)
    mean = s / w
    sse = sum(r["weight"] * (_delta_val(r["outcome"], target_app) - mean) ** 2 for r in rows)
    return w, mean, sse


class ConsequenceTree:
    """Greedy multiway discrete tree for Arm 2a (1D Delta_B/C) or Arm 2b (3D RBNC).

    Both share the exact same candidate features, leaf budget (<=24), min leaf
    weight (200), forced root split on d==0, and empirical-Bayes backoff kappa.
    They differ ONLY in the split criterion (weighted MSE on Delta vs weighted
    multinomial NLL on RBNC).
    """

    def __init__(self, mode="3d", max_leaves=MAX_LEAVES, min_leaf_weight=MIN_LEAF_WEIGHT,
                 feature_names=FEATURE_NAMES, target_app="B"):
        if mode not in ("1d", "3d"):
            raise ValueError(f"unknown mode {mode!r}")
        self.mode = mode
        self.target_app = target_app
        self.max_leaves = max_leaves
        self.min_leaf_weight = min_leaf_weight
        self.feature_names = tuple(feature_names)
        self.kappa = 8.0
        self.root = None
        self.stats = {"leaves": 0, "stored_numbers": 0, "kappa": 8.0, "predict_calls": 0}

    def _fit_structure(self, rows, kappa):
        glob_c = _weighted_counts(rows)
        tot = sum(glob_c)
        glob_p = tuple((c + 1.0) / (tot + 4.0) for c in glob_c) if tot > 0 else (0.25,) * 4
        _, glob_delta, _ = _delta_stats(rows, self.target_app)

        root = _Node(rows, glob_p)
        root.probs = _probs_from_counts(root.counts, glob_p, kappa)
        root.delta_mean = glob_delta

        # Forced root split on d == 0 vs d > 0 (since R=B=0 structurally when d == 0)
        part0 = [r for r in rows if r["feat"]["d"] == 0]
        part1 = [r for r in rows if r["feat"]["d"] > 0]
        leaves = []
        if part0 and part1:
            root.split_feat = "_d_zero"
            for key_val, sub in ((0, part0), (1, part1)):
                ch = _Node(sub, root.probs)
                ch.depth = 1
                ch.probs = _probs_from_counts(ch.counts, root.probs, kappa)
                w, m, _ = _delta_stats(sub, self.target_app)
                ch.delta_mean = (w * m + kappa * root.delta_mean) / (w + kappa) if (w + kappa) > 0 else root.delta_mean
                root.children[key_val] = ch
                leaves.append(ch)
        else:
            leaves.append(root)

        while len(leaves) < self.max_leaves:
            best_gain = 1e-9
            best_move = None
            for li, leaf in enumerate(leaves):
                if leaf.weight < 2.0 * self.min_leaf_weight:
                    continue
                if self.mode == "3d":
                    parent_p = _probs_from_counts(leaf.counts, leaf.parent_probs, kappa)
                    base_score = _nll(leaf.counts, parent_p)
                else:
                    _, _, base_score = _delta_stats(leaf.rows, self.target_app)

                for fname in self.feature_names:
                    # Don't re-split d==0 branch on d
                    if fname == "d" and all(r["feat"]["d"] == 0 for r in leaf.rows):
                        continue
                    groups = defaultdict(list)
                    for r in leaf.rows:
                        groups[r["feat"][fname]].append(r)
                    if len(groups) < 2:
                        continue
                    if len(leaves) - 1 + len(groups) > self.max_leaves:
                        continue
                    if any(sum(r["weight"] for r in g) < self.min_leaf_weight for g in groups.values()):
                        continue
                    if self.mode == "3d":
                        new_score = 0.0
                        for g in groups.values():
                            gc = _weighted_counts(g)
                            gp = _probs_from_counts(gc, parent_p, kappa)
                            new_score += _nll(gc, gp)
                    else:
                        new_score = sum(_delta_stats(g, self.target_app)[2] for g in groups.values())
                    gain = base_score - new_score
                    if gain > best_gain:
                        best_gain = gain
                        best_move = (li, fname, groups)
            if best_move is None:
                break
            li, fname, groups = best_move
            leaf = leaves.pop(li)
            leaf.split_feat = fname
            for val in sorted(groups, key=str):
                sub = groups[val]
                ch = _Node(sub, leaf.probs)
                ch.depth = leaf.depth + 1
                ch.probs = _probs_from_counts(ch.counts, leaf.probs, kappa)
                w, m, _ = _delta_stats(sub, self.target_app)
                ch.delta_mean = (w * m + kappa * leaf.delta_mean) / (w + kappa) if (w + kappa) > 0 else leaf.delta_mean
                leaf.children[val] = ch
                leaves.append(ch)

        # Free raw row lists after fitting so stored model is tiny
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

    def fit_with_lofo(self, rows, kappas=KAPPAS):
        """Select kappa strictly by leave-one-fold-out on teaching OOF, then refit all folds."""
        folds = sorted({r["fold"] for r in rows})
        if len(folds) < 2:
            self.kappa = kappas[len(kappas) // 2]
            self.root, n_leaves = self._fit_structure(rows, self.kappa)
        else:
            best_k, best_score = None, None
            for k in kappas:
                tot_score = 0.0
                for f in folds:
                    tr = [r for r in rows if r["fold"] != f]
                    va = [r for r in rows if r["fold"] == f]
                    root_f, _ = self._fit_structure(tr, k)
                    for r in va:
                        leaf = self._walk(root_f, r["feat"])
                        if self.mode == "3d":
                            p = leaf.probs[r["outcome"]]
                            tot_score -= r["weight"] * math.log(max(p, 1e-12))
                        else:
                            err = leaf.delta_mean - _delta_val(r["outcome"], self.target_app)
                            tot_score += r["weight"] * err * err
                if best_score is None or tot_score < best_score - 1e-12:
                    best_score = tot_score
                    best_k = k
            self.kappa = best_k
            self.root, n_leaves = self._fit_structure(rows, self.kappa)
        self.stats["leaves"] = n_leaves
        self.stats["kappa"] = self.kappa
        self.stats["stored_numbers"] = n_leaves * (4 if self.mode == "3d" else 1)
        return self

    def predict_probs(self, feat):
        self.stats["predict_calls"] += 1
        leaf = self._walk(self.root, feat)
        if feat["d"] == 0:
            # Structural zero on R and B when y0 == y1
            pn, pc = leaf.probs[2], leaf.probs[3]
            s = pn + pc
            return (0.0, 0.0, pn / s if s > 0 else 0.5, pc / s if s > 0 else 0.5)
        return leaf.probs

    def predict_delta(self, feat):
        self.stats["predict_calls"] += 1
        if feat["d"] == 0:
            return 0.0
        return self._walk(self.root, feat).delta_mean

    def decide_1d(self, feat, app):
        """Arm 2a decision: trained strictly for B's scalar Delta_B (never abstains)."""
        if feat["d"] == 0:
            return "ignore"
        return "trust" if self.predict_delta(feat) > 0.0 else "ignore"


class FactoredConsequence:
    """Arm 2b-f: learns p(o | h, valid=1), p(o | h, valid=0), and p(valid | h) on
    teaching OOF (where valid is known), enabling remixing under prior shift."""

    def __init__(self, feature_names=FEATURE_NAMES):
        self.t_valid = ConsequenceTree(mode="3d", feature_names=feature_names, min_leaf_weight=100.0)
        self.t_invalid = ConsequenceTree(mode="3d", feature_names=feature_names, min_leaf_weight=100.0)
        self.v_table = {}
        self.stats = {"predict_calls": 0}

    def fit_with_lofo(self, rows):
        v_rows = [r for r in rows if r["valid"]]
        i_rows = [r for r in rows if not r["valid"]]
        self.t_valid.fit_with_lofo(v_rows)
        self.t_invalid.fit_with_lofo(i_rows)
        # Estimate P(valid | high, zrank) from teaching OOF
        counts = defaultdict(lambda: [0.0, 0.0])
        for r in rows:
            k = (r["feat"]["high"], r["feat"]["zrank"])
            counts[k][int(r["valid"])] += r["weight"]
        self.v_table = {k: (c[1] + 1.0) / (c[0] + c[1] + 2.0) for k, c in counts.items()}
        self.stats["leaves"] = self.t_valid.stats["leaves"] + self.t_invalid.stats["leaves"]
        self.stats["stored_numbers"] = self.t_valid.stats["stored_numbers"] + self.t_invalid.stats["stored_numbers"] + len(self.v_table)
        return self

    def predict_probs(self, feat, prior_override=None):
        """Predict RBNC; if prior_override is provided (diagnostic shift check), remix via odds."""
        self.stats["predict_calls"] += 1
        pv = self.t_valid.predict_probs(feat)
        pi = self.t_invalid.predict_probs(feat)
        p_val = self.v_table.get((feat["high"], feat["zrank"]), 0.75 if feat["high"] else 0.25)
        if prior_override is not None:
            # Bayes odds shift from nominal badge prior (0.75 / 0.25) to prior_override
            nom = 0.75 if feat["high"] else 0.25
            lr = (p_val / max(1.0 - p_val, 1e-9)) / (nom / (1.0 - nom))
            odds = lr * (prior_override / max(1.0 - prior_override, 1e-9))
            p_val = odds / (1.0 + odds)
        return tuple(p_val * pv[j] + (1.0 - p_val) * pi[j] for j in range(4))


def fit_dirichlet_calibration(oof_probs, oof_outcomes, oof_weights, steps=300, lr=0.05, l2=1.0):
    """Ablation diagnostic: 4x4 Dirichlet calibration softmax(W log p + b) via plain GD."""
    W = [[1.0 if i == j else 0.0 for j in range(4)] for i in range(4)]
    b = [0.0] * 4
    # Aggregate identical probability vectors for speed (<=24 distinct leaves!)
    agg = defaultdict(lambda: [0.0, 0.0, 0.0, 0.0])
    tot_w = 0.0
    for p, o, w in zip(oof_probs, oof_outcomes, oof_weights, strict=True):
        key = tuple(round(x, 8) for x in p)
        agg[key][o] += w
        tot_w += w
    if tot_w <= 0.0:
        return W, b
    items = [(tuple(math.log(max(x, 1e-9)) for x in k), c, sum(c)) for k, c in agg.items()]
    for _ in range(steps):
        gW = [[l2 * (W[i][j] - (1.0 if i == j else 0.0)) / tot_w for j in range(4)] for i in range(4)]
        gb = [l2 * b[i] / tot_w for i in range(4)]
        for lp, c, sw in items:
            logits = [b[i] + sum(W[i][j] * lp[j] for j in range(4)) for i in range(4)]
            m = max(logits)
            ex = [math.exp(z - m) for z in logits]
            s = sum(ex)
            q = [e / s for e in ex]
            for i in range(4):
                diff = (sw * q[i] - c[i]) / tot_w
                gb[i] += diff
                for j in range(4):
                    gW[i][j] += diff * lp[j]
        for i in range(4):
            b[i] -= lr * gb[i]
            for j in range(4):
                W[i][j] -= lr * gW[i][j]
    return W, b


def apply_dirichlet(W, b, p, same_output=False):
    lp = [math.log(max(x, 1e-9)) for x in p]
    logits = [b[i] + sum(W[i][j] * lp[j] for j in range(4)) for i in range(4)]
    m = max(logits)
    ex = [math.exp(z - m) for z in logits]
    s = sum(ex)
    out = tuple(e / s for e in ex)
    if same_output:
        pn, pc = out[2], out[3]
        sn = pn + pc
        return (0.0, 0.0, pn / sn if sn > 0 else 0.5, pc / sn if sn > 0 else 0.5)
    return out
