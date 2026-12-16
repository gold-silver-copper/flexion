"""Clue-influence report: compare a model's projections with and without a clue.

Pure stdlib adapter over two frozen model methods:

    model.propose(x, t, clue) -> ordered unique spellings (0..3)
    model.score(x, t, clue, y) -> numeric tuple, higher is better

where ``clue`` is ``None`` or ``(source, form)``. Each method is called at
most once per distinct argument tuple: two ``propose`` calls and two
``score`` calls per spelling in the union of both projections.
"""

SLOTS = range(1, 7)


def _slot_error(field, value):
    if isinstance(value, bool) or not isinstance(value, int) or value not in SLOTS:
        return {"kind": "SlotOutOfRange", "field": field, "value": value}
    return None


def _validate(x, t, source, form):
    for field, value in (("target", t), ("clue", source)):
        err = _slot_error(field, value)
        if err:
            return err
    if source == t:
        return {"kind": "ClueSlotIsTarget", "slot": t}
    for field, value in (("citation", x), ("clue", form)):
        if not value:
            return {"kind": "EmptySpelling", "field": field}
    return None


def _ranks(spellings):
    return {y: i + 1 for i, y in enumerate(spellings)}


def report(model, x, t, source, form):
    """Return the with/without-clue projections, scores and rank moves."""
    err = _validate(x, t, source, form)
    if err:
        return {"error": err}
    conditions = {"with": (source, form), "without": None}
    proposed = {k: list(model.propose(x, t, c)) for k, c in conditions.items()}
    union = list(proposed["with"])
    union += [y for y in proposed["without"] if y not in proposed["with"]]
    scores = {
        k: {y: model.score(x, t, c, y) for y in union}
        for k, c in conditions.items()
    }
    ranks = {k: _ranks(v) for k, v in proposed.items()}

    def projection(k):
        return [{"spelling": y, "score": scores[k][y]} for y in proposed[k]]

    def top(k):
        return proposed[k][0] if proposed[k] else None

    moves = {
        y: {
            "with_rank": ranks["with"].get(y),
            "without_rank": ranks["without"].get(y),
            "with_score": scores["with"][y],
            "without_score": scores["without"][y],
        }
        for y in union
    }
    return {
        "with_clue": projection("with"),
        "without_clue": projection("without"),
        "top_changed": top("with") != top("without"),
        "moves": moves,
    }
