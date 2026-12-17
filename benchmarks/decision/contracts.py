"""Exact shared application cost tables, legality rules, and Bayes action selector.

Implements the independently authored Wave 1A contracts:
  - A: Interactive dictionary / fieldwork editor (editor-minutes)
  - B: Batch lexicon publisher (review-units)
  - C: Conservative asymmetric-break publisher (cost-transfer stress test)
  - C_prime: High-recall autocomplete (reverses B's abstention preference)
  - forced_B: Forced {ignore, trust} slice of B (isolates 1D vs 3D consequence learning)

Outcome indices for binary (y0, y1) contingency without mixes:
  0: R (repair:  y0 wrong, y1 right)
  1: B (break:   y0 right, y1 wrong)
  2: N (neither: y0 wrong, y1 wrong)
  3: C (common:  y0 right, y1 right)
"""
from fractions import Fraction as F

OUTCOMES = ("R", "B", "N", "C")
IDX = {k: i for i, k in enumerate(OUTCOMES)}

# Tie-break priority orders from Wave 1A README (incumbent first).
TIE_ORDER = {
    "A": ("ignore", "kb0", "kb1", "abstain", "trust"),
    "B": ("ignore", "abstain", "trust"),
    "C": ("ignore", "abstain", "trust"),
    "C_prime": ("ignore", "kb0", "kb1", "abstain", "trust"),
    "forced_B": ("ignore", "trust"),
}

# Exact rational loss rows over (R, B, N, C) when y0 != y1 and mix == 0.
# kb0 = keep_both(y0, y1); kb1 = keep_both(y1, y0).
LOSS_ROWS = {
    "A": {
        "ignore": (F(2), F(0), F(2), F(0)),
        "trust": (F(0), F(3), F(2), F(0)),
        "kb0": (F(1, 2), F(1, 10), F(21, 10), F(1, 10)),
        "kb1": (F(1, 10), F(1, 2), F(21, 10), F(1, 10)),
        "abstain": (F(1), F(1), F(1), F(1)),
    },
    "B": {
        "ignore": (F(5), F(0), F(5), F(0)),
        "trust": (F(0), F(10), F(5), F(0)),
        "abstain": (F(1), F(1), F(1), F(1)),
    },
    "C": {
        "ignore": (F(5), F(0), F(5), F(0)),
        "trust": (F(0), F(20), F(5), F(0)),
        "abstain": (F(2), F(2), F(2), F(2)),
    },
    "C_prime": {
        "ignore": (F(1), F(0), F(1), F(0)),
        "trust": (F(0), F(1), F(1), F(0)),
        "kb0": (F(1, 5), F(0), F(1), F(0)),
        "kb1": (F(0), F(1, 5), F(1), F(0)),
        "abstain": (F(3), F(3), F(3), F(3)),
    },
    "forced_B": {
        "ignore": (F(5), F(0), F(5), F(0)),
        "trust": (F(0), F(10), F(5), F(0)),
    },
}

# Float versions for fast inner loops (exact same values).
LOSS_FLOAT = {
    app: {act: tuple(float(v) for v in row) for act, row in rows.items()}
    for app, rows in LOSS_ROWS.items()
}

ASK_COST_PP = F(1, 5)
ASK_COST_PROV = F(2, 5)


def legal_terminal_actions(app, same_output=False):
    """Return legal terminal actions in strict contract tie-break order."""
    acts = TIE_ORDER[app]
    if same_output:
        # keep_both is illegal when y0 == y1; trust is identical to ignore.
        return tuple(a for a in acts if a not in ("kb0", "kb1", "trust"))
    return acts


def outcome_index(o0, o1):
    """Map booleans (incumbent_ok, trust_ok) to (R, B, N, C) index 0..3."""
    if o1 and not o0:
        return 0  # R
    if o0 and not o1:
        return 1  # B
    if not o0 and not o1:
        return 2  # N
    return 3      # C


def realized_loss(app, action, o0, o1, m0=False, m1=False, same_output=False, extra_ask_cost=0.0):
    """Exact realized caller loss for one request under contract `app`.

    Handles mix surcharge (+2 over plain-wrong 5 -> 7 total) in B and C,
    and treats trust when same_output as identical to ignore.
    """
    if action == "trust" and same_output:
        action = "ignore"
    if action in ("kb0", "kb1") and same_output:
        raise ValueError(f"illegal {action} when y0 == y1")
    if action not in LOSS_FLOAT[app]:
        raise ValueError(f"illegal action {action!r} for app {app!r}")
    idx = outcome_index(o0, o1)
    base = LOSS_FLOAT[app][action][idx]
    if app in ("B", "C"):
        if action == "ignore" and (not o0) and m0:
            base += 2.0
        elif action == "trust" and (not o1) and m1:
            base += 2.0
    return base + extra_ask_cost


def realized_commit_loss(app, y_ok, y_mix, y0_ok, same_as_y0):
    """Realized loss for committing an arbitrary candidate y (e.g. open construction or ask reply)."""
    if y_ok:
        return 0.0
    is_break = y0_ok and (not same_as_y0)
    if app == "A":
        return 3.0 if is_break else 2.0
    if app == "B":
        return (7.0 if y_mix else 5.0) + (5.0 if is_break else 0.0)
    if app == "C":
        return (7.0 if y_mix else 5.0) + (15.0 if is_break else 0.0)
    if app == "C_prime":
        return 1.0
    if app == "forced_B":
        return (7.0 if y_mix else 5.0) + (5.0 if is_break else 0.0)
    raise ValueError(f"unknown app {app!r}")


def expected_losses_from_rbnc(app, probs, same_output=False):
    """Compute {action: expected_loss} for a 4-tuple probs=(pR, pB, pN, pC)."""
    acts = legal_terminal_actions(app, same_output=same_output)
    rows = LOSS_FLOAT[app]
    return {
        a: sum(p * c for p, c in zip(probs, rows[a], strict=True))
        for a in acts
    }


def expected_commit_loss_from_moments(app, p_y, b_y, m_y=0.0):
    """Exact expected commit loss for any candidate y given (p_y, b_y, m_y)."""
    if app == "A":
        return 2.0 * (1.0 - p_y) + b_y
    if app == "B":
        return 5.0 * (1.0 - p_y) + 2.0 * m_y + 5.0 * b_y
    if app == "C":
        return 5.0 * (1.0 - p_y) + 2.0 * m_y + 15.0 * b_y
    if app == "C_prime":
        return 1.0 - p_y
    if app == "forced_B":
        return 5.0 * (1.0 - p_y) + 2.0 * m_y + 5.0 * b_y
    raise ValueError(f"unknown app {app!r}")


def expected_shortlist_loss_from_moments(app, p_first, p_second, p_both):
    """Exact expected loss for keep_both(first, second) from (p_u, p_v, p_uv)."""
    p1 = p_first
    p2_only = max(0.0, p_second - p_both)
    p_none = max(0.0, 1.0 - p_first - p_second + p_both)
    if app == "A":
        return 0.1 * p1 + 0.5 * p2_only + 2.1 * p_none
    if app == "C_prime":
        return 0.0 * p1 + 0.2 * p2_only + 1.0 * p_none
    raise ValueError(f"keep_both illegal for app {app!r}")


def choose_min_action(app, action_losses, eps=1e-12):
    """Pick minimum-loss action respecting strict contract tie-break order."""
    order = TIE_ORDER[app]
    best_a, best_l = None, None
    for a in order:
        if a not in action_losses:
            continue
        val = action_losses[a]
        if best_l is None or val < best_l - eps:
            best_a, best_l = a, val
    # Also check any non-standard actions (e.g., ask:q or open:y) after terminal actions
    for a in sorted(k for k in action_losses if k not in order):
        val = action_losses[a]
        if best_l is None or val < best_l - eps:
            best_a, best_l = a, val
    return best_a, best_l


def bayes_action_from_rbnc(app, probs, same_output=False):
    """Bayes-optimal terminal action and expected loss from (pR, pB, pN, pC)."""
    losses = expected_losses_from_rbnc(app, probs, same_output=same_output)
    return choose_min_action(app, losses)
