"""Learn literal edit profiles on either side of a nonempty copied span."""

from collections import Counter


def edges(x, y):
    """Extract the edges of the longest common span, breaking ties by offsets."""
    next_row = [0] * (len(y) + 1)
    length = start_x = start_y = 0
    for i in range(len(x) - 1, -1, -1):
        row = [0] * (len(y) + 1)
        for j in range(len(y) - 1, -1, -1):
            if x[i] == y[j]:
                row[j] = next_row[j + 1] + 1
                if row[j] >= length:
                    length, start_x, start_y = row[j], i, j
        next_row = row
    if not length:
        return None
    return (
        (x[:start_x], y[:start_y]),
        (x[start_x + length:], y[start_y + length:]),
    )


def realize(x, left, right):
    """Apply two matching edges without deleting the entire citation."""
    left_delete, left_insert = left
    right_delete, right_insert = right
    stop = len(x) - len(right_delete)
    if len(left_delete) >= stop or not x.startswith(left_delete) or not x.endswith(right_delete):
        return None
    return left_insert + x[len(left_delete):stop] + right_insert


class Profiles:
    """Rank attested and crossed profile pairs using the same marginals."""

    def __init__(self, train):
        left_counts, right_counts = Counter(), Counter()
        observed = set()
        for citation, cells in train:
            left, right = [], []
            for cell in cells[1:]:
                left_cell, right_cell = set(), set()
                for spelling in cell:
                    pair = edges(citation, spelling)
                    if pair is not None:
                        left_cell.add(pair[0])
                        right_cell.add(pair[1])
                left.append(tuple(sorted(left_cell)))
                right.append(tuple(sorted(right_cell)))
            left, right = tuple(left), tuple(right)
            left_counts[left] += 1
            right_counts[right] += 1
            observed.add((left, right))

        self._left = sorted(left_counts.items())
        self._right = sorted(right_counts.items())
        left_ids = {profile: i for i, (profile, _) in enumerate(self._left)}
        right_ids = {profile: i for i, (profile, _) in enumerate(self._right)}
        self._observed = {(left_ids[left], right_ids[right]) for left, right in observed}
        self._citation = None

    def _match(self, x):
        def matching(profiles, matches):
            result = []
            for i, (profile, count) in enumerate(profiles):
                cells = tuple(
                    tuple((len(delete), insert, len(delete) + len(insert))
                          for delete, insert in cell
                          if len(delete) < len(x) and matches(delete))
                    for cell in profile
                )
                mask = sum(1 << slot for slot, cell in enumerate(cells) if cell)
                if mask.bit_count() >= 3:
                    result.append((i, count, cells, mask))
            return result

        self._citation = x
        self._matching_left = matching(self._left, x.startswith)
        self._matching_right = matching(self._right, x.endswith)
        self._outcomes = {}
        self._targets = None
        self._ranked = ()

    def _cell(self, left, right):
        key = left, right
        if key not in self._outcomes:
            costs = {}
            x = self._citation
            for start, prefix, left_cost in left:
                for deleted, suffix, right_cost in right:
                    stop = len(x) - deleted
                    if start < stop:
                        spelling = prefix + x[start:stop] + suffix
                        cost = left_cost + right_cost
                        if spelling not in costs or cost < costs[spelling]:
                            costs[spelling] = cost
            variants = tuple(sorted(costs, key=lambda spelling: (costs[spelling], spelling)))
            self._outcomes[key] = (costs[variants[0]] if variants else 0, variants)
        return self._outcomes[key]

    def _rank(self, slots):
        mask = sum(1 << slot for slot in slots)
        right_profiles = [p for p in self._matching_right if p[3] & mask == mask]
        ranked = []
        for li, lc, left, available in self._matching_left:
            if available & mask != mask:
                continue
            for ri, rc, right, _ in right_profiles:
                outputs = []
                cost = 0
                for slot in slots:
                    cell_cost, variants = self._cell(left[slot], right[slot])
                    if not variants:
                        break
                    cost += cell_cost
                    outputs.append(variants)
                else:
                    key = (-lc * rc, cost, tuple(cell[0] for cell in outputs), li, ri)
                    ranked.append((key, tuple(outputs), left, right))
        ranked.sort(key=lambda entry: entry[0])
        return ranked

    def propose(self, x, targets, clue=None):
        """Return every feasible pair in rank order; finite cell indices are 1–6."""
        if len(targets) != 3 or len(set(targets)) != 3 or any(t not in range(1, 7) for t in targets):
            raise ValueError("targets must be three distinct finite cell indices")
        if clue is not None:
            slot, spelling = clue
            if slot not in range(1, 7) or slot in targets:
                raise ValueError("clue must be from a finite cell outside the targets")
            slot -= 1
        if x != self._citation:
            self._match(x)
        # Adjacent bare and clue queries can share the rank; the clue only filters it.
        if targets != self._targets:
            self._ranked = self._rank(tuple(t - 1 for t in targets))
            self._targets = targets
        restricted, crossed = [], []
        for key, outputs, left, right in self._ranked:
            if clue is not None and spelling not in self._cell(left[slot], right[slot])[1]:
                continue
            crossed.append(outputs)
            if key[-2:] in self._observed:
                restricted.append(outputs)
        return {"restricted": restricted, "crossed": crossed}
