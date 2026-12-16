"""Independent, model-free reconstruction of the compatibility rosters."""
import hashlib


_FRESH = {'por', 'ara', 'est', 'nld'}
_PRIMARY = {'french': 'Vlexique', 'polish': 'PoliMorf'}
_UNIMORPH = 'UniMorph'
_SOUND = 'Vlexique-phon'
_TEACHING = 300
_HELD = 80


def _digest(seed, domain, item):
    return hashlib.sha256(f'{seed}:{domain}:{item}'.encode('utf-8')).digest()


def _old(domain, item):
    return _digest('flexion-pilot-v1', domain, item)


def _new(domain, item):
    return _digest('flexion-compatibility-v1', domain, item)


def _require(condition):
    if not condition:
        raise ValueError('roster mismatch')


def _representatives(group, excluded):
    first = {}
    for lemma in sorted(group, key=lambda x: _new('lemma', x)):
        root = group[lemma]
        if root not in excluded:
            first.setdefault(root, lemma)
    # The pilot root is (is_sound, citation); scored components are orthographic.
    return sorted(first.items(), key=lambda pair: _new('family', pair[0][1]))


def _fresh(name, group):
    families = _representatives(group, set())
    if len(families) < _TEACHING + _HELD:
        return {}
    held = families[:_HELD]
    roots = {root for root, _ in held}
    teaching = sorted((lemma for lemma, root in group.items() if root not in roots),
                      key=lambda x: _new('lemma', x))[:_TEACHING]
    return {name: (teaching, [lemma for _, lemma in held])}


def _historical(groups, primary):
    roots = {root for group in groups.values() for root in group.values()}
    excluded = set(sorted(roots, key=lambda root: _old('split', root))[::_OLD_STRIDE])
    teaching = {
        name: sorted((lemma for lemma, root in group.items() if root not in excluded),
                     key=lambda x: _old('lemma', x))
        for name, group in groups.items()
    }
    _require(all(len(keys) >= _TEACHING for keys in teaching.values()))

    def exclude(name, keys):
        excluded.update(groups[name][lemma] for lemma in keys)

    for name, keys in teaching.items():
        exclude(name, keys[:_TEACHING])

    # Replay alternating draws. Only selected keys are exposed; sorting the
    # resulting pool for fitting would not change its exposed components.
    pool_names = (primary, _UNIMORPH)
    streams = [iter(teaching[name]) for name in pool_names]
    pooled = set()
    for _ in range(_TEACHING // len(pool_names)):
        for name, stream in zip(pool_names, streams):
            lemma = next((key for key in stream if key not in pooled), None)
            _require(lemma is not None)
            pooled.add(lemma)
            exclude(name, [lemma])

    if primary == 'PoliMorf':
        shared = set(teaching[_UNIMORPH]) & set(teaching[primary])
        matched = [lemma for lemma in teaching[_UNIMORPH] if lemma in shared][:_TEACHING]
        _require(len(matched) == _TEACHING)
        for name in pool_names:
            exclude(name, matched)

    # Exclusion is by global component, not by citation or by source. Linked
    # phonological exposures and cross-dictionary realization overlap count.
    expected = {}
    original = teaching[primary][:_TEACHING]
    for name in pool_names:
        eligible = _representatives(groups[name], excluded)
        if len(eligible) >= _HELD:
            expected[name] = (original, [lemma for _, lemma in eligible[:_HELD]])
    return expected


_OLD_STRIDE = 5


def check(language, sources, links, fits):
    """Raise ValueError on roster drift; tables and pilot links are preverified.

    Uses the pilot family graph only. The caller supplies the pilot import
    path, as for the other pilot consumers. No inputs or results are emitted.
    """
    _require(isinstance(language, str))
    if language in _FRESH:
        names = {language}
    else:
        _require(language in _PRIMARY)
        names = {_PRIMARY[language], _UNIMORPH}
        if language == 'french':
            names.add(_SOUND)
    _require(set(sources) == names and isinstance(fits, dict))
    links = tuple(links)
    _require(language == 'french' or not links)

    from pilot import families

    groups = families(sources, links)
    expected = (_fresh(language, groups[language]) if language in _FRESH else
                _historical(groups, _PRIMARY[language]))
    _require(fits == expected)
