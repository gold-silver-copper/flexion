"""Two ways to answer exact, closed-world questions. No prediction threshold."""
import relation


class Inverted:
    def __init__(self, rows):
        self.lookups = 0
        self.index = {}
        for i, (_, cells) in enumerate(rows):
            for t, forms in enumerate(cells[1:], 1):
                for y in forms:
                    self.index[t, y] = self.index.get((t, y), 0) | (1 << i)

    def matches(self, target, y):
        self.lookups += 1
        return self.index.get((target, y), 0)

    def alternatives(self, target, live):
        return {y for (t, y), bits in self.index.items() if t == target and bits & live}


def recover(x, equation):
    copied, left, right, prefix, suffix = equation
    if not copied:
        return prefix
    return prefix + x[len(left):len(x)-len(right)] + suffix


class Incidence:
    """Use the frozen index, not Model.score. Retain no separate target strings."""
    def __init__(self, rows):
        self.lookups = 0
        self.model = relation.Model(rows)
        self.rows = []
        offsets = [0] * 7
        for x, cells in rows:
            ranges = {}
            for t, forms in enumerate(cells[1:], 1):
                ranges[t] = offsets[t], len(forms)
                offsets[t] += len(forms)
            self.rows.append((x, ranges))

    @staticmethod
    def contains(bits, bounds):
        start, length = bounds
        return (bits >> start) & ((1 << length) - 1)

    def matches(self, target, y):
        mask = 0
        for i, (x, ranges) in enumerate(self.rows):
            self.lookups += 1
            key = (target, 'edge', 0, relation.equation(x, y))
            if self.contains(self.model.index.get(key, 0), ranges[target]):
                mask |= 1 << i
        return mask

    def alternatives(self, target, live):
        result = set()
        for key, bits in self.model.index.items():
            if key[:3] != (target, 'edge', 0):
                continue
            for i, (x, ranges) in enumerate(self.rows):
                if live & (1 << i) and self.contains(bits, ranges[target]):
                    result.add(recover(x, key[3]))
        return result


class Session:
    def __init__(self, store, size):
        self.store = store
        self.history = [(1 << size) - 1]

    def preview(self, target, spelling):
        if target not in range(1, 7):
            raise ValueError('unknown target')
        before = self.history[-1]
        after = before & self.store.matches(target, spelling)
        return after, set() if after else self.store.alternatives(target, before)

    def confirm(self, target, spelling):
        response = self.preview(target, spelling)
        self.history.append(response[0])
        return response

    def undo(self):
        if len(self.history) == 1:
            return False
        self.history.pop()
        return True
