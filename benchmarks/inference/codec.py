"""Decodable bit code for ordered seven-cell inflection rows (MDL arm, stdlib only).

rows = [(citation, cells)], cells = seven nonempty lists of nonempty strings,
cells[0] == [citation], variants ordered.  encode -> '0'/'1' string with a
self-contained header; decode -> list of (citation, [list, ...]) equal to the
normalized rows.  Decode rejects bad tags, truncation and trailing bits.

Primitives (every field is an explicit prefix code, no arithmetic coding):
  gamma(n), n >= 1     Elias gamma; gamma0(n) = gamma(n + 1)
  str(s)               gamma0(len(utf8 bytes)) + 8 bits per byte (no alphabet
                       is learned, so nothing comes from future rows)
  header               mode (00 literal, 01 sharing, 10 frozen) gamma0(boundary)
                       gamma0(nrows)
  rule                 (a, c, b, d): drop a leading and b trailing chars of the
                       citation, then prepend c and append d.  The canonical
                       rule for (x, y) keeps the first longest common substring
                       as the stem, so internal change is a two-sided edit.
literal row:  str(x), then for t = 1..6: gamma(#variants) str(y) ...
model row:    copy flag '1' gamma(distance) refers to an identical earlier row.
              A copy is a reference only and NEVER updates the dictionaries.
              Otherwise '0' str(x), class tag ('0' none | '1' gamma(k)), and
              per cell gamma(#variants), then per variant
                hit    '1' gamma(rank + 1) in the candidate list
                escape '0' gamma0(a) str(c) gamma0(b) str(d)  (canonical, and
                       only when y is not a candidate: hidden spellings that
                       never appeared before still reconstruct)
Candidate list for (x, t): the class rule for t (if a class is tagged) first,
then the cell-t rules ranked by (-count, first seen), applied to x, keeping the
first occurrence of each output and skipping empty or inapplicable results.
Classes = tuples of canonical rules of the first variants of cells 1..6,
ranked the same way.  The encoder picks the class option with the fewest row
bits (ties -> earliest option, i.e. none first).
Updates after a non-copy row: every variant's canonical rule +1 in its cell and
the row's class +1.  'sharing' always updates.  'frozen' updates only rows
before the boundary.  'literal' keeps no state.

Ordering disclosure for costs(): for each non-copy tail row the top-1 for cell t
is the first entry of the class-free candidate list, computed from the state
before this row is read or updated (the class tag is chosen by the encoder
after it has seen the targets, so it is excluded).  A hit means the top-1 is
among the cell's variants.  Literal mode has no predictor, so its tail_hits is 0.

ACTUAL thresholds of this code (no hypothetical promotion):
  * Dictionary membership is implicit and immediate: a rule enters on its first
    non-copy use. An unavailable output costs the escape E = 1 + |gamma0(a)|
    + |str(c)| + |gamma0(b)| + |str(d)|. A candidate costs 1 + |gamma(rank + 1)|
    even if its canonical rule differs from the one that generated it.
    So there is no sharing threshold in n, and none is claimed.
  * Productivity (top-1 without a class) is count-based.  Rule tau becomes the
    top-1 for x over the best applicable incumbent rho with a different output
    exactly when n_tau > n_rho, or n_tau == n_rho if tau was seen first.  Copies
    add 0 to n.
  * A class option k >= 1 must save more than the |gamma(k)| bits of its tag
    over the class-free option and win against competing classes.
Falsifier: 10 independent regular rows (rule rho), then m exact copies of one
corrupted row (rule tau).  For every m, propose() and tail top-1 must be
unchanged.  Replacing the copies with m' independent rows using tau must flip
top-1 at exactly m' = 11.  Lineage that is not an exact copy (re-keyed or
re-ordered copies) is NOT detected here; it belongs to the separate evidence
code.
"""
from __future__ import annotations

MODES = ("literal", "sharing", "frozen")
_MODE_TAG = {"literal": "00", "sharing": "01", "frozen": "10"}
_TAG_MODE = {v: k for k, v in _MODE_TAG.items()}
BIT_KEYS = ("header_bits", "copy_bits", "citation_bits", "count_bits",
            "assignment_bits", "model_bits", "exception_bits", "literal_bits")
COUNT_KEYS = ("rows", "copies", "hits", "escapes", "tail_rows", "tail_copies",
              "tail_targets", "tail_hits", "tail_forms", "rule_count", "class_count")


def _gamma(n: int) -> str:
    if n < 1:
        raise ValueError("gamma needs n >= 1")
    b = bin(n)[2:]
    return "0" * (len(b) - 1) + b


def _slen(s: str) -> int:
    n = len(s.encode("utf-8"))
    return len(_gamma(n + 1)) + 8 * n


class _W:
    def __init__(self):
        self.parts = []
        self.c = dict.fromkeys(BIT_KEYS, 0)

    def put(self, bits: str, key: str):
        self.parts.append(bits)
        self.c[key] += len(bits)

    def gamma(self, n: int, key: str):
        self.put(_gamma(n), key)

    def string(self, s: str, key: str):
        data = s.encode("utf-8")
        self.gamma(len(data) + 1, key)
        self.put("".join(format(byte, "08b") for byte in data), key)

    @property
    def n(self) -> int:
        return sum(self.c.values())


class _R:
    def __init__(self, bits):
        if not isinstance(bits, str) or set(bits) - {"0", "1"}:
            raise ValueError("bits must be a str of '0'/'1'")
        self.b, self.i = bits, 0

    def bit(self) -> str:
        if self.i >= len(self.b):
            raise ValueError("truncated input")
        x = self.b[self.i]
        self.i += 1
        return x

    def take(self, k: int) -> str:
        if self.i + k > len(self.b):
            raise ValueError("truncated input")
        s = self.b[self.i:self.i + k]
        self.i += k
        return s

    def gamma(self) -> int:
        z = 0
        while self.bit() == "0":
            z += 1
        v = 1
        for _ in range(z):
            v = 2 * v + (self.bit() == "1")
        return v

    def string(self) -> str:
        n = self.gamma() - 1
        raw = self.take(8 * n)
        return bytes(int(raw[8 * k:8 * k + 8], 2) for k in range(n)).decode("utf-8")


def derive(x: str, y: str) -> tuple:
    """Canonical rule taking x to y: the first longest common substring is the stem."""
    best = (0, 0, 0)
    prev = [0] * (len(y) + 1)
    for i in range(1, len(x) + 1):
        cur = [0] * (len(y) + 1)
        for j in range(1, len(y) + 1):
            if x[i - 1] == y[j - 1]:
                cur[j] = prev[j - 1] + 1
                if cur[j] > best[0]:
                    best = (cur[j], i - cur[j], j - cur[j])
        prev = cur
    n, i, j = best
    if n == 0:
        return (len(x), y, 0, "")
    return (i, y[:j], len(x) - i - n, y[j + n:])


def apply(rule, x: str):
    a, c, b, d = rule
    if a + b > len(x):
        return None
    return (c + x[a:len(x) - b] + d) or None


def _esc_len(x: str, y: str) -> int:
    a, c, b, d = derive(x, y)
    return 1 + len(_gamma(a + 1)) + _slen(c) + len(_gamma(b + 1)) + _slen(d)


def _with_first(base: list, first):
    if not first:
        return base
    return [first] + [y for y in base if y != first]


class _State:
    def __init__(self):
        self.rules = [dict() for _ in range(7)]  # cells 1..6 are used
        self.classes = {}
        self.tick = 0
        self._rank = {}

    def _bump(self, table: dict, key):
        self.tick += 1
        if key in table:
            table[key][0] += 1
        else:
            table[key] = [1, self.tick]

    def update(self, row):
        x, cells = row
        for t in range(1, 7):
            for y in cells[t]:
                self._bump(self.rules[t], derive(x, y))
        self._bump(self.classes, tuple(derive(x, cells[t][0]) for t in range(1, 7)))
        self._rank = {}

    def ranked(self, which):
        if which not in self._rank:
            table = self.classes if which == "class" else self.rules[which]
            self._rank[which] = sorted(table, key=lambda k: (-table[k][0], table[k][1]))
        return self._rank[which]

    def candidates(self, x: str, t: int, first=()) -> list:
        out = []
        for rule in list(first) + self.ranked(t):
            y = apply(rule, x)
            if y and y not in out:
                out.append(y)
        return out


def _key(row):
    return (row[0], tuple(tuple(c) for c in row[1]))


def _check(rows) -> list:
    out = []
    for row in rows:
        x, cells = row
        if not isinstance(x, str) or not x or len(cells) != 7:
            raise ValueError('invalid citation or row width')
        cs = []
        for c in cells:
            c = list(c)
            if not c or not all(isinstance(y, str) and y for y in c):
                raise ValueError('invalid cell')
            cs.append(c)
        if cs[0] != [x]:
            raise ValueError('citation mismatch')
        out.append((x, cs))
    return out


def _plan(s: _State, x: str, cells: list):
    base = [None] + [s.candidates(x, t) for t in range(1, 7)]
    esc = {y: _esc_len(x, y) for t in range(1, 7) for y in cells[t]}
    best = None
    for k, cls in enumerate([None] + s.ranked("class")):
        lists = [None] + [_with_first(base[t], apply(cls[t - 1], x) if cls else None)
                          for t in range(1, 7)]
        cost = 1 + (len(_gamma(k)) if k else 0)
        for t in range(1, 7):
            for y in cells[t]:
                cost += 1 + len(_gamma(lists[t].index(y) + 1)) if y in lists[t] else esc[y]
        if best is None or cost < best[0]:
            best = (cost, k, lists)
    return base, best[1], best[2]


def _enc_model_row(w: _W, s: _State, row, upd: bool, st: dict) -> list:
    x, cells = row
    base, k, lists = _plan(s, x, cells)
    w.string(x, "citation_bits")
    w.put("0" if k == 0 else "1" + _gamma(k), "assignment_bits")
    for t in range(1, 7):
        w.gamma(len(cells[t]), "count_bits")
        for y in cells[t]:
            if y in lists[t]:
                w.put("1" + _gamma(lists[t].index(y) + 1), "assignment_bits")
                st["hits"] += 1
            else:
                a, c, b, d = derive(x, y)
                key = "model_bits" if upd else "exception_bits"
                w.put("0", key)
                w.gamma(a + 1, key)
                w.string(c, key)
                w.gamma(b + 1, key)
                w.string(d, key)
                st["escapes"] += 1
    return base


def _run(rows, mode: str, boundary: int):
    if mode not in MODES:
        raise ValueError(f"unknown mode {mode!r}")
    rows = _check(rows)
    if not isinstance(boundary, int) or not 0 <= boundary <= len(rows):
        raise ValueError(f"boundary {boundary!r} outside 0..{len(rows)}")
    w = _W()
    w.put(_MODE_TAG[mode], "header_bits")
    w.gamma(boundary + 1, "header_bits")
    w.gamma(len(rows) + 1, "header_bits")
    st = dict.fromkeys(COUNT_KEYS, 0)
    s = _State()
    keys = []
    prefix = w.n if boundary == 0 else None
    for i, row in enumerate(rows):
        x, cells = row
        tail = i >= boundary
        st["rows"] += 1
        st["tail_rows"] += tail
        key = _key(row)
        if mode == "literal":
            w.string(x, "citation_bits")
            for t in range(1, 7):
                w.gamma(len(cells[t]), "count_bits")
                for y in cells[t]:
                    w.string(y, "literal_bits")
            if tail:
                st["tail_targets"] += 6
                st["tail_forms"] += sum(len(cells[t]) for t in range(1, 7))
        else:
            j = next((j for j in range(i - 1, -1, -1) if keys[j] == key), None)
            if j is not None:
                w.put("1" + _gamma(i - j), "copy_bits")
                st["copies"] += 1
                st["tail_copies"] += tail
            else:
                w.put("0", "copy_bits")
                upd = mode == "sharing" or not tail
                base = _enc_model_row(w, s, row, upd, st)
                if tail:  # base was computed from the state before this row
                    st["tail_targets"] += 6
                    st["tail_forms"] += sum(len(cells[t]) for t in range(1, 7))
                    st["tail_hits"] += sum(bool(base[t]) and base[t][0] in cells[t]
                                           for t in range(1, 7))
                if upd:
                    s.update(row)
        keys.append(key)
        if i + 1 == boundary:
            prefix = w.n
    st["rule_count"] = sum(len(r) for r in s.rules)
    st["class_count"] = len(s.classes)
    out = dict(w.c)
    out.update(st)
    out["total_bits"] = w.n
    out["prefix_bits"] = prefix
    out["tail_bits"] = w.n - prefix
    bits = "".join(w.parts)
    assert len(bits) == out["total_bits"]
    return bits, out


def encode(rows, mode: str, boundary: int) -> str:
    return _run(rows, mode, boundary)[0]


def costs(rows, mode: str, boundary: int) -> dict:
    return _run(rows, mode, boundary)[1]


def decode(bits: str) -> list:
    r = _R(bits)
    mode = _TAG_MODE.get(r.take(2))
    if mode is None:
        raise ValueError("unknown mode tag")
    boundary = r.gamma() - 1
    n = r.gamma() - 1
    if boundary > n:
        raise ValueError("boundary exceeds row count")
    s = _State()
    rows = []
    for i in range(n):
        if mode == "literal":
            x = r.string()
            if not x:
                raise ValueError("empty citation")
            cells = [[x]] + [[r.string() for _ in range(r.gamma())] for _ in range(6)]
            if any(not y for c in cells for y in c):
                raise ValueError("empty spelling")
            rows.append((x, cells))
            continue
        if r.bit() == "1":
            dist = r.gamma()
            if dist > i:
                raise ValueError("copy reference before start")
            x0, c0 = rows[i - dist]
            rows.append((x0, [list(c) for c in c0]))
            continue
        x = r.string()
        if not x:
            raise ValueError("empty citation")
        ranked = s.ranked("class")
        k = 0 if r.bit() == "0" else r.gamma()
        if k > len(ranked):
            raise ValueError("class index out of range")
        cls = ranked[k - 1] if k else None
        cells = [[x]]
        for t in range(1, 7):
            lst = _with_first(s.candidates(x, t), apply(cls[t - 1], x) if cls else None)
            vs = []
            for _ in range(r.gamma()):
                if r.bit() == "1":
                    q = r.gamma()
                    if q > len(lst):
                        raise ValueError("rank out of range")
                    vs.append(lst[q - 1])
                else:
                    rule = (r.gamma() - 1, r.string(), r.gamma() - 1, r.string())
                    y = apply(rule, x)
                    if y is None or y in lst or derive(x, y) != rule:
                        raise ValueError("non-canonical escape")
                    vs.append(y)
            cells.append(vs)
        row = (x, cells)
        rows.append(row)
        if mode == "sharing" or i < boundary:
            s.update(row)
    if r.i != len(r.b):
        raise ValueError("trailing bits")
    return rows


class Model:
    """Proposer built from the same primitives. Exact copy rows are not training."""

    def __init__(self, train):
        self._s = _State()
        seen = set()
        for row in _check(train):
            key = _key(row)
            if key not in seen:
                seen.add(key)
                self._s.update(row)

    def propose(self, x: str, t: int, clue=None) -> list:
        if not isinstance(x, str) or not x or t not in range(1, 7):
            raise ValueError(f"bad query {(x, t)!r}")
        first = []
        if clue is not None:
            src, z = clue
            if src not in range(1, 7) or src == t or not isinstance(z, str) or not z:
                raise ValueError(f"bad clue {clue!r}")
            first = [cls[t - 1] for cls in self._s.ranked("class")
                     if apply(cls[src - 1], x) == z]
        return self._s.candidates(x, t, first)[:3]
