"""Brute-force reference for relational witness counts."""


def equation(a, b):
    """Cancel the longest common substring, breaking ties by (a, b) start."""
    for length in range(min(len(a), len(b)), 0, -1):
        for i in range(len(a) - length + 1):
            j = b.find(a[i:i + length])
            if j != -1:
                return True, a[:i], a[i + length:], b[:j], b[j + length:]
    return False, a, "", b, ""


class Reference:
    def __init__(self, train):
        self._records = [[] for _ in range(7)]
        for u, cells in train:
            contexts = (u[-3:], u[-2:], u[-1:])
            sources = tuple(cell[0] if cell else None for cell in cells)
            edges = tuple(equation(u, v) if v is not None else None for v in sources)
            for target in range(1, 7):
                for w in cells[target]:
                    transfers = tuple(
                        equation(v, w) if v is not None and source != target else None
                        for source, v in enumerate(sources)
                    )
                    self._records[target].append((contexts, equation(u, w), edges, transfers))

    def score(self, x, target, clue, y):
        contexts = (x[-3:], x[-2:], x[-1:])
        citation = equation(x, y)
        if clue is not None:
            source, z = clue
            edge, transfer = equation(x, z), equation(z, y)

        counts = [0] * (4 if clue is None else 16)
        for teaching_contexts, c, edges, transfers in self._records[target]:
            c_match = citation == c
            if clue is None:
                if not c_match:
                    continue
                tiers = (0,)
            else:
                e_match = c_match and edge == edges[source]
                t_match = transfer == transfers[source]
                tiers = tuple(
                    offset for offset, match in (
                        (0, e_match and t_match), (4, e_match),
                        (8, t_match), (12, c_match),
                    ) if match
                )
                if not tiers:
                    continue
            same3 = contexts[0] == teaching_contexts[0]
            same2 = contexts[1] == teaching_contexts[1]
            same1 = contexts[2] == teaching_contexts[2]
            for offset in tiers:
                counts[offset] += same3
                counts[offset + 1] += same2
                counts[offset + 2] += same1
                counts[offset + 3] += 1
        return tuple(counts * 4 if clue is None else counts)
