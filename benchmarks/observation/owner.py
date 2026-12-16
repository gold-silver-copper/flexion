"""Owner-aware observation session over an opaque, pure projection callback.

A Session holds reports for one or two distinct citations. Each report is a
(surface, owner) occurrence in the single active source slot, where owner is a
known citation or '?' (unresolved). Unresolved reports apply to every
citation branch; nothing is ever assigned to an owner silently.
"""

from collections import Counter

UNRESOLVED = "?"
_SLOTS = range(1, 7)


class Session:
    def __init__(self, citations, project):
        cites = tuple(citations)
        if not 1 <= len(cites) <= 2:
            raise ValueError(cites)
        if any(not isinstance(c, str) or not c or c == UNRESOLVED for c in cites):
            raise ValueError(cites)
        if len(set(cites)) != len(cites):
            raise ValueError(cites)
        if not callable(project):
            raise ValueError(project)
        self._citations = cites
        self._project = project
        self._slot = None
        self._reports = Counter()  # (surface, owner) -> occurrences

    # -- validation -------------------------------------------------------

    def _check(self, surface, slot, owner, allow_unresolved=True):
        """Raise ValueError(surface, slot, owner) unless the edit is well formed."""
        ok = (
            isinstance(surface, str)
            and surface
            and type(slot) is int
            and slot in _SLOTS
            and isinstance(owner, str)
            and (owner in self._citations
                 or (allow_unresolved and owner == UNRESOLVED))
            and (self._slot is None or slot == self._slot)
        )
        if not ok:
            raise ValueError(surface, slot, owner)

    # -- edits --------------------------------------------------------------

    def add(self, surface, slot, owner):
        self._check(surface, slot, owner)
        self._slot = slot
        self._reports[(surface, owner)] += 1
        return None

    def retract(self, surface, slot, owner):
        self._check(surface, slot, owner)
        key = (surface, owner)
        if self._slot is None or self._reports[key] == 0:
            raise ValueError(surface, slot, owner)
        self._reports[key] -= 1
        if self._reports[key] == 0:
            del self._reports[key]
        if not self._reports:
            self._slot = None
        return None

    def resolve(self, surface, slot, owner):
        """Assign exactly one unresolved occurrence of surface to owner."""
        self._check(surface, slot, owner, allow_unresolved=False)
        pending = (surface, UNRESOLVED)
        if self._slot is None or self._reports[pending] == 0:
            raise ValueError(surface, slot, owner)
        self._reports[pending] -= 1
        if self._reports[pending] == 0:
            del self._reports[pending]
        self._reports[(surface, owner)] += 1
        return None

    # -- observation --------------------------------------------------------

    def _spellings(self, citation):
        out = []
        for (surface, owner), n in self._reports.items():
            if owner == citation or owner == UNRESOLVED:
                out.extend([surface] * n)
        return tuple(sorted(out))

    def view(self):
        branches = {}
        for citation in self._citations:
            spellings = self._spellings(citation)
            if spellings:
                branches[citation] = self._project(citation, self._slot, spellings)
            else:
                branches[citation] = self._project(citation, None, ())
        unresolved = any(o == UNRESOLVED for (_, o) in self._reports)
        return {"unresolved": unresolved, "branches": branches}
