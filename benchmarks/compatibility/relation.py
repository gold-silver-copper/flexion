"""Compatibility by intersection of witnesses, not enumeration of outputs."""


def equation(a, b):
    """Canonical one-hole equation: keep the longest shared span, earliest offsets.

    The four constants describe the two contexts around the same variable.
    No copied span means an entirely literal pair, distinct from identity.
    """
    previous = [0] * (len(b) + 1)
    width = end_a = end_b = 0
    for i, x in enumerate(a, 1):
        current = [0] * (len(b) + 1)
        for j, y in enumerate(b, 1):
            if x == y:
                current[j] = previous[j - 1] + 1
                if current[j] > width:
                    width, end_a, end_b = current[j], i, j
        previous = current
    if not width:
        return (False, a, '', b, '')
    return (True, a[:end_a-width], a[end_a:], b[:end_b-width], b[end_b:])


class Model:
    """A witness is one particular teaching lemma AND target variant.

    Incidence masks use local variant ordinals within each target. In a
    triangle all three edges must meet at the same witness, not just at a
    lemma that happened to have two mutually incompatible target spellings.
    """
    def __init__(self, train):
        self.index = {}
        self.width = 0
        for t in range(1, 7):
            offset = 0
            for x, cells in train:
                variants = cells[t]
                span = ((1 << len(variants)) - 1) << offset
                for k in range(1, 4):
                    self._add((t, 'context', k, x[-k:]), span)
                for s in range(1, 7):
                    if s != t:
                        z = cells[s][0]
                        self._add((t, 'clue', s, equation(x, z)), span)
                for y in variants:
                    bit = 1 << offset
                    self._add((t, 'edge', 0, equation(x, y)), bit)
                    for s in range(1, 7):
                        if s != t:
                            self._add((t, 'edge', s, equation(cells[s][0], y)), bit)
                    offset += 1
            self.width += offset

    def _add(self, key, mask):
        self.index[key] = self.index.get(key, 0) | mask

    def witnesses(self, x, target, clue, y):
        citation = self.index.get((target, 'edge', 0, equation(x, y)), 0)
        if clue is None:
            return citation, citation, citation, citation
        source, z = clue
        if source == target:
            raise ValueError('target revealed as evidence')
        observed = self.index.get((target, 'clue', source, equation(x, z)), 0)
        transfer = self.index.get((target, 'edge', source, equation(z, y)), 0)
        return citation & observed & transfer, citation & observed, transfer, citation

    def score(self, x, target, clue, y):
        # A closed triangle precedes a citation explanation under the clue,
        # then a direct source analogy, then an unconditioned explanation.
        # Within each tier prefer longer local agreement, then more witnesses.
        contexts = [self.index.get((target, 'context', k, x[-k:]), 0) for k in (3, 2, 1)]
        result = []
        for mask in self.witnesses(x, target, clue, y):
            result.extend((mask & context).bit_count() for context in contexts)
            result.append(mask.bit_count())
        return tuple(result)

    def stats(self):
        return dict(keys=len(self.index), target_witnesses=self.width,
                    mask_bits=sum(mask.bit_length() for mask in self.index.values()))
