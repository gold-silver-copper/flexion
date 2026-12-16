"""Independent brute-force finite-world decision reference.

Shares zero posterior-update, Bellman, or linear-algebra code with
foundations.py. Enumerates deterministic visible-history policy trees and
evaluates each tree directly over raw (world, channel_path) trajectories,
minimizing expected loss only AFTER summing across all worlds.
"""
from fractions import Fraction as F
from itertools import product


def _norm(weights):
    ws = [F(w) for w in weights]
    total = sum(ws)
    if not ws or total <= 0 or any(w < 0 for w in ws):
        raise ValueError("invalid world weights")
    return [w / total for w in ws]


def _outcomes_of(channel):
    seen = []
    for row in channel:
        for y, prob in row.items():
            if prob < 0:
                raise ValueError(f"negative channel probability for {y!r}")
            if y not in seen:
                seen.append(y)
        if sum(row.values()) != 1:
            raise ValueError("channel row does not sum to 1")
    return tuple(seen)


def _trees(actions, questions, remaining, budget):
    for a in actions:
        yield ("stop", a)
    if budget <= 0 or not remaining:
        return
    for q in remaining:
        _, channel = questions[q]
        outs = _outcomes_of(channel)
        rest = tuple(k for k in remaining if k != q)
        child_pool = list(_trees(actions, questions, rest, budget - 1))
        for combo in product(child_pool, repeat=len(outs)):
            yield ("ask", q, dict(zip(outs, combo)))


def _eval_tree_in_world(tree, w, losses, questions):
    """Exact (expected_loss, expected_attempts, expected_abstain) in fixed world w."""
    kind = tree[0]
    if kind == "stop":
        action = tree[1]
        return losses[action][w], F(0), F(1 if action == "abstain" else 0)
    _, q, branches = tree
    cost, channel = questions[q]
    total_loss = cost
    total_attempts = F(1)
    total_abstain = F(0)
    for y, prob in channel[w].items():
        if prob == 0:
            continue
        sub_loss, sub_att, sub_abs = _eval_tree_in_world(branches[y], w, losses, questions)
        total_loss += prob * sub_loss
        total_attempts += prob * sub_att
        total_abstain += prob * sub_abs
    return total_loss, total_attempts, total_abstain


def brute_solve(prior, actions, losses, questions=None, budget=0):
    """Exact brute-force optimum over all deterministic visible-history policy trees.

    Tie-breaking uses the exact root priority order: actions in listed order,
    then questions in listed order.
    """
    probs = _norm(prior)
    questions = questions or {}
    q_order = tuple(questions)
    actions = tuple(actions)
    m = len(probs)
    for a in actions:
        if len(losses[a]) != m:
            raise ValueError(f"loss length mismatch for action {a!r}")

    priority = {a: i for i, a in enumerate(actions)}
    for j, q in enumerate(q_order):
        priority[("ask", q)] = len(actions) + j

    def root_key(tree):
        return priority[tree[1]] if tree[0] == "stop" else priority[("ask", tree[1])]

    best = None
    tree_count = 0
    for tree in _trees(actions, questions, q_order, budget):
        tree_count += 1
        loss = F(0)
        attempts = F(0)
        abstain = F(0)
        for w, pw in enumerate(probs):
            if pw == 0:
                continue
            wl, wa, wab = _eval_tree_in_world(tree, w, losses, questions)
            loss += pw * wl
            attempts += pw * wa
            abstain += pw * wab
        cand = (loss, root_key(tree), tree, attempts, abstain)
        if best is None or (cand[0], cand[1]) < (best[0], best[1]):
            best = cand

    loss, _, tree, attempts, abstain = best
    root = tree[1] if tree[0] == "stop" else f"ask:{tree[1]}"
    return dict(
        loss=loss,
        root=root,
        attempts=attempts,
        abstain_rate=abstain,
        coverage=F(1) - abstain,
        trees_enumerated=tree_count,
        tree=tree,
    )


def leaking_oracle(prior, actions, losses):
    """Planted illegal oracle: minimizes INSIDE the world loop (uses hidden world ID)."""
    probs = _norm(prior)
    return sum(pw * min(losses[a][w] for a in actions) for w, pw in enumerate(probs))


def free_silence_cheat_loss(prior, actions, losses, questions, budget=1, silent_symbol="⊥"):
    """Planted illegal evaluator bug: charges question cost only on non-silent replies."""
    probs = _norm(prior)
    questions = questions or {}
    q_order = tuple(questions)
    actions = tuple(actions)

    def eval_cheat(tree, w):
        if tree[0] == "stop":
            return losses[tree[1]][w]
        _, q, branches = tree
        cost, channel = questions[q]
        reply_prob = sum(p for y, p in channel[w].items() if y != silent_symbol)
        total = cost * reply_prob  # BUG: silence charged 0!
        for y, prob in channel[w].items():
            if prob:
                total += prob * eval_cheat(branches[y], w)
        return total

    best = None
    for tree in _trees(actions, questions, q_order, budget):
        loss = sum(pw * eval_cheat(tree, w) for w, pw in enumerate(probs) if pw)
        root = tree[1] if tree[0] == "stop" else f"ask:{tree[1]}"
        cand = (loss, root)
        if best is None or cand[0] < best[0]:
            best = cand
    return dict(loss=best[0], root=best[1])


def brute_winner(prior, actions, losses):
    """Direct argmin over terminal actions using listed priority on ties."""
    probs = _norm(prior)
    best_a, best_l = None, None
    for a in actions:
        val = sum(pw * losses[a][w] for w, pw in enumerate(probs))
        if best_l is None or val < best_l:
            best_a, best_l = a, val
    return best_a, best_l
