"""Invented small development challenges for paradigm-completion arms.

Each case is (name, train, x, t, clue, accepted):

- train: list of (citation, cells); cells is seven lists of NFC strings,
  cells[0] == [citation], cells[1..6] all nonempty.
- x: unseen citation; t: target slot 1..6.
- clue: None or (source, spelling) with source in 1..6 and source != t.
- accepted: set of acceptable spellings for slot t of x.

These are development challenges meant to stress every arm, not pass/fail
locks. Stdlib only.
"""

import unicodedata


def _nfc(s):
    return unicodedata.normalize("NFC", s)


def _cells(cit, *slots):
    assert len(slots) == 6, cit
    out = [[cit]]
    for s in slots:
        out.append(list(s) if isinstance(s, (list, tuple)) else [s])
    return out


def _syncope_vowel():
    # CVCVC: slot 1 drops the second (internal, shared) vowel and adds -a.
    def row(c):
        return c, _cells(c, c[:3] + c[4] + "a", c + "i", c + "um",
                         "ne" + c, c + "s", c + "o")
    train = [row(c) for c in ("kalem", "pitur", "dosan")]
    return "c01", train, "rubek", 1, None, {"rubka"}


def _syncope_syllable():
    # CVCVCVC: slot 2 deletes the middle CV syllable (two shared segments).
    def row(c):
        return c, _cells(c, c + "e", c[:2] + c[4:], "u" + c, c + "ti",
                         c + "an", "so" + c)
    train = [row(c) for c in ("belotam", "kirunas", "dapemor")]
    x = 'sulifet'
    return "c02", train, x, 2, None, set(row(x)[1][2])


def _reduplication():
    # Slot 4 doubles the initial CV: tak -> tatak.
    def row(c):
        return c, _cells(c, c + "a", c + "en", "ni" + c, c[:2] + c,
                         c + "s", c + "o")
    train = [row(c) for c in ("tak", "mun", "pis")]
    return "c03", train, "dor", 4, None, {"dodor"}


def _ablaut():
    rows = [
        ("singen", "singt", "sang", "gesungen", "sing", "sänge", "singend"),
        ("trinken", "trinkt", "trank", "getrunken", "trink", "tränke",
         "trinkend"),
        ("springen", "springt", "sprang", "gesprungen", "spring", "spränge",
         "springend"),
    ]
    train = [(r[0], _cells(*r)) for r in rows]
    return "c04", train, "klingen", 3, None, {"geklungen"}


def _umlaut():
    rows = [
        ("Hand", "Hände", "Händen", "Hand", "Händchen", "Hand", "Hand"),
        ("Ofen", "Öfen", "Öfen", "Ofens", "Öfchen", "Ofen", "Ofen"),
        ("Hut", "Hüte", "Hüten", ["Hutes", "Huts"], "Hütchen",
         ["Hut", "Hute"], "Hut"),
    ]
    train = [(r[0], _cells(*r)) for r in rows]
    return "c05", train, "Wand", 1, None, {"Wände"}


def _root_pattern():
    # Discontinuous CaCaC -> CuCiC in slot 1, other templates elsewhere.
    def row(c):
        k, t, b = c[0], c[2], c[4]
        return c, _cells(c, k + "u" + t + "i" + b, "ya" + k + t + "u" + b,
                         "ma" + k + t + "u" + b, k + "aa" + t + "i" + b,
                         c + "tu", c + "uu")
    train = [row(c) for c in ("katab", "darab", "qatal")]
    return "c06", train, "hamal", 1, None, {"humil"}


def _suffix_classes():
    # Two classes with overlapping citation shapes; slot 2 reveals class.
    def row(c, cls):
        pl, gen = ("en", "as") if cls == "A" else ("i", "os")
        return c, _cells(c, c + pl, c + gen, c + "e", "a" + c, c + "um",
                         c + "ta")
    return ([row(c, "A") for c in ("pelor", "tamik", "sunad")]
            + [row(c, "B") for c in ("gerol", "nofit", "ladus")])


def _vowel_classes():
    # Strong (e->o past, participle from past) vs weak (-de past).
    def row(c, strong):
        past = c.replace("e", "o", 1) if strong else c + "de"
        part = (past if strong else c) + "en"
        return c, _cells(c, c + "t", past, part, c + "e", c + "ing", "be" + c)
    return ([row(c, True) for c in ("telm", "serk", "feld")]
            + [row(c, False) for c in ("melk", "perst", "welp")])


def _overabundant():
    def row(c):
        return c, _cells(c, c + "a", c + "on", "i" + c, c + "ek",
                         [c + "es", c + "s"], c + "u")
    train = [row(c) for c in ("varno", "silte", "kumpa")]
    return "c11", train, "dorfi", 5, None, {"dorfies", "dorfis"}


def _raw_cases():
    yield _syncope_vowel()
    yield _syncope_syllable()
    for fixture in (_reduplication, _ablaut, _umlaut):
        name, train, x, t, clue, accepted = fixture()
        yield name, train, x, t, clue, accepted
        # The original exchanged witnesses with only two analogues.
        last, forms = train[-1]
        yield name + 'pair', train[:-1], last, t, clue, set(forms[t])
    yield _root_pattern()
    s = _suffix_classes()
    yield "c07", s, "bemar", 1, (2, "bemaras"), {"bemaren"}
    yield "c08", s, "bemar", 1, (2, "bemaros"), {"bemari"}
    yield "c09", s, "bemar", 1, None, {"bemaren", "bemari"}
    v = _vowel_classes()
    yield "c10a", v, "renk", 3, (2, "ronk"), {"ronken"}
    yield "c10b", v, "renk", 3, (2, "renkde"), {"renken"}
    yield _overabundant()
    # Same vowel occurs twice; only the last site changes.
    def repeated(c):
        return c, _cells(c, c[:-2] + 'i' + c[-1], c, c, c, c, c)
    yield 'c12', [repeated(c) for c in ('batan', 'lafas')], 'gamal', 1, None, {'gamil'}
    # The suppletive truth is deliberately unavailable from copied material.
    yield 'c13', _suffix_classes(), 'bemar', 1, (2, 'bemaras'), {'žuž'}


def cases():
    for name, train, x, t, clue, accepted in _raw_cases():
        train = [(_nfc(c), [[_nfc(f) for f in cell] for cell in cells])
                 for c, cells in train]
        if clue is not None:
            clue = (clue[0], _nfc(clue[1]))
        yield name, train, _nfc(x), t, clue, {_nfc(a) for a in accepted}


def check():
    names = set()
    for name, train, x, t, clue, accepted in cases():
        assert name.isascii() and name not in names, name
        names.add(name)
        assert isinstance(t, int) and 1 <= t <= 6, name
        seen = set()
        for c, cells in train:
            assert len(cells) == 7 and cells[0] == [c], (name, c)
            assert all(cells[i] for i in range(1, 7)), (name, c)
            seen.add(c)
        assert x not in seen, name
        if clue is not None:
            assert 1 <= clue[0] <= 6 and clue[0] != t and clue[1], name
        assert accepted and all(a == _nfc(a) for a in accepted), name
    return len(names)


if __name__ == "__main__":
    print(check(), "cases ok")
